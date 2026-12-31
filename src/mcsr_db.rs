use cached::proc_macro::cached;
use chrono_tz::{Tz, US::Pacific};
use rocket::serde::json::Json;
use serde::{Deserialize, Serialize};
use chrono::prelude::*;
use tokio::time::{Instant, Duration};
use sqlx::{prelude::FromRow, sqlite, Executor, Pool, Sqlite};
use crate::mcsr::{seed_stats::*, *};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Simple {
    matches: i64,
    deaths: i64,
    wins: i64,
    losses: i64,
    draws: i64,
    forfeits: i64,
    forfeit_wins: i64,
    resets: i64,
    death_wins: i64,
    deathless_wins: i64,
    day_fastest: String,
    day_slowest: String,
    day_average: String,
    elo_gain: i64,
    winner: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct SeasonTotals {
    matches: i64,
    deaths: i64,
    wins: i64,
    losses: i64,
    draws: i64,
    forfeits: i64,
    forfeit_wins: i64,
    resets: i64,
    death_wins: i64,
    deathless_wins: i64,
}

#[derive(Serialize, Deserialize, Debug, FromRow, Clone)]
struct AggRow {
    player_uuid: String,
    date: String,
    season: i64,
    matches: i64,
    deaths: i64,
    ffs: i64,
    ff_wins: i64,
    resets: i64,
    death_wins: i64,
    deathless_wins: i64,
    wins: i64, 
    losses: i64,
    draws: i64,
    elo_gain: i64,
}

#[derive(Serialize, Deserialize, Debug, FromRow, Default, Clone)]
struct Match {
    id: i64,
    season: i64,
    date_utc: i64,
    result_uuid: String,
    time_ms: i64,
    forfeited: i64,
    winner: String,
    deaths: i64,
    resets: i64,
    elo_gain: i64,
    ow_seed: String,
    neth_seed: String,
}
#[derive(Serialize, Deserialize, Debug, FromRow)]
struct Timelines {
    player_uuid: String,
    date: String,
    season: i64,
    id: i64,
    timestamp_ms: i64,
    #[sqlx(rename = "type")]
    timeline_type: String
}
const UUID: &str = "8a8174eb699a49fcb2299af5eede0992";
// offsets break todays, only update at 0 pst
// const MATCH_OFFSET: u32 = 0;
// const DEATH_OFFSET: u32 = 0;
// const FFS_SEASON_OFFSET: u32 = 0;
// const FF_WINS_SEASON_OFFSET: u32 = 0;
// const RESETS_SEASON_OFFSET: u32 = 0;
// const ID_OFFSET: &str = "4815034"; // 478

pub async fn gen_db() -> anyhow::Result<()> {
    let inst = Instant::now();
    let _current_pst: DateTime<Tz> = Utc::now().with_timezone(&Pacific);
    let uuid = &UUID.to_string();
    let mh = get_history().await.expect("augh");
    
    let mut day_slowest_ms: i64 = 0;
    let mut day_fastest_ms: i64 = 99999999;
    let mut day_average_ms: i64 = 0;
    let opts = sqlite::SqliteConnectOptions::new().filename("mcsr_data.db").create_if_missing(true);
    let connection = sqlite::SqlitePool::connect_with(opts).await.unwrap();
    connection.execute("
        CREATE TABLE IF NOT EXISTS matches (
            id INTEGER NOT NULL PRIMARY KEY,
            season INTEGER NOT NULL,
            date_utc INTEGER NOT NULL,
            result_uuid TEXT,
            time_ms INTEGER,
            forfeited INTEGER NOT NULL DEFAULT 0,
            winner TEXT,
            deaths INTEGER DEFAULT 0,
            resets INTEGER DEFAULT 0,
            elo_gain INTEGER DEFAULT 0,
            ow_seed TEXT,
            neth_seed TEXT
        )
    ").await.unwrap();
    connection.execute("
        CREATE TABLE IF NOT EXISTS aggregated_counts (
            player_uuid TEXT NOT NULL,
            date TEXT,
            season INTEGER,
            matches INTEGER DEFAULT 0,
            deaths INTEGER DEFAULT 0,
            ffs INTEGER DEFAULT 0,
            ff_wins INTEGER DEFAULT 0,
            resets INTEGER DEFAULT 0,
            death_wins INTEGER DEFAULT 0,
            deathless_wins INTEGER DEFAULT 0,
            wins INTEGER DEFAULT 0, 
            losses INTEGER DEFAULT 0,
            draws INTEGER DEFAULT 0,
            elo_gain INTEGER DEFAULT 0,
            PRIMARY KEY (player_uuid, date, season)
        )
    ").await.unwrap();
    connection.execute("
        CREATE TABLE IF NOT EXISTS timelines (
            player_uuid TEXT NOT NULL,
            date TEXT,
            season INTEGER,
            id INTEGER,
            timestamp_ms INTEGER,
            type TEXT
        )
    ").await.unwrap();
    for m in mh {
        if db_get_match(connection.clone(), m.id).await.id == m.id as i64 {
            continue;
        }
        let inst = Instant::now();
        let mut b = Simple {
            ..Default::default()
        };
        println!("Match {} S{} in {}m", m.id, m.season, m.result.time/1000/60);
        
        b.matches += 1;
        let t = Utc.timestamp_opt(m.date as i64, 0).unwrap().with_timezone(&Pacific);
        let date = t.format("%Y-%m-%d").to_string();
        let gd = get_match(m.id, m.season).await.unwrap();
        let winner = determine_winner(m.players, m.result.uuid.clone());
        let is_win = winner == "BeasttrollMC".to_string();
        let ow_seed = get_ow_seed(m.seed.overworld).unwrap_or("unknown").to_string();
        let neth_seed = get_neth_seed(m.seed.nether).unwrap_or("unknown").to_string();
        
        let mut has_death = false;
        let timelines = r#"
            INSERT INTO timelines(
                player_uuid, date, season, id, timestamp_ms, type
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6);
        "#;
        for timeline in gd.timelines {
            if timeline.uuid != *uuid { continue; }
            match timeline.timeline_type.as_str() {
                "projectelo.timeline.reset" => {
                    b.resets += 1;
                }
                "projectelo.timeline.death" => {
                    has_death = true;
                    b.deaths += 1;
                }
                "projectelo.timeline.forfeit" => {
                    b.forfeits += 1;
                }
                _ => { }
            }
            sqlx::query(timelines)
                .bind(uuid).bind(&date).bind(m.season).bind(m.id)
                .bind(timeline.time).bind(timeline.timeline_type).execute(&connection)
                .await?.rows_affected();
        }
        for plr in gd.changes {
            if plr.uuid == *uuid { b.elo_gain += plr.change.unwrap_or(0) as i64; }
        }
        let rows = sqlx::query(
            r#"
            INSERT INTO matches(
                id, season, date_utc, result_uuid, time_ms, 
                forfeited, winner, deaths, resets, elo_gain, ow_seed, neth_seed
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(id) DO NOTHING
            "# )
            .bind(m.id).bind(m.season).bind(m.date as i32)
            .bind(m.result.uuid.clone()).bind(m.result.time)
            .bind(m.forfeited as i32).bind(winner.clone()).bind(b.deaths).bind(b.resets)
            .bind(b.elo_gain).bind(ow_seed).bind(neth_seed)
            .execute(&connection).await?.rows_affected();
        println!("{}", inst.elapsed().as_millis());
        if rows == 0 {
            // already processed, rollback and exit
            continue
        }
        let duration = m.result.time as i64;
        if is_win {
            b.wins += 1;
            b.winner = winner.clone();
            if m.forfeited { b.forfeit_wins += 1; }
            if !m.forfeited {
                day_average_ms += duration;
                if day_fastest_ms > duration { day_fastest_ms = duration; }
                if day_fastest_ms < duration { day_slowest_ms = duration; }
            }
            if has_death {
                b.death_wins += 1;
            } else {
                b.deathless_wins += 1;
            }
        } else if m.result.uuid == Option::None {
            b.draws += 1;
        }
        b.losses = b.matches - b.wins - b.draws;
        if b.wins == 0 || b.forfeit_wins == b.wins {
            day_average_ms = day_average_ms / 1;
        } else {
            day_average_ms = day_average_ms / (b.wins - b.forfeit_wins);
        }
        
        b.day_slowest = format!("{}:{:02}", day_slowest_ms / 1000 / 60, day_slowest_ms / 1000 % 60);
        b.day_average = format!("{}:{:02}", day_average_ms / 1000 / 60, day_average_ms / 1000 % 60);
        b.day_fastest = format!("{}:{:02}", day_fastest_ms / 1000 / 60, day_fastest_ms / 1000 % 60);
        println!("{:?}", b);
        
        let agg = r#"
            INSERT INTO aggregated_counts(
                player_uuid, date, season, matches, deaths, ffs, 
                ff_wins, resets, death_wins, deathless_wins, 
                wins, losses, draws, elo_gain
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ON CONFLICT(player_uuid, date, season) DO UPDATE SET
            matches = matches + excluded.matches,
            deaths = deaths + excluded.deaths,
            ffs = ffs + excluded.ffs,
            ff_wins = ff_wins + excluded.ff_wins,
            resets = resets + excluded.resets,
            death_wins = death_wins + excluded.death_wins,
            deathless_wins = deathless_wins + excluded.deathless_wins,
            wins = wins + excluded.wins,
            losses = losses + excluded.losses,
            draws = draws + excluded.draws,
            elo_gain = elo_gain + excluded.elo_gain;
        "#;
        sqlx::query(agg)
            .bind(uuid).bind(date).bind(m.season).bind(b.matches).bind(b.deaths)
            .bind(b.forfeits).bind(b.forfeit_wins).bind(b.resets).bind(b.death_wins)
            .bind(b.deathless_wins).bind(b.wins).bind(b.losses).bind(b.draws).bind(b.elo_gain)
            .execute(&connection)
            .await?.rows_affected();
        println!("{}", inst.elapsed().as_millis());
    }
    println!("{}",inst.elapsed().as_millis());
    Ok(())
}

#[cached(time = 30, sync_writes = "default")]
#[get("/test")]
pub async fn test() -> String {
    let e = gen_db().await.expect("something happened");
    return "E".to_string();
}
#[cached(time = 30, sync_writes = "default")]
#[get("/test2")]
pub async fn test2() -> Json<SeasonTotals> {
    let mut b = SeasonTotals {
        ..Default::default()
    };
    let opts = sqlite::SqliteConnectOptions::new().filename("mcsr_data.db").create_if_missing(true);
    let connection = sqlite::SqlitePool::connect_with(opts).await.unwrap();
    let f = db_get_agg(connection, 10).await;
    for row in f {
        b.matches += row.matches;
        b.deaths += row.deaths;
        b.wins += row.wins;
        b.losses += row.losses;
        b.draws += row.draws;
        b.forfeits += row.ffs;
        b.forfeit_wins += row.ff_wins;
        b.resets += row.resets;
        b.death_wins += row.death_wins;
        b.deathless_wins  += row.deathless_wins;
    }
    return Json(b)
}

async fn db_get_agg(pool: Pool<Sqlite>, season: i64) -> Vec<AggRow> {
    let rows: Vec<AggRow> = sqlx::query_as("SELECT * FROM aggregated_counts WHERE season IS ?1")
        .bind(season).fetch_all(&pool).await.unwrap();
    rows
}
async fn db_get_match(pool: Pool<Sqlite>, id: u32) -> Match {
    let row: Match = sqlx::query_as("SELECT * FROM matches WHERE id IS ?1")
        .bind(id as i64).fetch_one(&pool).await.unwrap_or(Match {..Default::default()});
    row
}

async fn db_get_all_matches(pool: Pool<Sqlite>, season: i64) -> Vec<Match> {
    let rows: Vec<Match> = sqlx::query_as("SELECT * FROM matches WHERE season IS ?1")
        .bind(season).fetch_all(&pool).await.unwrap();
    rows
}

#[get("/test3")]
pub async fn db_get_seed_stats() -> Json<Seeds> {
    let inst = Instant::now();
    let opts = sqlite::SqliteConnectOptions::new().filename("mcsr_data.db").create_if_missing(true);
    let connection = sqlite::SqlitePool::connect_with(opts).await.unwrap();
    let mut a = Seeds {
        ..Default::default()
    };
    let matches = db_get_all_matches(connection, 10).await;
    for m in matches {
        let ow = match m.ow_seed.as_str() {
            "Village" => &mut a.overworld.village,
            "Ruined Portal" => &mut a.overworld.rp,
            "Shipwreck" => &mut a.overworld.shipwreck,
            "Buried Treasure" => &mut a.overworld.bt,
            "Desert Temple" => &mut a.overworld.temple,
            _ => continue
        };
        let neth = match m.neth_seed.as_str() {
            "Bridge Bastion" => &mut a.nether.bridge,
            "Treasure Bastion" => &mut a.nether.treasure,
            "Housing Bastion" => &mut a.nether.housing,
            "Stables Bastion" => &mut a.nether.stables,
            _ => continue
        };
        if m.winner == "BeasttrollMC" { 
            neth.wins += 1; 
            ow.wins += 1;
        }
        ow.deaths += m.deaths;
        ow.matches += 1;
        ow.total_ms = m.time_ms;
        ow.elo_gain += m.elo_gain;
        neth.deaths += m.deaths;
        neth.matches += 1;
        neth.total_ms = m.time_ms;
        neth.elo_gain += m.elo_gain;
    }
    println!("{}", inst.elapsed().as_millis());
    Json(a)
}

#[get("/test4")]
pub async fn db_get_timelines() -> String {
    let inst = Instant::now();
    let mut count: u32 = 0;
    let opts = sqlite::SqliteConnectOptions::new().filename("mcsr_data.db").create_if_missing(true);
    let connection = sqlite::SqlitePool::connect_with(opts).await.unwrap();
    let rows: Vec<Timelines> = sqlx::query_as("SELECT * FROM timelines WHERE season IS ?1")
        .bind(10).fetch_all(&connection).await.unwrap();
    for r in rows {
        count += 1;
    }
    println!("{}", inst.elapsed().as_millis());
    return count.to_string()
}