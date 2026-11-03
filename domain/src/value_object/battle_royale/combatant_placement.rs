use crate::value_object::battle_royale::combatant::Combatant;
use crate::value_object::battle_royale::participant_id::ParticipantId;

#[derive(Clone, Debug)]
pub struct CombatantPlacement {
    participant_id: ParticipantId,
    participant_display_name: String,
    character_name: String,
    character_profile: String,
    scars: Vec<String>,
    rank: u32,
    epilogue: String,
}

impl CombatantPlacement {
    pub fn new(
        participant_id: ParticipantId,
        participant_display_name: String,
        character_name: String,
        character_profile: String,
        rank: u32,
        epilogue: String,
    ) -> Self {
        Self {
            participant_id,
            participant_display_name,
            character_name,
            character_profile,
            scars: Vec::new(),
            rank,
            epilogue,
        }
    }

    pub fn participant_id(&self) -> &ParticipantId {
        &self.participant_id
    }

    /// Preserve the character as it entered this battle, before the winner receives a new scar.
    pub fn from_combatant(combatant: &Combatant, rank: u32, epilogue: String) -> Self {
        let mut placement = Self::new(
            combatant.participant_id().clone(),
            combatant.participant_display_name().to_string(),
            combatant.character_name().to_string(),
            combatant.character_profile().to_string(),
            rank,
            epilogue,
        );
        placement.scars = combatant.scars().to_vec();
        placement
    }

    pub fn scars(&self) -> &[String] {
        &self.scars
    }

    pub fn participant_display_name(&self) -> &str {
        self.participant_display_name.as_str()
    }

    pub fn character_name(&self) -> &str {
        self.character_name.as_str()
    }

    /// The character its owner fought with, so that the roster can be shown alongside the battle.
    pub fn character_profile(&self) -> &str {
        self.character_profile.as_str()
    }

    pub fn rank(&self) -> u32 {
        self.rank
    }

    pub fn epilogue(&self) -> &str {
        self.epilogue.as_str()
    }
}
