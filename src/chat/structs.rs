use rocket::serde::{Deserialize, Serialize};

// "you" = input chatter
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct ChatterData {
    pub(crate) messages: u64, // msg count
    pub(crate) mention_others: u64, // times you @'d others
    pub(crate) mention_self: u64, // times others @'d you
    pub(crate) mention_btmc: u64, // times you @'d btmc
    pub(crate) replied_to_self: u64, // times others replied to you
    pub(crate) replied_to_others: u64, // times you replied to others
    pub(crate) swears: u64, // msgs containing swears
    pub(crate) links: u64, // msgs containing links
    pub(crate) emotes: u64, // msgs with emotes
    pub(crate) dailies: u64, // posts of daily game results
    pub(crate) commands: u64, // times you ran commands
    pub(crate) screenshots: u64, // msgs with link to an image/ss [imgur, s-ul, uwu, znxtech.me, ri.nadeko.net, ]
    pub(crate) twitter: u64, // msgs with link to twitter
    pub(crate) hourly: Vec<u64>, // vector to use for hourly chatting data, used for graph on site?
    pub(crate) top_emotes: Vec<Emote>, // most used emotes
}

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct Emote {
    pub(crate) name: String,
    pub(crate) count: u64,
}