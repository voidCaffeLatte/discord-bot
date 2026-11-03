use crate::value_object::user_id::UserId;

/// Who a combatant is entered under: the member who owns it, the seat of the guild's champion, or
/// the name of a stand-in. A combatant entered under the same ID replaces the one before it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParticipantId {
    Member(UserId),
    Champion,
    Test(String),
}

impl ParticipantId {
    pub fn is_champion(&self) -> bool {
        matches!(self, Self::Champion)
    }

    pub fn is_test(&self) -> bool {
        matches!(self, Self::Test(_))
    }
}
