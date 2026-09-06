use domain::model::battle_royale_venue::BattleRoyaleVenue;

pub trait BattleRoyaleVenueRepository {
    fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError>;
    fn get_all(&self) -> Vec<BattleRoyaleVenue>;
    fn set(&self, battle_royale_venue: BattleRoyaleVenue);
    fn remove(&self, guild_id: &str) -> Result<(), RemoveError>;
}

#[derive(thiserror::Error, Debug)]
pub enum GetError {
    #[error("entry not found")]
    EntryNotFound(String),
}

#[derive(thiserror::Error, Debug)]
pub enum RemoveError {
    #[error("entry not found")]
    EntryNotFound(String),
}
