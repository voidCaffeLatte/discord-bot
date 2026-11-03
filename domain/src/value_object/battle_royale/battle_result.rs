use crate::value_object::battle_royale::battle_round::BattleRound;
use crate::value_object::battle_royale::battle_stage::BattleStage;
use crate::value_object::battle_royale::combatant_placement::CombatantPlacement;

#[derive(Clone, Debug)]
pub struct BattleResult {
    battle_stage: BattleStage,
    battle_rounds: Vec<BattleRound>,
    combatant_placements: Vec<CombatantPlacement>,
}

impl BattleResult {
    /// The placements are kept in roster order, so that a rank the generator got wrong never loses
    /// the order the combatants were announced in.
    pub fn new(
        battle_stage: BattleStage,
        battle_rounds: Vec<BattleRound>,
        combatant_placements: Vec<CombatantPlacement>,
    ) -> Self {
        Self {
            battle_stage,
            battle_rounds,
            combatant_placements,
        }
    }

    pub fn combatant_placements_in_rank_order(&self) -> Vec<&CombatantPlacement> {
        let mut combatant_placements = self.combatant_placements.iter().collect::<Vec<_>>();
        combatant_placements.sort_by_key(|combatant_placement| combatant_placement.rank());

        combatant_placements
    }

    pub fn winner(&self) -> Option<&CombatantPlacement> {
        self.combatant_placements_in_rank_order().first().copied()
    }

    pub fn battle_stage(&self) -> &BattleStage {
        &self.battle_stage
    }

    pub fn battle_rounds(&self) -> &[BattleRound] {
        &self.battle_rounds
    }

    pub fn combatant_placements(&self) -> &[CombatantPlacement] {
        &self.combatant_placements
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_object::battle_royale::participant_id::ParticipantId;

    fn battle_result(ranks: &[(&str, u32)]) -> BattleResult {
        let combatant_placements = ranks
            .iter()
            .map(|(participant_display_name, rank)| {
                CombatantPlacement::new(
                    ParticipantId::Test(participant_display_name.to_string()),
                    participant_display_name.to_string(),
                    format!("character of {}", participant_display_name),
                    "a character".to_string(),
                    *rank,
                    "epilogue".to_string(),
                )
            })
            .collect();

        BattleResult::new(
            BattleStage::new("stage".to_string(), "description".to_string()),
            vec![BattleRound::new(
                "round".to_string(),
                "narrative".to_string(),
            )],
            combatant_placements,
        )
    }

    fn display_names_in_rank_order(battle_result: &BattleResult) -> Vec<&str> {
        battle_result
            .combatant_placements_in_rank_order()
            .iter()
            .map(|combatant_placement| combatant_placement.participant_display_name())
            .collect()
    }

    #[test]
    fn combatant_placements_in_rank_order_should_order_by_rank() {
        let battle_result = battle_result(&[("second", 2), ("third", 3), ("first", 1)]);
        assert_eq!(
            display_names_in_rank_order(&battle_result),
            vec!["first", "second", "third"]
        );
    }

    // A generator that repeats a rank must not shuffle the combatants sharing it
    #[test]
    fn combatant_placements_in_rank_order_should_keep_roster_order_within_the_same_rank() {
        let battle_result = battle_result(&[("earlier", 1), ("later", 1), ("last", 2)]);
        assert_eq!(
            display_names_in_rank_order(&battle_result),
            vec!["earlier", "later", "last"]
        );
    }

    #[test]
    fn winner_should_be_the_combatant_of_the_best_rank() {
        let battle_result = battle_result(&[("second", 2), ("first", 1)]);
        assert_eq!(
            battle_result.winner().unwrap().participant_display_name(),
            "first"
        );
    }

    #[test]
    fn winner_should_be_absent_without_any_combatant() {
        assert!(battle_result(&[]).winner().is_none());
    }
}
