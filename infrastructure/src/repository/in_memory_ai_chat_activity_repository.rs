use application::repository::ai_chat_activity_repository::{AIChatActivityRepository, Error};
use dashmap::DashMap;
use domain::model::ai_chat_activity::AIChatActivity;
use domain::value_object::user_id::UserId;

pub struct InMemoryAIChatActivityRepository {
    ai_chat_activities: DashMap<UserId, AIChatActivity>,
}

impl Default for InMemoryAIChatActivityRepository {
    fn default() -> Self {
        Self {
            ai_chat_activities: DashMap::new(),
        }
    }
}

impl InMemoryAIChatActivityRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl AIChatActivityRepository for InMemoryAIChatActivityRepository {
    fn get(&self, user_id: &UserId) -> Result<AIChatActivity, Error> {
        self.ai_chat_activities
            .get(user_id)
            .map(|entry| entry.clone())
            .ok_or_else(|| Error::EntryNotFound(user_id.clone()))
    }

    fn set(&self, ai_chat_activity: AIChatActivity) {
        self.ai_chat_activities
            .insert(ai_chat_activity.user_id().clone(), ai_chat_activity);
    }
}
