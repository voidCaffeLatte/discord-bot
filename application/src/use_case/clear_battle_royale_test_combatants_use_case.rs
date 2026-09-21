use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use std::sync::Arc;

/// Removes the stand-ins a round was tried out with, leaving the combatants the members entered.
pub struct ClearBattleRoyaleTestCombatantsUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl ClearBattleRoyaleTestCombatantsUseCase {
    pub fn new(
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    ) -> Self {
        Self {
            battle_royale_repository,
            battle_royale_guild_lock,
        }
    }

    pub async fn run(&self, guild_id: &str, at: &DateTime<Utc>) -> Result<UseCaseResult, Error> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::GetByGuildIdError::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        let removed_count =
            battle_royale
                .remove_test_combatants(at)
                .map_err(|error| match error {
                    battle_royale::RemoveTestCombatantsError::AlreadyClosed => Error::AlreadyClosed,
                })?;

        let use_case_result = UseCaseResult {
            removed_count,
            combatant_count: battle_royale.combatants().len(),
        };
        self.battle_royale_repository.set(battle_royale);

        Ok(use_case_result)
    }
}

pub struct UseCaseResult {
    pub removed_count: usize,
    pub combatant_count: usize,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale is not recruiting")]
    NotRecruiting,

    #[error("battle royale is already closed")]
    AlreadyClosed,
}
