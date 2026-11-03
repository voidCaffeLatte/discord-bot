use crate::value_object::battle_royale::combatant_placement::CombatantPlacement;
use chrono::{DateTime, Utc};

/// The character that won the guild's last battle royale, kept so that the next round can field it
/// as a combatant nobody owns.
///
/// Only the character is remembered, never the participant who entered it: the champion fights on
/// under [`ParticipantId::Champion`] so that its former owner is free to enter a new character of
/// their own.
///
/// [`ParticipantId::Champion`]: crate::value_object::battle_royale::participant_id::ParticipantId::Champion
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
    pub const MAXIMUM_SCAR_COUNT: usize = 3;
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

    /// The winner keeps the scars it entered the battle with, which only a reigning champion ever
    /// has, so that a successful defence carries them on while a new winner starts fresh.
    pub fn crown(
        guild_id: String,
        combatant_placement: &CombatantPlacement,
        crowned_at: DateTime<Utc>,
    ) -> Self {
        Self {
            scars: combatant_placement.scars().to_vec(),
            ..Self::new(
                guild_id,
                combatant_placement.participant_display_name().to_string(),
                combatant_placement.character_name().to_string(),
                combatant_placement.character_profile().to_string(),
                crowned_at,
            )
        }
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

    /// The moment the character last won the throne, which a successful defence moves forward.
    pub fn crowned_at(&self) -> &DateTime<Utc> {
        &self.crowned_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_object::battle_royale::combatant::Combatant;
    use crate::value_object::battle_royale::participant_id::ParticipantId;
    use crate::value_object::user_id::UserId;
    use chrono::TimeZone;

    fn tokyo(hour: u32, minute: u32) -> DateTime<Utc> {
        chrono_tz::Asia::Tokyo
            .with_ymd_and_hms(2026, 8, 26, hour, minute, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn combatant_placement(participant_id: &str) -> CombatantPlacement {
        CombatantPlacement::new(
            ParticipantId::Member(UserId(participant_id.to_string())),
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
        );

        assert_eq!(battle_royale_champion.guild_id(), "guild1");
        assert_eq!(
            battle_royale_champion.participant_display_name(),
            "participant"
        );
        assert_eq!(battle_royale_champion.character_name(), "a hero");
        assert_eq!(battle_royale_champion.character_profile(), "a swordsman");
        assert!(battle_royale_champion.scars().is_empty());
        assert_eq!(*battle_royale_champion.crowned_at(), tokyo(22, 0));
    }

    #[test]
    fn crown_should_carry_the_scars_on_and_move_the_crowning_forward_when_the_champion_defended_its_title()
     {
        let mut reigning_battle_royale_champion = BattleRoyaleChampion::new(
            "guild1".to_string(),
            "participant".to_string(),
            "a hero".to_string(),
            "a swordsman".to_string(),
            tokyo(21, 0),
        );
        reigning_battle_royale_champion.add_scar("a scarred knee");
        let combatant_placement = CombatantPlacement::from_combatant(
            &Combatant::new_as_champion(&reigning_battle_royale_champion, tokyo(21, 30)),
            1,
            "epilogue".to_string(),
        );

        let battle_royale_champion =
            BattleRoyaleChampion::crown("guild1".to_string(), &combatant_placement, tokyo(22, 0));

        assert_eq!(battle_royale_champion.character_name(), "a hero");
        assert_eq!(battle_royale_champion.scars(), &["a scarred knee"]);
        assert_eq!(*battle_royale_champion.crowned_at(), tokyo(22, 0));
    }
}
