use domain::model::ai_chat_activity::AIChatActivity;
use domain::value_object::user_id::UserId;

pub trait AIChatActivityRepository {
    fn get(&self, user_id: &UserId) -> Result<AIChatActivity, Error>;
    fn set(&self, ai_chat_activity: AIChatActivity);
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("entry not found")]
    EntryNotFound(UserId),
}
