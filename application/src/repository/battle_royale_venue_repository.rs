use domain::model::battle_royale_venue::BattleRoyaleVenue;

pub trait BattleRoyaleVenueRepository {
    fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, Error>;
    fn get_all(&self) -> Vec<BattleRoyaleVenue>;
    fn set(&self, battle_royale_venue: BattleRoyaleVenue);
    fn remove(&self, guild_id: &str) -> Result<(), Error>;
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("entry not found")]
    EntryNotFound(String),
}
