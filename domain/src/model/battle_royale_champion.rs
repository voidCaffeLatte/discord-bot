use crate::value_object::battle_royale::combatant::Combatant;
use crate::value_object::battle_royale::combatant_placement::CombatantPlacement;
use chrono::{DateTime, Utc};

/// The character that won the guild's last battle royale, kept so that the next round can field it
/// as a combatant nobody owns.
///
/// Only the character is remembered, never the participant who entered it: the champion fights on
/// under [`Combatant::CHAMPION_PARTICIPANT_ID`] so that its former owner is free to enter a new
/// character of their own.
#[derive(Clone, Debug)]
pub struct BattleRoyaleChampion {
    guild_id: String,
    participant_display_name: String,
    character_name: String,
    character_profile: String,
    scars: Vec<String>,
    crowned_at: DateTime<Utc>,
}

impl BattleRoyaleChampion {
    pub const MAXIMUM_SCAR_COUNT: usize = 5;
    pub const MAXIMUM_SCAR_LENGTH: usize = 120;

    /// Scars are permanent while this character holds the throne.
    pub fn add_scar(&mut self, scar: &str) {
        let scar = scar.trim();
        if self.scars.len() < Self::MAXIMUM_SCAR_COUNT && !scar.is_empty() {
            self.scars
                .push(scar.chars().take(Self::MAXIMUM_SCAR_LENGTH).collect());
        }
    }

    pub fn scars(&self) -> &[String] {
        &self.scars
    }

    pub fn new(
        guild_id: String,
        participant_display_name: String,
        character_name: String,
        character_profile: String,
        crowned_at: DateTime<Utc>,
    ) -> Self {
        Self {
            guild_id,
            participant_display_name,
            character_name,
            character_profile,
            scars: Vec::new(),
            crowned_at,
        }
    }

    /// Returns [`None`] when the reigning champion won its own defence, which leaves the guild with
    /// the record it already has rather than crowning the very same character again.
    pub fn crown(
        guild_id: String,
        combatant_placement: &CombatantPlacement,
        crowned_at: DateTime<Utc>,
    ) -> Option<Self> {
        if combatant_placement.participant_id() == Combatant::CHAMPION_PARTICIPANT_ID {
            return None;
        }

        Some(Self::new(
            guild_id,
            combatant_placement.participant_display_name().to_string(),
            combatant_placement.character_name().to_string(),
            combatant_placement.character_profile().to_string(),
            crowned_at,
        ))
    }

    pub fn guild_id(&self) -> &str {
        self.guild_id.as_str()
    }

    /// The display name of the participant who entered the character, kept so that the guild still
    /// learns whose character is holding the throne.
    pub fn participant_display_name(&self) -> &str {
        self.participant_display_name.as_str()
    }

    /// The name its owner gave the character, kept so that the next round fields it under the
    /// very name it won with.
    pub fn character_name(&self) -> &str {
        self.character_name.as_str()
    }

    pub fn character_profile(&self) -> &str {
        self.character_profile.as_str()
    }

    pub fn crowned_at(&self) -> &DateTime<Utc> {
        &self.crowned_at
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

    fn combatant_placement(participant_id: &str) -> CombatantPlacement {
        CombatantPlacement::new(
            participant_id.to_string(),
            "participant".to_string(),
            "a hero".to_string(),
            "a swordsman".to_string(),
            1,
            "epilogue".to_string(),
        )
    }

    #[test]
    fn crown_should_record_the_winning_character() {
        let battle_royale_champion = BattleRoyaleChampion::crown(
            "guild1".to_string(),
            &combatant_placement("user1"),
            tokyo(22, 0),
        )
        .unwrap();

        assert_eq!(battle_royale_champion.guild_id(), "guild1");
        assert_eq!(
            battle_royale_champion.participant_display_name(),
            "participant"
        );
        assert_eq!(battle_royale_champion.character_name(), "a hero");
        assert_eq!(battle_royale_champion.character_profile(), "a swordsman");
        assert_eq!(*battle_royale_champion.crowned_at(), tokyo(22, 0));
    }

    // The champion holds the throne until a member takes it, so defending it changes nothing
    #[test]
    fn crown_should_leave_the_record_untouched_when_the_champion_defended_its_title() {
        assert!(
            BattleRoyaleChampion::crown(
                "guild1".to_string(),
                &combatant_placement(Combatant::CHAMPION_PARTICIPANT_ID),
                tokyo(22, 0),
            )
            .is_none()
        );
    }
}
