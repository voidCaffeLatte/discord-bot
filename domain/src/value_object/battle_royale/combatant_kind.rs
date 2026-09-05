/// Whether a combatant is a member of the guild, the champion of the last round, or a stand-in
/// registered to try a round out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CombatantKind {
    Member,
    Champion,
    Test,
}

impl CombatantKind {
    pub fn is_champion(&self) -> bool {
        *self == Self::Champion
    }

    pub fn is_test(&self) -> bool {
        *self == Self::Test
    }
}
