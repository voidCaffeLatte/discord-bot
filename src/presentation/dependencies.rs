use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use application::repository::ai_chat_character_repository::AIChatCharacterRepository;
use application::use_case::chat_ai_characters_use_case::ChatAICharactersUseCase;
use application::use_case::chat_ai_use_case::ChatAIUseCase;
#[cfg(debug_assertions)]
use application::use_case::clear_battle_royale_test_combatants_use_case::ClearBattleRoyaleTestCombatantsUseCase;
#[cfg(debug_assertions)]
use application::use_case::finish_battle_royales_use_case::FinishBattleRoyalesUseCase;
use application::use_case::generate_ai_image_use_case::GenerateAIImageUseCase;
use application::use_case::get_random_twitch_clip_use_case::GetRandomTwitchClipUseCase;
use application::use_case::get_random_you_tube_video_use_case::GetRandomYouTubeVideoUseCase;
#[cfg(debug_assertions)]
use application::use_case::join_battle_royale_for_test_use_case::JoinBattleRoyaleForTestUseCase;
use application::use_case::join_battle_royale_use_case::JoinBattleRoyaleUseCase;
use application::use_case::leave_battle_royale_use_case::LeaveBattleRoyaleUseCase;
use application::use_case::register_battle_royale_venue_use_case::RegisterBattleRoyaleVenueUseCase;
use application::use_case::unregister_battle_royale_venue_use_case::UnregisterBattleRoyaleVenueUseCase;
use common::fluent_proxy::FluentProxy;
use std::sync::Arc;

/// Dependencies wired once at startup and shared by every command.
pub struct Dependencies {
    pub fluent_proxy: Arc<FluentProxy>,
    pub ai_chat_character_repository: Arc<dyn AIChatCharacterRepository + Send + Sync>,
    pub chat_ai_use_case: Arc<ChatAIUseCase>,
    pub chat_ai_characters_use_case: Arc<ChatAICharactersUseCase>,
    pub generate_ai_image_use_case: Arc<GenerateAIImageUseCase>,
    pub get_random_twitch_clip_use_case: Arc<GetRandomTwitchClipUseCase>,
    pub get_random_you_tube_video_use_case: Arc<GetRandomYouTubeVideoUseCase>,
    pub battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    pub register_battle_royale_venue_use_case: Arc<RegisterBattleRoyaleVenueUseCase>,
    pub unregister_battle_royale_venue_use_case: Arc<UnregisterBattleRoyaleVenueUseCase>,
    pub join_battle_royale_use_case: Arc<JoinBattleRoyaleUseCase>,
    pub leave_battle_royale_use_case: Arc<LeaveBattleRoyaleUseCase>,
    #[cfg(debug_assertions)]
    pub join_battle_royale_for_test_use_case: Arc<JoinBattleRoyaleForTestUseCase>,
    #[cfg(debug_assertions)]
    pub clear_battle_royale_test_combatants_use_case: Arc<ClearBattleRoyaleTestCombatantsUseCase>,
    #[cfg(debug_assertions)]
    pub finish_battle_royales_use_case: Arc<FinishBattleRoyalesUseCase>,
}
