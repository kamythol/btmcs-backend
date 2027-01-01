#[macro_use] extern crate rocket;
use rocket_cors::{AllowedOrigins, CorsOptions};
use crate::{
    chat::wrapped, socials::{twitch as Twitch}
};

mod seed;
mod emotedle;
mod chat;
mod socials;

#[get("/ping")]
fn ping() -> String {
    return "ok".to_string()
}

#[launch]
fn rocket() -> _ {
    let cors = CorsOptions {
        allowed_origins: AllowedOrigins::all(),
        ..Default::default()
    }.to_cors().expect("cors failed");

    rocket::build()
        .attach(cors)
        .mount("/", routes![ping])
        .mount("/random", routes![emotedle::emote])
        .mount("/real", routes![emotedle::emotename])
        // .mount("/youtube", routes![YT::get_subs])
        // .mount("/youtube", routes![YT::get_total_views])
        // .mount("/youtube", routes![YT::get_total_videos])
        .mount("/twitch", routes![Twitch::twitchinfo])
        .mount("/twitch", routes![Twitch::followers])
        .mount("/twitch", routes![Twitch::latest_streams])
        // .mount("/twitter", routes![Twitter::get_followers])
        .mount("/chat-wrapped", routes![wrapped::get_chatter_data])
        // .mount("/chat-wrapped", routes![wrapped::gen_data])
}