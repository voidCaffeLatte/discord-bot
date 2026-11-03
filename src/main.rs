use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command;
use crate::presentation::command::ParseError;
use crate::presentation::dependencies::Dependencies;
use crate::presentation::followupable::Followupable;
use crate::presentation::modal_interaction::ModalInteractionFactory;
use crate::presentation::webhook_logger::WebhookLogger;
use crate::scheduler::battle_royale_scheduler::BattleRoyaleScheduler;
use application::service::battle_royale_guild_lock::BattleRoyaleGuildLock;
use application::use_case::chat_ai_characters_use_case::ChatAICharactersUseCase;
use application::use_case::chat_ai_use_case::ChatAIUseCase;
#[cfg(debug_assertions)]
use application::use_case::clear_battle_royale_test_combatants_use_case::ClearBattleRoyaleTestCombatantsUseCase;
#[cfg(debug_assertions)]
use application::use_case::close_battle_royale_use_case::CloseBattleRoyaleUseCase;
use application::use_case::finish_battle_royale_use_case::FinishBattleRoyaleUseCase;
use application::use_case::generate_ai_image_use_case::GenerateAIImageUseCase;
use application::use_case::get_random_twitch_clip_use_case::GetRandomTwitchClipUseCase;
use application::use_case::get_random_you_tube_video_use_case::GetRandomYouTubeVideoUseCase;
#[cfg(debug_assertions)]
use application::use_case::join_battle_royale_for_test_use_case::JoinBattleRoyaleForTestUseCase;
use application::use_case::join_battle_royale_use_case::JoinBattleRoyaleUseCase;
use application::use_case::leave_battle_royale_use_case::LeaveBattleRoyaleUseCase;
use application::use_case::list_battle_royale_venues_use_case::ListBattleRoyaleVenuesUseCase;
use application::use_case::open_battle_royale_use_case::OpenBattleRoyaleUseCase;
use application::use_case::register_battle_royale_venue_use_case::RegisterBattleRoyaleVenueUseCase;
use application::use_case::unregister_battle_royale_venue_use_case::UnregisterBattleRoyaleVenueUseCase;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use common::fluent_proxy::FluentProxy;
use dashmap::DashSet;
use domain::value_object::user_id::UserId;
use fluent::FluentResource;
use fluent::concurrent::FluentBundle;
use gemini::GeminiClient;
use infrastructure::firestore_connection;
use infrastructure::gateway::gemini_image_generation_gateway::GeminiImageGenerationGateway;
use infrastructure::gateway::gemini_text_generation_gateway::GeminiTextGenerationGateway;
use infrastructure::gateway::twitch::access_token_gateway::AccessTokenGateway;
use infrastructure::gateway::you_tube;
use infrastructure::repository::firestore_battle_royale_champion_repository::FirestoreBattleRoyaleChampionRepository;
use infrastructure::repository::firestore_battle_royale_venue_repository::FirestoreBattleRoyaleVenueRepository;
use infrastructure::repository::in_memory_ai_chat_activity_repository::InMemoryAIChatActivityRepository;
use infrastructure::repository::in_memory_ai_chat_character_repository::InMemoryAIChatCharacterRepository;
use infrastructure::repository::in_memory_ai_chat_history_repository::InMemoryAIChatHistoryRepository;
use infrastructure::repository::in_memory_battle_royale_repository::InMemoryBattleRoyaleRepository;
use infrastructure::repository::in_memory_image_generation_activity_repository::InMemoryImageGenerationActivityRepository;
use serenity::all::{
    Command, CommandInteraction, Context, CreateInteractionResponse,
    CreateInteractionResponseFollowup, CreateInteractionResponseMessage, EventHandler,
    GatewayIntents, Interaction, Ready,
};
use serenity::{Client, async_trait};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::util::SubscriberInitExt;
use unic_langid::LanguageIdentifier;

mod presentation;
mod scheduler;

#[tokio::main]
async fn main() {
    // Serenity's HTTP client compiles in ring and the Google clients aws-lc-rs, which leaves rustls
    // unable to pick a provider for the clients relying on the process-wide one, such as the
    // gRPC channel to Firestore. aws-lc-rs is the one the service account key is signed with.
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("No rustls crypto provider is installed before this point");

    let lang: LanguageIdentifier = "ja-JP".parse().unwrap();
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    bundle.set_use_isolating(false); // Japanese-only, no bidirectional text needed
    let source = std::fs::read_to_string("./resource/locale/ja-JP.ftl")
        .expect("File \"./resource/locale/ja-JP.ftl\" exists and can be read");
    let resource = FluentResource::try_new(source)
        .expect("Can create Fluent resource from File \"./resource/locale/ja-JP.ftl\"");
    bundle.add_resource(resource).unwrap();
    let source = std::fs::read_to_string("./resource/locale/ja-JP.override.ftl");
    if let Ok(source) = source {
        let resource = FluentResource::try_new(source).expect(
            "Can create Fluent resource from File \"./resource/locale/ja-JP.override.ftl\"",
        );
        bundle.add_resource_overriding(resource);
    }
    let fluent_proxy = Arc::new(FluentProxy::new(bundle));

    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_env_filter(EnvFilter::from_default_env().add_directive(LevelFilter::INFO.into()))
        .finish();
    subscriber.init();

    let http_client = reqwest::Client::new();

    let webhook_logger = match std::env::var("LOGGING_WEB_HOOK_URL") {
        Ok(url) => Some(Arc::new(WebhookLogger::new(http_client.clone(), url))),
        Err(_) => {
            warn!("No logging webhook URL provided.");
            None
        }
    };

    let gemini_api_key = std::env::var("GEMINI_API_KEY")
        .expect("Environment variable \"GEMINI_API_KEY\" is specified");
    let gemini_text_client = GeminiClient::new(
        gemini_api_key.clone(),
        reqwest::Client::new(),
        "gemini-3.8-flash".to_string(),
    );
    let ai_text_generation_gateway = Arc::new(GeminiTextGenerationGateway::new(gemini_text_client));

    let twitch_app_client_id = std::env::var("TWITCH_APP_CLIENT_ID")
        .expect("Environment variable \"TWITCH_APP_CLIENT_ID\" is specified");
    let twitch_app_client_secret = std::env::var("TWITCH_APP_CLIENT_SECRET")
        .expect("Environment variable \"TWITCH_APP_CLIENT_SECRET\" is specified");
    let twitch_access_token_gateway = Arc::new(AccessTokenGateway::new(
        http_client.clone(),
        twitch_app_client_id.clone(),
        twitch_app_client_secret.clone(),
    ));
    let twitch_user_gateway = Arc::new(
        infrastructure::gateway::twitch::user_gateway::UserGateway::new(
            http_client.clone(),
            twitch_app_client_id.clone(),
            twitch_access_token_gateway.clone(),
        ),
    );
    let twitch_clip_gateway = Arc::new(
        infrastructure::gateway::twitch::clip_gateway::ClipGateway::new(
            http_client.clone(),
            twitch_app_client_id.clone(),
            twitch_access_token_gateway.clone(),
        ),
    );
    let get_random_twitch_clip_use_case = Arc::new(GetRandomTwitchClipUseCase::new(
        twitch_clip_gateway.clone(),
        twitch_user_gateway.clone(),
    ));

    let ai_chat_character_repository = Arc::new(
        InMemoryAIChatCharacterRepository::try_new(Path::new("./resource/character.toml"))
            .expect("Valid file \"resource/character.toml\" is required"),
    );
    let ai_chat_history_repository = Arc::new(InMemoryAIChatHistoryRepository::new());
    let ai_chat_activity_repository = Arc::new(InMemoryAIChatActivityRepository::new());
    let chat_ai_use_case = Arc::new(ChatAIUseCase::new(
        ai_text_generation_gateway.clone(),
        ai_chat_character_repository.clone(),
        ai_chat_history_repository.clone(),
        ai_chat_activity_repository.clone(),
        fluent_proxy.clone(),
    ));
    let chat_ai_characters_use_case = Arc::new(ChatAICharactersUseCase::new(
        ai_text_generation_gateway.clone(),
        ai_chat_character_repository.clone(),
        ai_chat_activity_repository.clone(),
        fluent_proxy.clone(),
    ));

    let google_cloud_project_id = std::env::var("GOOGLE_CLOUD_PROJECT")
        .expect("Environment variable \"GOOGLE_CLOUD_PROJECT\" is specified");
    let firestore_database_id = std::env::var("FIRESTORE_DATABASE_ID")
        .expect("Environment variable \"FIRESTORE_DATABASE_ID\" is specified");
    // The key is passed in Base64, so that the JSON reads the same to direnv, `docker --env-file`
    // and any host alike, none of which agree on how to quote it
    let google_service_account_key_base64 = std::env::var("GOOGLE_SERVICE_ACCOUNT_KEY_BASE64")
        .expect("Environment variable \"GOOGLE_SERVICE_ACCOUNT_KEY_BASE64\" is specified");
    let google_service_account_key = BASE64_STANDARD
        .decode(google_service_account_key_base64.trim())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .expect("Environment variable \"GOOGLE_SERVICE_ACCOUNT_KEY_BASE64\" is valid Base64 of UTF-8 text");
    let firestore_db = firestore_connection::connect(
        &google_cloud_project_id,
        &firestore_database_id,
        &google_service_account_key,
    )
    .await
    .expect("Firestore is reachable with the service account key");

    let battle_royale_venue_repository = Arc::new(FirestoreBattleRoyaleVenueRepository::new(
        firestore_db.clone(),
    ));
    let battle_royale_repository = Arc::new(InMemoryBattleRoyaleRepository::new());
    let battle_royale_champion_repository =
        Arc::new(FirestoreBattleRoyaleChampionRepository::new(firestore_db));

    // Every use case that takes part in a round shares this lock, which is what keeps a guild's
    // round, its combatants and its champion consistent however many of them run at once
    let battle_royale_guild_lock = Arc::new(BattleRoyaleGuildLock::new());

    let register_battle_royale_venue_use_case = Arc::new(RegisterBattleRoyaleVenueUseCase::new(
        battle_royale_venue_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    let unregister_battle_royale_venue_use_case =
        Arc::new(UnregisterBattleRoyaleVenueUseCase::new(
            battle_royale_venue_repository.clone(),
            battle_royale_repository.clone(),
            battle_royale_champion_repository.clone(),
            battle_royale_guild_lock.clone(),
        ));
    let join_battle_royale_use_case = Arc::new(JoinBattleRoyaleUseCase::new(
        battle_royale_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    let leave_battle_royale_use_case = Arc::new(LeaveBattleRoyaleUseCase::new(
        battle_royale_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    #[cfg(debug_assertions)]
    let join_battle_royale_for_test_use_case = Arc::new(JoinBattleRoyaleForTestUseCase::new(
        battle_royale_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    #[cfg(debug_assertions)]
    let clear_battle_royale_test_combatants_use_case =
        Arc::new(ClearBattleRoyaleTestCombatantsUseCase::new(
            battle_royale_repository.clone(),
            battle_royale_guild_lock.clone(),
        ));
    #[cfg(debug_assertions)]
    let close_battle_royale_use_case = Arc::new(CloseBattleRoyaleUseCase::new(
        battle_royale_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    let list_battle_royale_venues_use_case = Arc::new(ListBattleRoyaleVenuesUseCase::new(
        battle_royale_venue_repository.clone(),
    ));
    let open_battle_royale_use_case = Arc::new(OpenBattleRoyaleUseCase::new(
        battle_royale_venue_repository.clone(),
        battle_royale_repository.clone(),
        battle_royale_champion_repository.clone(),
        battle_royale_guild_lock.clone(),
    ));
    let finish_battle_royale_use_case = Arc::new(FinishBattleRoyaleUseCase::new(
        ai_text_generation_gateway.clone(),
        battle_royale_repository.clone(),
        battle_royale_champion_repository.clone(),
        battle_royale_guild_lock.clone(),
        fluent_proxy.clone(),
    ));
    let battle_royale_announcer = Arc::new(BattleRoyaleAnnouncer::new(
        fluent_proxy.clone(),
        webhook_logger.clone(),
    ));
    let battle_royale_scheduler = Arc::new(BattleRoyaleScheduler::new(
        list_battle_royale_venues_use_case.clone(),
        open_battle_royale_use_case.clone(),
        finish_battle_royale_use_case.clone(),
        battle_royale_announcer.clone(),
    ));

    let gemini_image_client = GeminiClient::new(
        gemini_api_key,
        reqwest::Client::new(),
        "gemini-3.1-flash-image-preview".to_string(),
    );
    let gemini_image_generation_gateway =
        Arc::new(GeminiImageGenerationGateway::new(gemini_image_client));
    let image_generation_activity_repository =
        Arc::new(InMemoryImageGenerationActivityRepository::new());
    let generate_ai_image_use_case = Arc::new(GenerateAIImageUseCase::new(
        gemini_image_generation_gateway.clone(),
        image_generation_activity_repository.clone(),
    ));

    let you_tube_data_api_key = std::env::var("YOU_TUBE_DATA_API_KEY")
        .expect("Environemnt variable \"YOU_TUBE_DATA_API_KEY\" is specified");
    let you_tube_channel_gateway = Arc::new(you_tube::channel_gateway::ChannelGateway::new(
        you_tube_data_api_key.clone(),
        http_client.clone(),
    ));
    let you_tube_playlist_item_gateway =
        Arc::new(you_tube::playlist_item_gateway::PlaylistItemGateway::new(
            you_tube_data_api_key.clone(),
            http_client.clone(),
        ));
    let you_tube_video_gateway = Arc::new(you_tube::video_gateway::VideoGateway::new(
        you_tube_data_api_key.clone(),
        http_client.clone(),
    ));
    let get_random_you_tube_video_use_case = Arc::new(GetRandomYouTubeVideoUseCase::new(
        you_tube_channel_gateway.clone(),
        you_tube_playlist_item_gateway.clone(),
        you_tube_video_gateway.clone(),
    ));

    let token = std::env::var("DISCORD_TOKEN").unwrap();
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES;

    let dependencies = Arc::new(Dependencies {
        fluent_proxy: fluent_proxy.clone(),
        ai_chat_character_repository: ai_chat_character_repository.clone(),
        chat_ai_use_case,
        chat_ai_characters_use_case,
        generate_ai_image_use_case,
        get_random_twitch_clip_use_case,
        get_random_you_tube_video_use_case,
        battle_royale_announcer: battle_royale_announcer.clone(),
        register_battle_royale_venue_use_case,
        unregister_battle_royale_venue_use_case,
        join_battle_royale_use_case,
        leave_battle_royale_use_case,
        #[cfg(debug_assertions)]
        join_battle_royale_for_test_use_case,
        #[cfg(debug_assertions)]
        clear_battle_royale_test_combatants_use_case,
        #[cfg(debug_assertions)]
        close_battle_royale_use_case,
    });

    let modal_interaction_factories: Vec<Box<dyn ModalInteractionFactory + Send + Sync>> = vec![];

    let modal_interaction_factories = modal_interaction_factories
        .into_iter()
        .map(|factory| (factory.modal_name(), factory))
        .collect::<HashMap<_, _>>();

    let handler = Handler::new(
        dependencies,
        modal_interaction_factories,
        battle_royale_scheduler,
        webhook_logger,
    );
    let mut client = Client::builder(&token, intents)
        .event_handler(handler)
        .await
        .expect("Failed to build Discord client.");

    if let Err(reason) = client.start().await {
        error!("Discord bot crashed: {}", reason);
    }
}

struct Handler {
    dependencies: Arc<Dependencies>,
    modal_interaction_factories: HashMap<String, Box<dyn ModalInteractionFactory + Send + Sync>>,
    running_users: DashSet<UserId>,
    battle_royale_scheduler: Arc<BattleRoyaleScheduler>,
    is_battle_royale_scheduler_started: AtomicBool,
    webhook_logger: Option<Arc<WebhookLogger>>,
}

impl Handler {
    fn new(
        dependencies: Arc<Dependencies>,
        modal_interaction_factories: HashMap<
            String,
            Box<dyn ModalInteractionFactory + Send + Sync>,
        >,
        battle_royale_scheduler: Arc<BattleRoyaleScheduler>,
        webhook_logger: Option<Arc<WebhookLogger>>,
    ) -> Self {
        Self {
            dependencies,
            modal_interaction_factories,
            running_users: DashSet::new(),
            battle_royale_scheduler,
            is_battle_royale_scheduler_started: AtomicBool::new(false),
            webhook_logger,
        }
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, context: Context, ready: Ready) {
        info!("Registering all commands...");
        let command_specifications = command::specifications(&self.dependencies);
        Command::set_global_commands(&context.http, command_specifications)
            .await
            .expect("Failed to update global commands.");
        info!("Finished!");

        info!("Discord bot is ready!: {}", ready.user.name);

        // "ready" fires again on every reconnection, so the scheduler must be started only once
        if !self
            .is_battle_royale_scheduler_started
            .swap(true, Ordering::SeqCst)
        {
            let battle_royale_scheduler = self.battle_royale_scheduler.clone();
            let http = context.http.clone();
            tokio::spawn(async move { battle_royale_scheduler.run(http).await });
            info!("Started the battle royale scheduler.");
        }
    }

    async fn interaction_create(&self, context: Context, interaction: Interaction) {
        match interaction {
            Interaction::Command(command_interaction) => {
                if command_interaction.user.bot {
                    return;
                };

                let command = match command::Command::parse(&command_interaction) {
                    Ok(command) => command,
                    Err(ParseError::UnknownCommand(path)) => {
                        error!("No command is registered for \"{}\".", path);
                        self.report_command_error(
                            &context,
                            &command_interaction,
                            "common--error--unexpected-error-occurred",
                        )
                        .await;
                        return;
                    }
                    Err(error) => {
                        warn!(
                            "Failed to parse the options of \"{}\": {:?}",
                            command_interaction.data.name, error
                        );
                        self.report_command_error(
                            &context,
                            &command_interaction,
                            "common--error--invalid-command-option",
                        )
                        .await;
                        return;
                    }
                };

                let user_id = UserId(command_interaction.user.id.to_string());
                if !self.running_users.insert(user_id.clone()) {
                    self.report_command_error(
                        &context,
                        &command_interaction,
                        "common--error--already-running-command",
                    )
                    .await;
                    return;
                }

                let command_result = command
                    .run(&self.dependencies, &context, &command_interaction)
                    .await;
                if let Err(error) = command_result {
                    self.report_interaction_error(&context, &command_interaction, error)
                        .await;
                }

                // Add 1-second cooldown for every command execution
                tokio::time::sleep(Duration::from_secs(1)).await;

                let _ = self.running_users.remove(&user_id);
            }
            Interaction::Modal(interaction) => {
                if interaction.user.bot {
                    return;
                };

                let modal_name = interaction.data.custom_id.clone();
                if let Some(modal_interaction_factory) =
                    self.modal_interaction_factories.get(modal_name.as_str())
                {
                    let modal_interaction = modal_interaction_factory.create();
                    if let Err(error) = modal_interaction.run(&context, &interaction).await {
                        self.report_interaction_error(&context, &interaction, error)
                            .await;
                    }
                }
            }
            _ => {}
        };
    }
}

impl Handler {
    async fn report_command_error(
        &self,
        context: &Context,
        interaction: &CommandInteraction,
        message_id: &str,
    ) {
        let error_message = CreateInteractionResponseMessage::new()
            .content(self.dependencies.fluent_proxy.get_message(message_id, None));
        if let Err(error) = interaction
            .create_response(
                &context.http,
                CreateInteractionResponse::Message(error_message),
            )
            .await
        {
            error!("Failed to send error response message: {:?}", error);
        }
    }

    async fn report_interaction_error<I: Followupable + Sync>(
        &self,
        context: &Context,
        interaction: &I,
        error: anyhow::Error,
    ) {
        error!("Unhandled Error Occurred!: {:?}", error);

        if let Some(webhook_logger) = &self.webhook_logger {
            webhook_logger.report_error(&error).await;
        }

        let followup = CreateInteractionResponseFollowup::new().content(
            self.dependencies
                .fluent_proxy
                .get_message("common--error--unexpected-error-occurred", None),
        );
        if let Err(followup_error) = interaction.send_followup(context, followup).await {
            error!(
                "Failed to send error followup message: {:?}",
                followup_error
            );
        }
    }
}
