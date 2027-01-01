use std::{fs, path::Path, sync::{Arc, atomic::{AtomicU64, Ordering}}};
use tokio::time::Instant;
use rocket::{http::Status, serde::json::{self, Json}};
use anyhow::Error;
use grep::{pcre2::RegexMatcherBuilder, searcher::{Searcher, sinks::Bytes}};
use ignore::{WalkBuilder, WalkState};
use crate::chat::structs::ChatterData;

const DLES: &str = r"RNGdle 🎲|Gregdle GTNH|Scrambld 🔁|Emotedle #\d+|Redactle #\d+|Krillion #\d+|Kotobade Asobou |Daily UnWordle \d+:|Daily( pattern)? osudle #\d+|Cutle #\d+|⭐ Egdle|#Angle #\d+|Rule34dle Daily|Hexcodle #\d+|#Genshindle|Verityle #\d+|Poople #\d+|scored.*https://e-mail.wtf|scored.*https://jsdate.wtf|🐴 Horsle 🐴| https://scrandle.com|#MCdle|Hexcodle #\d+|#SexagintaQuattuordle \d+|#Umadle|Pimantle #\d+|Arknights Wordle #\d+|Wordle \d+(,\d+)?.*\/6|I played letroso.com|Connections( Puzzle)? #\d+|Strands #\d+|Pips #\d+ (Easy|Medium|Hard)|dialed.gg/(sound|color|tempo)?\?(c=\w+|d=1)";
const EMOTES: &str = r"\bBoatW\b|\bBoolinS\b|\bBoolLaugh\b|\bbtmcAcc\b|\bbtmcArrive\b|\bbtmcDitch\b|\bbtmcFly\b|\bbtmcGa\b|\bbtmcLeave\b|\bbtmcPls\b|\bbtmcRainbowPls\b|\bbtmcSmash\b|\bbtmcSMD\b|\bCartW\b|\bCOGW\b|\bFOGGERS\b|\bIMDONEMAN\b|\bnoelDab\b|\bPorkChop\b|\brareBeast\b|\bSEEYOUNEXTTIME\b|\bSOLVED\b|\bTHISSHOULDNOTBEPOSSIBLE\b|\bveryPog\b|\bWorthIt\b|\bxmasPls\b|\b3Head\b|\b4HEader\b|\b4Real\b|\b4Shrug\b|\b5Head\b|\bAAAA\b|\bAdge\b|\baga\b|\bAINTNOWAY\b|\bALBERTSCOOKING\b|\bALERT\b|\bAloo\b|\bANIKICHAD\b|\bASSEMBLE\b|\bAware\b|\bAwkward\b|\bAYAKA\b|\bBaby\b|\bBackseating\b|\bbambooPls\b|\bBAND\b|\bBANG\b|\bBarack\b|\bBASED\b|\bbaseg\b|\bbbmc\b|\bBedge\b|\bBEGGING\b|\bBELIEVERS\b|\bbillyOkay\b|\bbillyReady\b|\bbla\b|\bblabla\b|\bblaMad\b|\bBLANKIES\b|\bBlobWobble\b|\bBloons\b|\bBLUBBERS\b|\bBLUNDER\b|\bbmc\b|\bbmced\b|\bbmcFall\b|\bbmcHUH\b|\bbmcLava\b|\bbmct\b|\bBOGGED\b|\bBoolin\b|\bBoolinJAM\b|\bBRILLIANT\b|\bbruh\b|\bBruhge\b|\bbtmcAbuse\b|\bbtmcAFK\b|\bbtmcCorn\b|\bbtmcCrazy\b|\bbtmCD\b|\bbtmcDisgust\b|\bbtmcDonoWall\b|\bbtmcExplaining\b|\bBTMCinema\b|\bbtmcLick\b|\bbtmcMASH\b|\bbtmcRAGE\b|\bbtmcSmug2\b|\bbtmcStare\b|\bbtmcUSA\b|\bbuh\b|\bbuhFlipAlmostExplode\b|\bbuhFlipExplode\b|\bbyeee\b|\bCalendar\b|\bcatJAM\b|\bcatKISS\b|\bCAUGHT\b|\bCaughtIn4K\b|\bcereal1\b|\bcereal2\b|\bchadJAM\b|\bChamp\b|\bChatting\b|\bCHEER\b|\bCinema\b|\bClassic\b|\bCLEAN\b|\bClue\b|\bClueless\b|\bCoal1\b|\bCOGGERS\b|\bcolonD\b|\bConcerned\b|\bCooking\b|\bCoolChamp\b|\bCOPIUM\b|\bCOPIUMTRUCK\b|\bDance\b|\bdankHug\b|\bDeadass\b|\bDeadge\b|\bDeath\b|\bDentge\b|\bDespairge\b|\bDEVSLISTENED\b|\bDIANO\b|\bDIESOFCRINGE\b|\bDinkDonk\b|\bdisgust\b|\bDJStove\b|\bDOGGERS\b|\bDonoWall\b|\bDOOR\b|\bdorchadas\b|\bDOUBTERS\b|\bDrake\b|\bDrumTime\b|\bEDM\b|\bEDSEASONING\b|\bEMOGA\b|\benyoters\b|\bEssaying\b|\bewFortnite\b|\bewOsu\b|\bewValorant\b|\bEWWW\b|\bF2PBTW\b|\bFeelsLagMan\b|\bFeelsLateMan\b|\bFeelsOldMan\b|\bFeelsSnowMan\b|\bFire\b|\bFireWriting\b|\bFirstTimeBackseating\b|\bFirstTimeChadder\b|\bFirstTimeChatter\b|\bFishge\b|\bFishing\b|\bFlirt\b|\bforsen\b|\bforsenCD\b|\bforsenLaughingAtYou\b|\bFRICK\b|\bFunnyChamp\b|\bgachiBOP\b|\bgachiHYPER\b|\bGachiPls\b|\bgachiPRIDE\b|\bgachiW\b|\bGAMBA\b|\bGamerPosture\b|\bGAMING\b|\bGENERATINGGODSEED\b|\bGIGACHAD\b|\bGlerm\b|\bglizzyL\b|\bglorpShakey\b|\bgoingInsane\b|\bGoodMorning\b|\bGoodNight\b|\bGOODONE\b|\bguh\b|\bGunL\b|\bGYZE\b|\bHACKERMANS\b|\bhackingCD\b|\bHandsUp\b|\bhappi\b|\bHARD\b|\bHello\b|\bheScared\b|\bhesRight\b|\bhiii\b|\bHmm\b|\bhmmMeeting\b|\bHOLD\b|\bHOLY\b|\bHOPIUM\b|\bHR\b|\bHUGGIES\b|\bHUH\b|\bHUHFarm\b|\bHungryPaimon\b|\bHYPERAYAYA\b|\bHYPERCLAP\b|\bHYPERDANSGAMEW\b|\bHYPERS\b|\bICAN\b|\bICANT\b|\bIceCold\b|\bIE\b|\bImAllEars\b|\bImMining\b|\bIVEPLAYEDTHESEGAMESBEFORE\b|\bjob\b|\bJoever\b|\bjuh\b|\bKapp\b|\bKEKW\b|\bKEKWait\b|\bKKomrade\b|\bKKonaW\b|\bknaDyppaHopeep\b|\bkok\b|\bKoroneFukireta\b|\bKURU\b|\bLAMENT\b|\bLastTimeChatter\b|\bLATE\b|\blebronJAM\b|\bLEEKED\b|\bLeftHand\b|\bLETHIMCOOK\b|\bLETSGO\b|\bLieMeter\b|\bLife\b|\bListening\b|\bLL\b|\bLULE\b|\bLULW\b|\bMadge\b|\bMaN\b|\bMeAndTheBoysWhenEdsTake\b|\bMEGALUL\b|\bmekk\b|\bmeow\b|\bMetalTime\b|\bmhm\b|\bMikuPls\b|\bMine\b|\bMineWide\b|\bmitaStare\b|\bmiyanoHype\b|\bmodCheck\b|\bMODS\b|\bMODSPAM\b|\bmonkaDMCA\b|\bmonkaEXTREME\b|\bmonkaHmm\b|\bmonkaLaugh\b|\bmonkaSoap\b|\bmonkaSpeed\b|\bmonkaSTEER\b|\bmonkaTOS\b|\bmonkaW\b|\bmonkaWarden\b|\bMonkeyWithHeadphones\b|\bMULT\b|\bMuted\b|\bMYEYES\b|\bMyHonestReaction\b|\bNAHHH\b|\bNAILS\b|\bnekoNc\b|\bNerdge\b|\bNethered\b|\bNicePortal\b|\bNODDERS\b|\bNOIDONTTHINKSO\b|\bNOMORE\b|\bNONONONONO\b|\bNOOO\b|\bNOP\b|\bNOPE\b|\bNOPERS\b|\bNOSTALGIUM\b|\bNotAllowed\b|\bNOTED\b|\bNotEvenClose\b|\bnotListening\b|\bNOWAY\b|\bNT\b|\bNVM\b|\bo7\b|\bObamaMedal\b|\bOfCourse\b|\bOffline\b|\bOkay\b|\bOkayChamp\b|\bOkayeg\b|\bOkayge\b|\bOkaygeBusiness\b|\bOkayuFukireta\b|\bom\b|\bOMEGA\b|\bOMEGADANCEBUTFAST\b|\bOMEGALUL\b|\bOMEGALULiguess\b|\bOMEGAROLL\b|\bOneGuy\b|\bONEMORE\b|\boopsie\b|\bosugame\b|\bosuHOW\b|\bosuWHO\b|\bOuttaPocket\b|\bOVERWORKING\b|\boyo\b|\bozu\b|\bPaceMan\b|\bPADORU\b|\bPagBounce\b|\bPagChomp\b|\bPagMan\b|\bPaidChatter\b|\bPainsChamp\b|\bPANIC\b|\bPauseChamp\b|\bPauseMan\b|\bPausepega\b|\bPauseU\b|\bpeepoArrive\b|\bpeepoAustralia\b|\bpeepoBye\b|\bpeepoChat\b|\bpeepoCheer\b|\bpeepoChess\b|\bpeepoClap\b|\bpeepoCozy\b|\bpeepoCute\b|\bpeepoEvil\b|\bpeepoGiggles\b|\bpeepoGlad\b|\bpeepoHeadbang\b|\bpeepoHey\b|\bpeepoKorea\b|\bpeepoLeave\b|\bpeepoLeaveFinger\b|\bpeepoMas\b|\bpeepoNewYear\b|\bpeepoPooPoo\b|\bpeepoRiot\b|\bpeepoShake\b|\bpeepoShy\b|\bpeepoSit\b|\bpeepoSnow\b|\bpeepoTalk\b|\bpeepoTrip\b|\bpeepoUSA\b|\bpeepoWow\b|\bpepeAgony\b|\bpepeBASS\b|\bpepeDS\b|\bpepeFASTJAM\b|\bPepega\b|\bPepegaAim\b|\bPepegaCredit\b|\bPepegaHands\b|\bPepegaPls\b|\bPepegaThrow\b|\bPepeHands\b|\bpepeJAM\b|\bpepeLaugh\b|\bpepeLaughing\b|\bpepeMeltdown\b|\bpepePoint\b|\bpepeW\b|\bpeppyPls\b|\bPETTHEMODS\b|\bPETTHEPEEPO\b|\bPffttt\b|\bPLEASE\b|\bplink\b|\bPog\b|\bPogChomp\b|\bPOGGERS\b|\bPoggersFish\b|\bPOGGIES\b|\bPogMe\b|\bPogO\b|\bPogpega\b|\bPogU\b|\bPogYou\b|\bPointYou\b|\bPOLICE\b|\bPoonPogU\b|\bPoroSad\b|\bppCircle\b|\bppCrazy\b|\bppFall\b|\bppHop\b|\bppHopper\b|\bppJam\b|\bppLava\b|\bppOverheat\b|\bppParty\b|\bppPoof\b|\bPrayge\b|\bPREDICTING\b|\bRafisCheers\b|\bRAGEY\b|\bRainbowPls\b|\bRainbowPlsFAST\b|\bratJAM\b|\bReallyGun\b|\bReallyMad\b|\bREEEE\b|\breeferSad\b|\bRightHand\b|\bRIPBOZO\b|\bSadChamp\b|\bSadge\b|\bSaved\b|\bSaxTime\b|\bSCAMMED\b|\bScared\b|\bSCATTER\b|\bSCHIZO\b|\bSEASONING\b|\bShrug\b|\bSillyChamp\b|\bSisyphus\b|\bSmadge\b|\bSmartPhone\b|\bSMH\b|\bSmileW\b|\bSmoge\b|\bSmokeTime\b|\bSNIFFA\b|\bSoCute\b|\bSpeedLaugh\b|\bspinofdog\b|\bSPRAY\b|\bStab\b|\bStareChamp\b|\bStronge\b|\bsumSmash\b|\bSusge\b|\bSuskayge\b|\bSUSSY\b|\bSuuure\b|\bSWOLLENTITS\b|\bTasty\b|\btechshroom\b|\btetoPls\b|\bTheVoices\b|\bThinkL\b|\bThinkR\b|\bTimeout\b|\bTomfoolery\b|\bTriFi\b|\bTrollDespair\b|\bTrue\b|\bTssk\b|\bTykatoFinger\b|\bUHM\b|\bUNITED\b|\buuh\b|\bVaN\b|\bViolinTime\b|\bwaga\b|\bWaiting\b|\bWAJAJA\b|\bwashed\b|\bwatameBob\b|\bWeirdChamp\b|\bwha\b|\bWhaT\b|\bWHAT\b|\bWhatChamp\b|\bWHOLETHIMCOOK\b|\bWICKED\b|\bwideBmct\b|\bWidega\b|\bwidepeepoHappy\b|\bwidepeepoSad\b|\bwideVIBE\b|\bWokege\b|\bWW\b|\bWYSI\b|\bYayFortnite\b|\bYayOsu\b|\bYEP\b|\bYEPPERS\b|\bYIPPEE\b|\bYouDied\b|\bYuyukoVibe\b|\bZULUL\b|\bzyzzBass\b";
const SWEARS: &str = r"fuck|shit|bitch|dick|cock|retard|idfk|idfc|\bass\b|asscheek|bastard|pussy|slut|arse|bollocks|cunt|vagina|\bbs\b|wtf|penis|\bporn";
const SSLINKS: &str = r"i.imgur.com/\w+|\w+\.s\-ul\.eu/|(uwu.so|gachi.gay)/\w+|file.znxtech.me/f/|ri.nadeko.net/\w+|catgirlsare.sexy/\w+|foxgirlsare.hot/\w+|(files|litter(box)?)\.catbox.moe/\w+\.(png|jpg|jpeg|webp)|i.nuuls.com/\w+\.(png|jpg|jpeg|webp)|img.41f.dev/\w+\.(png|jpg|jpeg|webp)|rimgo.(nohost.network|ducks.party|artemislena.eu)/\w+\.(png|jpg|jpeg|webp)|kappa\.lol/\w+\.(png|jpg|jpeg|webp)|(i\.)?ibb\.co/\w+|img.doitforjanice.eu/|prnt.sc/\w+|femboy.beauty|kappalol.com/\w+|media.sheppsu.me/\w+|(i\.)?gyazo\.com/\w+";
const PATH: &str = "./data/chatlogs/";
const CHATTERS: [&str; 73] = [
    "lv60risu", "enyoti", "claire_deluneee", "kaoran", "NuggetyNugget_",
    "kuroamamiya", "znxtech", "fybakaa", "riyumint", "aasd2gfn", "rrex972", 
    "florin1246", "teamyosh", "getchanned", "tapling", "frumpy4", "soword",
    "bluecrystal004", "kexiv_", "defendium", "inbqq", "utiba", "bulbekk",
    "oathkeepers", "mechanopulsar", "corpsesamadesu", "exersalza", "chaos5had0w",
    "hotkiller1337_", "mstr3", "prodchay", "brew728", "derpyfoxplayz",
    "iamab0b", "aeonim", "stricker1", "kamythol", "deadrote", "bbandi8", 
    "yong1200", "ronawayfromme", "druah", "aychar_", "nebuwua", "nekomegang",
    "13adge", "elfinvoxian", "deltasignaturia", "btmc", "bomb_c4",
    "nahreallysir", "21enty", "confused_cavemen", "styx_e_clap", "uycactus",
    "itsirfan05", "art1295", "sgtpepega", "jurriian", "noelletgs", "techmaster728", 
    "azuwureal", "silicosisnotet", "xdxross", "aelthorn", "sheppsu", "scribnami_code",
    "taiyouh", "deltaleeds", "burbuzik", "sundeiiii_", "lokisenpai_", "schippiies",
];

#[get("/<year>/generate")]
pub async fn generate(year: u32) {
    for n in CHATTERS {
        get_chatter_data(n, year).await.unwrap();
    }
}
#[get("/<year>/<username>")]
pub async fn get_chatter_data(username: &str, year: u32) -> Result<Json<ChatterData>, Status> {
    let username = &username.to_lowercase();
    let file = Path::new("./data/results/").join(format!("{}-{}.json", username, year));
    if file.is_file() {
        let contents = fs::read_to_string(&file).ok();
        let v: ChatterData = json::from_str(&contents.unwrap()).map_err(|_| Status::InternalServerError)?;
        return Ok(Json(v))
    }
    gen_chatter_data(username, year).await
}

pub async fn gen_chatter_data(username: &str, year: u32) -> Result<Json<ChatterData>, Status> {
    let escaped = regex::escape(&username.to_lowercase());

    let mut hourly: Vec<u64> = vec![];
    // whatever the fuck this regex is:
    // ^\[(\d+:?){{3}}\] -- used for matching the start of a line ([hh:mm:ss]), so match \d+ and a : if it is there, 3 times
    // (?:\S+\s+)* -- used ot catch cases where there is foreign characters at the start like for worai: [17:25:59] 我爱 worai: 
    // : -- end of username part
    // .*({}) -- matching the rest of the message
    // (?!.* :{}!) -- neg lookahead for username in irc format
    // (?=.*reply-parent-user-login={}(?:;| )) -- pos lookahead for only matching messages replying to username followed by a space or ; 
    // (?:;| ) -- ending in ; or " "
    // (?=.* :{}!) -- pos lookahead for username in irc format
    // (?=.*reply-parent-user-login=(?!{}(?:;| )) -- pos lookahead for only matching messages user is replying to someone not user
    let messages = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:", escaped), false, true);
    let mention_self = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*\w+:.*@{}", escaped), false, true);
    let mention_others = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*@\w+", escaped), false, true);
    let mention_btmc = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*@btmc", escaped), false, true);
    let links = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*http(s)?://", escaped), false, true);
    let twitter = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*(twitter|x)\.com\/", escaped), false, true);
    let commands = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}: (\!|\-|\=|\+|\>|\$|\%)\w+", escaped), false, true);
    let replied_to_self = count_chatter_regex(year, format!(r"^(?!.* :{}!)(?=.*reply-parent-user-login={}(?:;| )).*$", escaped, escaped), true, true);
    let replied_to_others = count_chatter_regex(year, format!(r"^(?=.* :{}!)(?=.*reply-parent-user-login=(?!{}(?:;| ))[^; \r\n]+(?:;| )).*$", escaped, escaped), true, true);
    let swears = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*({})", escaped, SWEARS), false, true); // gulp
    let emotes = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*({})", escaped, EMOTES), false, false);
    let dailies = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*({})", escaped, DLES), false, false);
    let screenshots = count_chatter_regex(year, format!(r"^\[(\d+:?){{3}}\]\s+(?:\S+\s+)*{}:.*({})", escaped, SSLINKS), false, true);
    let (
        messages, 
        mention_self, 
        mention_others, 
        mention_btmc, 
        links, 
        commands, 
        replied_to_self,
        replied_to_others,
        swears,
        emotes,
        dailies,
        twitter,
        screenshots,
    ) = tokio::try_join!(messages, mention_self, mention_others, mention_btmc, links, commands, replied_to_self, replied_to_others, swears, emotes, dailies, twitter, screenshots).map_err(|_| Status::InternalServerError)?;
    
    for i in 0..24 {
        hourly.push(count_chatter_regex(year, format!(r"^\[0?{}:(\d+:?){{2}}\]\s+(?:\S+\s+)*{}:", i, escaped), false, true).await.unwrap());
    }

    let js = ChatterData {
        messages, mention_self, mention_others, mention_btmc, links, commands, replied_to_self, replied_to_others, swears, hourly, emotes, dailies, twitter, screenshots,
        ..Default::default()
    };
    create_res_file(js.clone(), escaped, year).await;
    Ok(Json(js))
}

pub async fn count_chatter_regex(year: u32, rgx: String, irc: bool, case: bool) -> Result<u64, Error> {
    tokio::task::spawn_blocking(move || {
        count_chatter_regex_sync(year, rgx, irc, case)
    }).await.expect("panicked")
}

pub fn count_chatter_regex_sync(year: u32, rgx: String, irc: bool, case: bool) -> Result<u64, Error> {
    // irc used for searching in irc logs for shit like reply data
    let inst = Instant::now();
    let matcher = RegexMatcherBuilder::new().caseless(case).build(&rgx)?;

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

pub async fn create_res_file(data: ChatterData, username: String, year: u32) -> std::io::Result<()> {
    let file = Path::new("./data/results/").join(format!("{}-{}.json", username, year));
    let text = json::to_string(&data)?;
    if !file.is_file() {
        fs::write(file, text)?;
    }
    Ok(())
}