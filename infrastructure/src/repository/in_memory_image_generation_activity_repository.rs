use application::repository::image_generation_activity_repository::{
    Error, ImageGenerationActivityRepository,
};
use dashmap::DashMap;
use domain::model::image_generation_activity::ImageGenerationActivity;
use domain::value_object::user_id::UserId;

pub struct InMemoryImageGenerationActivityRepository {
    image_generation_activities: DashMap<UserId, ImageGenerationActivity>,
}

impl Default for InMemoryImageGenerationActivityRepository {
    fn default() -> Self {
        Self {
            image_generation_activities: DashMap::new(),
        }
    }
}

impl InMemoryImageGenerationActivityRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ImageGenerationActivityRepository for InMemoryImageGenerationActivityRepository {
    fn get(&self, user_id: &UserId) -> Result<ImageGenerationActivity, Error> {
        self.image_generation_activities
            .get(user_id)
            .map(|entry| entry.clone())
            .ok_or_else(|| Error::EntryNotFound(user_id.clone()))
    }

    fn set(&self, ai_chat_activity: ImageGenerationActivity) {
        self.image_generation_activities
            .insert(ai_chat_activity.user_id().clone(), ai_chat_activity);
    }
}
