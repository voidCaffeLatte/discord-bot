use domain::model::ai_chat_character;
use domain::model::ai_chat_history::AIChatHistory;
use domain::value_object::user_id::UserId;

pub trait AIChatHistoryRepository {
    fn get(
        &self,
        user_id: &UserId,
        ai_chat_character_id: &ai_chat_character::Id,
    ) -> Result<AIChatHistory, Error>;
    fn set(&self, ai_chat_history: AIChatHistory);
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("entry not found")]
    EntryNotFound(UserId),
}
