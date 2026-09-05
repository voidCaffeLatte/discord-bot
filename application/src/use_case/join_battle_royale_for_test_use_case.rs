use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use domain::model::battle_royale::CombatantRegistration;
use domain::value_object::battle_royale::combatant::Combatant;
use std::sync::Arc;

/// Enters a combatant that no member owns, so that a round can be tried out without waiting for
/// enough members to enter.
pub struct JoinBattleRoyaleForTestUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
}

impl JoinBattleRoyaleForTestUseCase {
    pub fn new(battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>) -> Self {
        Self {
            battle_royale_repository,
        }
    }

    /// Stand-ins are told apart by their name, so entering the same name again rewrites the same
    /// stand-in rather than filling the roster up with another one.
    pub fn run(
        &self,
        guild_id: &str,
        test_name: &str,
        character_profile: &str,
        at: &DateTime<Utc>,
    ) -> Result<UseCaseResult, Error> {
        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::Error::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        let combatant =
            Combatant::new_for_test(test_name.to_string(), character_profile.to_string(), *at);
        let combatant_registration =
            battle_royale
                .register_combatant(combatant)
                .map_err(|error| match error {
                    battle_royale::Error::AlreadyClosed => Error::AlreadyClosed,
                    battle_royale::Error::CombatantNotFound => Error::NotRecruiting,
                    battle_royale::Error::RosterFull => Error::RosterFull,
                })?;

        let use_case_result = UseCaseResult {
            combatant_registration,
            test_name: test_name.to_string(),
            character_profile: character_profile.to_string(),
            combatant_count: battle_royale.combatants().len(),
            announcement_channel_id: battle_royale.announcement_channel_id().to_string(),
        };
        self.battle_royale_repository.set(battle_royale);

        Ok(use_case_result)
    }
}

pub struct UseCaseResult {
    pub combatant_registration: CombatantRegistration,
    pub test_name: String,
    pub character_profile: String,
    pub combatant_count: usize,
    pub announcement_channel_id: String,
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("battle royale is not recruiting")]
    NotRecruiting,

    #[error("battle royale is already closed")]
    AlreadyClosed,

    #[error("roster is full")]
    RosterFull,
}
