use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use std::sync::Arc;

/// Removes the stand-ins a round was tried out with, leaving the combatants the members entered.
pub struct ClearBattleRoyaleTestCombatantsUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
}

impl ClearBattleRoyaleTestCombatantsUseCase {
    pub fn new(battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>) -> Self {
        Self {
            battle_royale_repository,
        }
    }

    pub fn run(&self, guild_id: &str, at: &DateTime<Utc>) -> Result<UseCaseResult, Error> {
        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::Error::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        let removed_count =
            battle_royale
                .remove_test_combatants(at)
                .map_err(|error| match error {
                    battle_royale::Error::AlreadyClosed => Error::AlreadyClosed,
                    battle_royale::Error::CombatantNotFound => Error::NotRecruiting,
                    // Clearing only ever frees slots, so a full roster cannot be reported here
                    battle_royale::Error::RosterFull => Error::NotRecruiting,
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
