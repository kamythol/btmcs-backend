use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Seeds {
    pub(crate) overworld: Overworld,
    pub(crate) nether: Nether
}
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Overworld {
    pub(crate) temple: SeedStats,
    pub(crate) shipwreck: SeedStats,
    pub(crate) rp: SeedStats,
    pub(crate) village: SeedStats,
    pub(crate) bt: SeedStats,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Nether {
    pub(crate) bridge: SeedStats,
    pub(crate) stables: SeedStats,
    pub(crate) treasure: SeedStats,
    pub(crate) housing: SeedStats
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct SeedStats {
    pub(crate) deaths: i64,
    pub(crate) total_ms: i64,
    pub(crate) wins: i64,
    pub(crate) matches: i64,
    pub(crate) elo_gain: i64,
    pub(crate) average_ms: i64,
    pub(crate) average: String
}

impl SeedStats {
    fn average_ms(&self) -> Option<i64> {
        if self.matches == 0 { None }
        else { Some(self.total_ms / self.matches) }
    }
}


