use domain::model::battle_royale_champion::BattleRoyaleChampion;

pub trait BattleRoyaleChampionRepository {
    fn get(&self, guild_id: &str) -> Result<BattleRoyaleChampion, Error>;
    fn set(&self, battle_royale_champion: BattleRoyaleChampion);
    fn remove(&self, guild_id: &str) -> Result<(), Error>;
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("entry not found")]
    EntryNotFound(String),
}
