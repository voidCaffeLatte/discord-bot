use application::use_case::generate_ai_image_use_case::GenerateAIImageUseCase;
use application::use_case::get_random_twitch_clip_use_case::GetRandomTwitchClipUseCase;
use application::use_case::get_random_you_tube_video_use_case::GetRandomYouTubeVideoUseCase;
use common::fluent_proxy::FluentProxy;
use std::sync::Arc;

/// Dependencies wired once at startup and shared by every command.
pub struct Dependencies {
    pub fluent_proxy: Arc<FluentProxy>,
    pub generate_ai_image_use_case: Arc<GenerateAIImageUseCase>,
    pub get_random_twitch_clip_use_case: Arc<GetRandomTwitchClipUseCase>,
    pub get_random_you_tube_video_use_case: Arc<GetRandomYouTubeVideoUseCase>,
}
