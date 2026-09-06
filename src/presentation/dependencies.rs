use application::use_case::generate_ai_image_use_case::GenerateAIImageUseCase;
use common::fluent_proxy::FluentProxy;
use std::sync::Arc;

/// Dependencies wired once at startup and shared by every command.
pub struct Dependencies {
    pub fluent_proxy: Arc<FluentProxy>,
    pub generate_ai_image_use_case: Arc<GenerateAIImageUseCase>,
}
