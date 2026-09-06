use application::repository::battle_royale_champion_repository::{
    BattleRoyaleChampionRepository, GetError, RemoveError,
};
use dashmap::DashMap;
use domain::model::battle_royale_champion::BattleRoyaleChampion;

pub struct InMemoryBattleRoyaleChampionRepository {
    battle_royale_champions: DashMap<String, BattleRoyaleChampion>,
}

impl Default for InMemoryBattleRoyaleChampionRepository {
    fn default() -> Self {
        Self {
            battle_royale_champions: DashMap::new(),
        }
    }
}

impl InMemoryBattleRoyaleChampionRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl BattleRoyaleChampionRepository for InMemoryBattleRoyaleChampionRepository {
    fn get(&self, guild_id: &str) -> Result<BattleRoyaleChampion, GetError> {
        let guild_id = guild_id.to_string();
        self.battle_royale_champions
            .get(&guild_id)
            .map(|entry| entry.clone())
            .ok_or(GetError::EntryNotFound(guild_id))
    }

    fn set(&self, battle_royale_champion: BattleRoyaleChampion) {
        self.battle_royale_champions.insert(
            battle_royale_champion.guild_id().to_string(),
            battle_royale_champion,
        );
    }

    fn remove(&self, guild_id: &str) -> Result<(), RemoveError> {
        let guild_id = guild_id.to_string();
        self.battle_royale_champions
            .remove(&guild_id)
            .map(|_| ())
            .ok_or(RemoveError::EntryNotFound(guild_id))
    }
}
