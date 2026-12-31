use std::{sync::{Arc, atomic::{AtomicU64, Ordering}}};
use tokio::time::Instant;
use rocket::{http::Status, serde::json::Json};
use anyhow::Error;
use grep::{pcre2::RegexMatcherBuilder, searcher::{Searcher, sinks::Bytes}};
use ignore::{WalkBuilder, WalkState};
use crate::chat::structs::DbgChatterData;

const PATH: &str = "./data/chatlogs/";
#[get("/<year>/<username>")]
pub async fn get_chatter_data(username: &str, year: u32) -> Result<Json<DbgChatterData>, Status> {
    let escaped = regex::escape(username);

    let messages = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}:", escaped), false);
    let mention_self = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+\w+:.*@{}", escaped), false);
    let mention_others = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}:.*@\w+", escaped), false);
    let mention_btmc = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}:.*@btmc", escaped), false);
    let links = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}:.*http(s)?://", escaped), false);
    let commands = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}: (\!|\-|\=|\+|\>|\$|\%)\w+", escaped), false);
    let replied_to_self = count_chatter_regex(year, format!(r"^(?!.* :{}!)(?=.*reply-parent-user-login={}(?:;| )).*$", escaped, escaped), true);
    let swears = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+{}:.*(fuck|shit|bitch|dick|cock|retard|idfk|idfc| ass |bastard|pussy|slut|arse|bollocks|cunt|vagina| bs | wtf )", escaped), false); // gulp
    let (
        messages, 
        mention_self, 
        mention_others, 
        mention_btmc, 
        links, 
        commands, 
        replied_to_self,
        swears,
    ) = tokio::try_join!(messages, mention_self, mention_others, mention_btmc, links, commands, replied_to_self, swears).map_err(|_| Status::InternalServerError)?;
    
    let js = DbgChatterData {
        messages, mention_self, mention_others, mention_btmc, links, commands, replied_to_self, swears,
        ..Default::default()
    };
    Ok(Json(js))
}

pub async fn count_chatter_regex(year:u32, rgx: String, irc: bool) -> Result<u64, Error> {
    tokio::task::spawn_blocking(move || {
        count_chatter_regex_sync(year, rgx, irc)
    }).await.expect("panicked")
}

pub fn count_chatter_regex_sync(year: u32, rgx: String, irc: bool) -> Result<u64, Error> {
    // irc used for searching in irc logs for shit like reply data
    let inst = Instant::now();
    let matcher = RegexMatcherBuilder::new().caseless(true).build(&rgx)?;

    let total = Arc::new(AtomicU64::new(0));
    let total_for_walk = Arc::clone(&total);
    let mut path = format!("{}btmc-{}", PATH, year);
    if irc { path.push_str("_irc"); }
    WalkBuilder::new(path).build_parallel().run(|| {
        let matcher = matcher.clone();
        let total = Arc::clone(&total_for_walk);
        let mut searcher = Searcher::new();
        Box::new(move |res| {
            match res {
                Ok(e) => {
                    if !e.path().is_file() {return WalkState::Continue;}
                    let mut count = 0;
                    match searcher.search_path(
                        &matcher, 
                        e.path(),
                        Bytes(|_line_num, _line| {
                            count += 1;
                            Ok(true)
                        }),
                    ) {
                        Ok(()) => {
                            total.fetch_add(count, Ordering::Relaxed);
                        },
                        Err(_) => {}
                    }
                    WalkState::Continue
                }
                Err(_) => { return WalkState::Continue }
            }
        })
    });
    println!("Completed in {}ms", inst.elapsed().as_millis());
    Ok(total.load(Ordering::Relaxed))
}