use crate::model::battle_royale_champion::BattleRoyaleChampion;
use crate::value_object::battle_royale::combatant_kind::CombatantKind;
use crate::value_object::user_id::UserId;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug)]
pub struct Combatant {
    participant_id: UserId,
    participant_display_name: String,
    character_name: String,
    character_profile: String,
    scars: Vec<String>,
    combatant_kind: CombatantKind,
    registered_at: DateTime<Utc>,
}

impl Combatant {
    pub fn new(
        participant_id: UserId,
        participant_display_name: String,
        character_name: String,
        character_profile: String,
        registered_at: DateTime<Utc>,
    ) -> Self {
        Self {
            participant_id,
            participant_display_name,
            character_name,
            character_profile,
            combatant_kind: CombatantKind::Member,
            scars: Vec::new(),
            registered_at,
        }
    }

    /// Enters a stand-in that no member owns, so that a round can be tried out without waiting for
    /// the members to gather.
    ///
    /// Stand-ins are told apart by their name rather than by an owner, so entering the same name
    /// again rewrites the same stand-in.
    pub fn new_for_test(
        test_name: String,
        character_profile: String,
        registered_at: DateTime<Utc>,
    ) -> Self {
        Self {
            participant_id: Self::test_participant_id(&test_name),
            character_name: test_name.clone(),
            participant_display_name: test_name,
            character_profile,
            combatant_kind: CombatantKind::Test,
            scars: Vec::new(),
            registered_at,
        }
    }

    /// Enters the champion of the guild's last round, so that a newly opened round already has a
    /// title to be taken from somebody.
    ///
    /// The character keeps the display name of the participant who won with it, but not their
    /// participant ID: it is entered under [`Self::CHAMPION_PARTICIPANT_ID`] instead, which leaves
    /// that participant free to enter a new character of their own.
    pub fn new_as_champion(
        battle_royale_champion: &BattleRoyaleChampion,
        registered_at: DateTime<Utc>,
    ) -> Self {
        Self {
            participant_id: UserId(Self::CHAMPION_PARTICIPANT_ID.to_string()),
            participant_display_name: battle_royale_champion
                .participant_display_name()
                .to_string(),
            character_name: battle_royale_champion.character_name().to_string(),
            character_profile: battle_royale_champion.character_profile().to_string(),
            combatant_kind: CombatantKind::Champion,
            scars: battle_royale_champion.scars().to_vec(),
            registered_at,
        }
    }

    /// A real participant ID is a Discord user ID and therefore always numeric, so this prefix can
    /// never collide with one.
    pub fn test_participant_id(test_name: &str) -> UserId {
        UserId(format!("test-{}", test_name))
    }

    /// A real participant ID is a Discord user ID and therefore always numeric, so this can never
    /// collide with one.
    pub const CHAMPION_PARTICIPANT_ID: &'static str = "champion";

    pub fn participant_id(&self) -> &UserId {
        &self.participant_id
    }

    pub fn participant_display_name(&self) -> &str {
        self.participant_display_name.as_str()
    }

    pub fn character_name(&self) -> &str {
        self.character_name.as_str()
    }

    pub fn character_profile(&self) -> &str {
        self.character_profile.as_str()
    }

    pub fn combatant_kind(&self) -> CombatantKind {
        self.combatant_kind
    }

    pub fn scars(&self) -> &[String] {
        &self.scars
    }

    pub fn registered_at(&self) -> &DateTime<Utc> {
        &self.registered_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn tokyo(hour: u32, minute: u32) -> DateTime<Utc> {
        chrono_tz::Asia::Tokyo
            .with_ymd_and_hms(2026, 8, 26, hour, minute, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn combatant(character_name: &str) -> Combatant {
        Combatant::new(
            UserId("user1".to_string()),
            "participant".to_string(),
            character_name.to_string(),
            "a swordsman".to_string(),
            tokyo(21, 10),
        )
    }

    #[test]
    fn new_should_produce_a_combatant_of_a_member() {
        let combatant = combatant("a hero");
        assert!(!combatant.combatant_kind().is_test());
        assert_eq!(combatant.participant_id().0, "user1");
        assert_eq!(combatant.character_name(), "a hero");
    }

    // A stand-in has no owner to be told apart from, so it fights under the name that entered it
    #[test]
    fn new_for_test_should_name_the_character_after_the_stand_in() {
        let combatant = Combatant::new_for_test(
            "dummy1".to_string(),
            "a stand-in".to_string(),
            tokyo(21, 10),
        );
        assert_eq!(combatant.character_name(), "dummy1");
        assert_eq!(combatant.participant_display_name(), "dummy1");
    }

    #[test]
    fn new_for_test_should_produce_a_stand_in_named_after_the_given_name() {
        let combatant = Combatant::new_for_test(
            "dummy1".to_string(),
            "a stand-in".to_string(),
            tokyo(21, 10),
        );
        assert!(combatant.combatant_kind().is_test());
        assert_eq!(combatant.participant_display_name(), "dummy1");
    }

    // A Discord user ID is always numeric, so a stand-in can never take a real participant's place
    #[test]
    fn test_participant_id_should_never_collide_with_a_real_participant() {
        assert_eq!(Combatant::test_participant_id("user1").0, "test-user1");
    }

    fn battle_royale_champion() -> BattleRoyaleChampion {
        BattleRoyaleChampion::new(
            "guild1".to_string(),
            "participant".to_string(),
            "a hero".to_string(),
            "a swordsman".to_string(),
            tokyo(22, 0),
        )
    }

    #[test]
    fn new_as_champion_should_carry_over_the_winning_character() {
        let combatant = Combatant::new_as_champion(&battle_royale_champion(), tokyo(21, 0));

        assert_eq!(combatant.participant_display_name(), "participant");
        assert_eq!(combatant.character_name(), "a hero");
        assert_eq!(combatant.character_profile(), "a swordsman");
    }

    #[test]
    fn new_as_champion_should_produce_a_combatant_of_the_champion_kind() {
        let combatant = Combatant::new_as_champion(&battle_royale_champion(), tokyo(21, 0));

        assert!(combatant.combatant_kind().is_champion());
        assert!(!combatant.combatant_kind().is_test());
    }

    // The former owner has to stay free to enter a character of their own alongside the champion
    #[test]
    fn champion_participant_id_should_never_collide_with_a_real_participant() {
        let combatant = Combatant::new_as_champion(&battle_royale_champion(), tokyo(21, 0));

        assert_eq!(combatant.participant_id().0, "champion");
        assert!(combatant.participant_id().0.parse::<u64>().is_err());
    }
}
