use crate::repository::battle_royale_repository;
use crate::repository::battle_royale_repository::BattleRoyaleRepository;
use crate::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use chrono::{DateTime, Utc};
use domain::model::battle_royale;
use domain::model::battle_royale::CombatantRegistration;
use domain::value_object::battle_royale::combatant::Combatant;
use domain::value_object::user_id::UserId;
use std::sync::Arc;

pub struct JoinBattleRoyaleUseCase {
    battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
    battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
}

impl JoinBattleRoyaleUseCase {
    pub fn new(
        battle_royale_repository: Arc<dyn BattleRoyaleRepository + Send + Sync>,
        battle_royale_guild_lock: Arc<BattleRoyaleGuildLock>,
    ) -> Self {
        Self {
            battle_royale_repository,
            battle_royale_guild_lock,
        }
    }

    /// Enters a character into the round being recruited, replacing the one the same participant
    /// entered before — the character is keyed by its owner rather than by its name, so one
    /// participant always fights with exactly one character however they rename it.
    ///
    /// The character belongs to that round alone, so it is gone once the battle has been posted.
    pub async fn run(
        &self,
        guild_id: &str,
        participant_id: &UserId,
        participant_display_name: &str,
        character_name: &str,
        character_profile: &str,
        at: &DateTime<Utc>,
    ) -> Result<UseCaseResult, Error> {
        let _guild_lock_guard = self.battle_royale_guild_lock.lock(guild_id).await;

        let mut battle_royale = match self.battle_royale_repository.get_by_guild_id(guild_id) {
            Ok(battle_royale) => battle_royale,
            Err(battle_royale_repository::GetByGuildIdError::EntryNotFound(_)) => {
                return Err(Error::NotRecruiting);
            }
        };

        let combatant = Combatant::new(
            participant_id.clone(),
            participant_display_name.to_string(),
            character_name.to_string(),
            character_profile.to_string(),
            *at,
        );
        let combatant_registration = battle_royale
            .register_combatant(combatant)
            .map_err(Error::from_domain_error)?;

        let use_case_result = UseCaseResult {
            combatant_registration,
            combatant_count: battle_royale.combatants().len(),
            starts_at: *battle_royale.starts_at(),
            announcement_channel_id: battle_royale.announcement_channel_id().to_string(),
        };
        self.battle_royale_repository.set(battle_royale);

        Ok(use_case_result)
    }
}

pub struct UseCaseResult {
    pub combatant_registration: CombatantRegistration,
    pub combatant_count: usize,
    pub starts_at: DateTime<Utc>,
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

impl Error {
    fn from_domain_error(error: battle_royale::RegisterCombatantError) -> Self {
        match error {
            battle_royale::RegisterCombatantError::AlreadyClosed => Self::AlreadyClosed,
            battle_royale::RegisterCombatantError::RosterFull => Self::RosterFull,
        }
    }
}
