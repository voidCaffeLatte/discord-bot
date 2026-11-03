use crate::value_object::battle_royale::combatant::Combatant;
use crate::value_object::battle_royale::participant_id::ParticipantId;
use crate::value_object::battle_royale::phase::Phase;
use crate::value_object::user_id::UserId;
use chrono::{DateTime, Utc};

/// A character belongs to the round it was entered in and never outlives it, so every round starts
/// from an empty roster and members enter again while it is recruiting.
#[derive(Clone, Debug)]
pub struct BattleRoyale {
    id: Id,
    guild_id: String,
    announcement_channel_id: String,
    combatants: Vec<Combatant>,
    opened_at: DateTime<Utc>,
    starts_at: DateTime<Utc>,
    phase: Phase,
}

impl BattleRoyale {
    /// The most combatants one round is fought between, the champion of the last round included.
    ///
    /// Both the prompt the battle is generated from and the result posted back grow with the
    /// roster, so this keeps either within a size that stays readable.
    pub const MAXIMUM_COMBATANT_COUNT: usize = 10;

    pub fn open(
        guild_id: String,
        announcement_channel_id: String,
        opened_at: DateTime<Utc>,
        starts_at: DateTime<Utc>,
    ) -> Self {
        let id = Id(format!("{}-{}", guild_id, opened_at.timestamp()));

        Self {
            id,
            guild_id,
            announcement_channel_id,
            combatants: Vec::new(),
            opened_at,
            starts_at,
            phase: Phase::Recruiting,
        }
    }

    pub fn register_combatant(
        &mut self,
        combatant: Combatant,
    ) -> Result<CombatantRegistration, RegisterCombatantError> {
        if self.is_closed(combatant.registered_at()) {
            return Err(RegisterCombatantError::AlreadyClosed);
        }

        let registered_index = self.combatants.iter().position(|registered_combatant| {
            registered_combatant.participant_id() == combatant.participant_id()
        });

        match registered_index {
            Some(index) => {
                self.combatants[index] = combatant;
                Ok(CombatantRegistration::Updated)
            }
            None => {
                // Rewriting a character leaves the roster the size it was, so only a newcomer can
                // ever overfill it
                if self.combatants.len() >= Self::MAXIMUM_COMBATANT_COUNT {
                    return Err(RegisterCombatantError::RosterFull);
                }

                self.combatants.push(combatant);
                Ok(CombatantRegistration::Created)
            }
        }
    }

    pub fn remove_combatant(
        &mut self,
        user_id: &UserId,
        at: &DateTime<Utc>,
    ) -> Result<(), RemoveCombatantError> {
        if self.is_closed(at) {
            return Err(RemoveCombatantError::AlreadyClosed);
        }

        let participant_id = ParticipantId::Member(user_id.clone());
        let registered_index = self
            .combatants
            .iter()
            .position(|registered_combatant| {
                registered_combatant.participant_id() == &participant_id
            })
            .ok_or(RemoveCombatantError::CombatantNotFound)?;
        self.combatants.remove(registered_index);

        Ok(())
    }

    pub fn remove_test_combatants(
        &mut self,
        at: &DateTime<Utc>,
    ) -> Result<usize, RemoveTestCombatantsError> {
        if self.is_closed(at) {
            return Err(RemoveTestCombatantsError::AlreadyClosed);
        }

        let combatant_count = self.combatants.len();
        self.combatants
            .retain(|combatant| !combatant.combatant_kind().is_test());

        Ok(combatant_count - self.combatants.len())
    }

    /// Brings the battle forward to `at`, so that the round stops recruiting right away and is
    /// fought out by the next scheduled finish instead of at the hour it was opened towards.
    pub fn close(&mut self, at: &DateTime<Utc>) -> Result<(), CloseError> {
        if self.is_closed(at) {
            return Err(CloseError::AlreadyClosed);
        }

        self.starts_at = *at;

        Ok(())
    }

    pub fn is_closed(&self, at: &DateTime<Utc>) -> bool {
        self.phase != Phase::Recruiting || *at >= self.starts_at
    }

    /// Claims a closed round for its battle, so that only one task ever fights it out.
    pub fn start_fighting(&mut self, at: &DateTime<Utc>) -> Result<(), StartFightingError> {
        if self.phase != Phase::Recruiting {
            return Err(StartFightingError::AlreadyStarted);
        }
        if !self.is_closed(at) {
            return Err(StartFightingError::StillRecruiting);
        }

        self.phase = Phase::Fighting;

        Ok(())
    }

    pub fn finish(&mut self) {
        self.phase = Phase::Finished;
    }

    pub fn id(&self) -> &Id {
        &self.id
    }

    pub fn guild_id(&self) -> &str {
        self.guild_id.as_str()
    }

    pub fn announcement_channel_id(&self) -> &str {
        self.announcement_channel_id.as_str()
    }

    pub fn combatants(&self) -> &[Combatant] {
        &self.combatants
    }

    pub fn opened_at(&self) -> &DateTime<Utc> {
        &self.opened_at
    }

    pub fn starts_at(&self) -> &DateTime<Utc> {
        &self.starts_at
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Id(pub String);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CombatantRegistration {
    Created,
    Updated,
}

#[derive(thiserror::Error, Debug)]
pub enum RegisterCombatantError {
    #[error("battle royale is already closed")]
    AlreadyClosed,

    #[error("roster is full")]
    RosterFull,
}

#[derive(thiserror::Error, Debug)]
pub enum RemoveCombatantError {
    #[error("battle royale is already closed")]
    AlreadyClosed,

    #[error("combatant is not entered")]
    CombatantNotFound,
}

#[derive(thiserror::Error, Debug)]
pub enum RemoveTestCombatantsError {
    #[error("battle royale is already closed")]
    AlreadyClosed,
}

#[derive(thiserror::Error, Debug)]
pub enum CloseError {
    #[error("battle royale is already closed")]
    AlreadyClosed,
}

#[derive(thiserror::Error, Debug)]
pub enum StartFightingError {
    #[error("battle royale is still recruiting")]
    StillRecruiting,

    #[error("battle royale has already started fighting")]
    AlreadyStarted,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::battle_royale_champion::BattleRoyaleChampion;
    use chrono::TimeZone;
    use rstest::rstest;

    fn tokyo(hour: u32, minute: u32) -> DateTime<Utc> {
        chrono_tz::Asia::Tokyo
            .with_ymd_and_hms(2026, 8, 26, hour, minute, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn battle_royale() -> BattleRoyale {
        BattleRoyale::open(
            "guild1".to_string(),
            "channel1".to_string(),
            tokyo(21, 0),
            tokyo(22, 0),
        )
    }

    fn combatant(
        user_id: &str,
        character_profile: &str,
        registered_at: DateTime<Utc>,
    ) -> Combatant {
        Combatant::new(
            UserId(user_id.to_string()),
            "participant".to_string(),
            "a hero".to_string(),
            character_profile.to_string(),
            registered_at,
        )
    }

    fn champion_combatant(registered_at: DateTime<Utc>) -> Combatant {
        Combatant::new_as_champion(
            &BattleRoyaleChampion::new(
                "guild1".to_string(),
                "participant".to_string(),
                "a hero".to_string(),
                "a swordsman".to_string(),
                registered_at,
            ),
            registered_at,
        )
    }

    fn test_combatant(test_name: &str, registered_at: DateTime<Utc>) -> Combatant {
        Combatant::new_for_test(
            test_name.to_string(),
            "a stand-in".to_string(),
            registered_at,
        )
    }

    #[test]
    fn open_should_start_recruiting_with_an_empty_roster() {
        let battle_royale = battle_royale();
        assert_eq!(*battle_royale.phase(), Phase::Recruiting);
        assert!(battle_royale.combatants().is_empty());
    }

    #[test]
    fn open_should_derive_id_from_guild_id_and_opened_at() {
        let expected = format!("guild1-{}", tokyo(21, 0).timestamp());
        assert_eq!(battle_royale().id().0, expected);
    }

    #[test]
    fn register_combatant_should_append_combatants_of_different_participants() {
        let mut battle_royale = battle_royale();

        let registration = battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap();
        assert_eq!(registration, CombatantRegistration::Created);

        let registration = battle_royale
            .register_combatant(combatant("user2", "an archer", tokyo(21, 20)))
            .unwrap();
        assert_eq!(registration, CombatantRegistration::Created);

        assert_eq!(battle_royale.combatants().len(), 2);
    }

    #[test]
    fn register_combatant_should_overwrite_the_combatant_of_the_same_participant() {
        let mut battle_royale = battle_royale();
        battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap();

        let registration = battle_royale
            .register_combatant(combatant("user1", "an archer", tokyo(21, 30)))
            .unwrap();

        assert_eq!(registration, CombatantRegistration::Updated);
        assert_eq!(battle_royale.combatants().len(), 1);
        assert_eq!(
            battle_royale.combatants()[0].character_profile(),
            "an archer"
        );
    }

    #[test]
    fn register_combatant_should_be_rejected_once_the_roster_is_full() {
        let mut battle_royale = battle_royale();
        for index in 0..BattleRoyale::MAXIMUM_COMBATANT_COUNT {
            battle_royale
                .register_combatant(combatant(
                    &format!("user{}", index),
                    "a swordsman",
                    tokyo(21, 10),
                ))
                .unwrap();
        }

        let error = battle_royale
            .register_combatant(combatant("latecomer", "an archer", tokyo(21, 20)))
            .unwrap_err();

        assert!(matches!(error, RegisterCombatantError::RosterFull));
        assert_eq!(
            battle_royale.combatants().len(),
            BattleRoyale::MAXIMUM_COMBATANT_COUNT
        );
    }

    // Rewriting a character does not grow the roster, so a full one must not lock its own
    // combatants out of changing what they entered
    #[test]
    fn register_combatant_should_still_overwrite_when_the_roster_is_full() {
        let mut battle_royale = battle_royale();
        for index in 0..BattleRoyale::MAXIMUM_COMBATANT_COUNT {
            battle_royale
                .register_combatant(combatant(
                    &format!("user{}", index),
                    "a swordsman",
                    tokyo(21, 10),
                ))
                .unwrap();
        }

        let registration = battle_royale
            .register_combatant(combatant("user0", "an archer", tokyo(21, 20)))
            .unwrap();

        assert_eq!(registration, CombatantRegistration::Updated);
        assert_eq!(
            battle_royale.combatants().len(),
            BattleRoyale::MAXIMUM_COMBATANT_COUNT
        );
        assert_eq!(
            battle_royale.combatants()[0].character_profile(),
            "an archer"
        );
    }

    #[test]
    fn register_combatant_should_be_rejected_once_the_battle_starts() {
        let mut battle_royale = battle_royale();
        let error = battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(22, 0)))
            .unwrap_err();

        assert!(matches!(error, RegisterCombatantError::AlreadyClosed));
        assert!(battle_royale.combatants().is_empty());
    }

    #[test]
    fn remove_combatant_should_drop_only_the_given_participant() {
        let mut battle_royale = battle_royale();
        battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap();
        battle_royale
            .register_combatant(combatant("user2", "an archer", tokyo(21, 20)))
            .unwrap();

        battle_royale
            .remove_combatant(&UserId("user1".to_string()), &tokyo(21, 30))
            .unwrap();

        assert_eq!(battle_royale.combatants().len(), 1);
        assert_eq!(
            battle_royale.combatants()[0].participant_id(),
            &ParticipantId::Member(UserId("user2".to_string()))
        );
    }

    #[test]
    fn remove_combatant_should_report_a_participant_who_never_entered() {
        let mut battle_royale = battle_royale();
        let error = battle_royale
            .remove_combatant(&UserId("user1".to_string()), &tokyo(21, 30))
            .unwrap_err();

        assert!(matches!(error, RemoveCombatantError::CombatantNotFound));
    }

    #[test]
    fn remove_test_combatants_should_keep_the_combatants_the_members_entered() {
        let mut battle_royale = battle_royale();
        battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap();
        battle_royale
            .register_combatant(test_combatant("dummy1", tokyo(21, 20)))
            .unwrap();
        battle_royale
            .register_combatant(test_combatant("dummy2", tokyo(21, 30)))
            .unwrap();

        let removed_count = battle_royale
            .remove_test_combatants(&tokyo(21, 40))
            .unwrap();

        assert_eq!(removed_count, 2);
        assert_eq!(battle_royale.combatants().len(), 1);
        assert_eq!(
            battle_royale.combatants()[0].participant_id(),
            &ParticipantId::Member(UserId("user1".to_string()))
        );
    }

    // Only the stand-ins are swept away, so the champion stays to defend its title
    #[test]
    fn remove_test_combatants_should_keep_the_champion() {
        let mut battle_royale = battle_royale();
        battle_royale
            .register_combatant(champion_combatant(tokyo(21, 0)))
            .unwrap();
        battle_royale
            .register_combatant(test_combatant("dummy1", tokyo(21, 20)))
            .unwrap();

        let removed_count = battle_royale
            .remove_test_combatants(&tokyo(21, 40))
            .unwrap();

        assert_eq!(removed_count, 1);
        assert_eq!(battle_royale.combatants().len(), 1);
        assert!(battle_royale.combatants()[0].combatant_kind().is_champion());
    }

    // The champion is entered under an ID of its own, so the participant who won with it last time
    // can enter a new character without taking its place
    #[test]
    fn register_combatant_should_keep_the_champion_when_a_member_enters() {
        let mut battle_royale = battle_royale();
        battle_royale
            .register_combatant(champion_combatant(tokyo(21, 0)))
            .unwrap();

        let registration = battle_royale
            .register_combatant(combatant("user1", "an archer", tokyo(21, 10)))
            .unwrap();

        assert_eq!(registration, CombatantRegistration::Created);
        assert_eq!(battle_royale.combatants().len(), 2);
    }

    // The starting moment itself is already closed, one moment before it is not
    #[rstest]
    #[case(tokyo(21, 59), false)]
    #[case(tokyo(22, 0), true)]
    #[case(tokyo(22, 1), true)]
    fn is_closed_should_switch_when_the_battle_starts(
        #[case] at: DateTime<Utc>,
        #[case] expected: bool,
    ) {
        assert_eq!(battle_royale().is_closed(&at), expected);
    }

    // An administrator can finish a round ahead of time, which must close it right away
    #[test]
    fn is_closed_should_be_true_once_finished_even_before_the_battle_starts() {
        let mut battle_royale = battle_royale();
        battle_royale.finish();
        assert!(battle_royale.is_closed(&tokyo(21, 10)));
    }

    // Closing a round ahead of time only moves its battle up, which is what lets the scheduler
    // fight it out on its next round of work
    #[test]
    fn close_should_bring_the_battle_forward() {
        let mut battle_royale = battle_royale();

        battle_royale.close(&tokyo(21, 30)).unwrap();

        assert_eq!(*battle_royale.starts_at(), tokyo(21, 30));
        assert_eq!(*battle_royale.phase(), Phase::Recruiting);
        assert!(battle_royale.is_closed(&tokyo(21, 30)));
    }

    #[test]
    fn close_should_be_rejected_once_the_battle_starts() {
        let mut battle_royale = battle_royale();

        let error = battle_royale.close(&tokyo(22, 30)).unwrap_err();

        assert!(matches!(error, CloseError::AlreadyClosed));
        assert_eq!(*battle_royale.starts_at(), tokyo(22, 0));
    }

    #[test]
    fn register_combatant_should_be_rejected_once_closed() {
        let mut battle_royale = battle_royale();
        battle_royale.close(&tokyo(21, 30)).unwrap();

        let error = battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 40)))
            .unwrap_err();

        assert!(matches!(error, RegisterCombatantError::AlreadyClosed));
    }

    #[test]
    fn start_fighting_should_close_the_round() {
        let mut battle_royale = battle_royale();

        battle_royale.start_fighting(&tokyo(22, 0)).unwrap();

        assert_eq!(*battle_royale.phase(), Phase::Fighting);
        assert!(battle_royale.is_closed(&tokyo(21, 10)));
    }

    #[test]
    fn start_fighting_should_be_rejected_before_the_battle_starts() {
        let mut battle_royale = battle_royale();

        let error = battle_royale.start_fighting(&tokyo(21, 59)).unwrap_err();

        assert!(matches!(error, StartFightingError::StillRecruiting));
        assert_eq!(*battle_royale.phase(), Phase::Recruiting);
    }

    // A round claimed by one task must not be fought out a second time by another
    #[test]
    fn start_fighting_should_be_rejected_once_started() {
        let mut battle_royale = battle_royale();
        battle_royale.start_fighting(&tokyo(22, 0)).unwrap();

        let error = battle_royale.start_fighting(&tokyo(22, 1)).unwrap_err();

        assert!(matches!(error, StartFightingError::AlreadyStarted));
    }

    #[test]
    fn register_combatant_should_be_rejected_once_fighting() {
        let mut battle_royale = battle_royale();
        battle_royale.start_fighting(&tokyo(22, 0)).unwrap();

        let error = battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap_err();

        assert!(matches!(error, RegisterCombatantError::AlreadyClosed));
    }

    #[test]
    fn register_combatant_should_be_rejected_once_finished() {
        let mut battle_royale = battle_royale();
        battle_royale.finish();

        let error = battle_royale
            .register_combatant(combatant("user1", "a swordsman", tokyo(21, 10)))
            .unwrap_err();

        assert!(matches!(error, RegisterCombatantError::AlreadyClosed));
    }
}
