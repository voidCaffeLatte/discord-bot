use domain::model::battle_royale_champion::BattleRoyaleChampion;

pub trait BattleRoyaleChampionRepository {
    fn get(&self, guild_id: &str) -> Result<BattleRoyaleChampion, GetError>;
    fn set(&self, battle_royale_champion: BattleRoyaleChampion);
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
