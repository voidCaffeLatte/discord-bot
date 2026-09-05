use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command::{CommandFactory, CommandResult, CommandRunner};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::use_case::register_battle_royale_venue_use_case::RegisterBattleRoyaleVenueUseCase;
use async_trait::async_trait;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::value_object::battle_royale::battle_schedule::BattleSchedule;
use fluent::fluent_args;
use serenity::all::{
    ChannelType, CommandInteraction, CommandOptionType, Context, CreateCommand,
    CreateCommandOption, CreateInteractionResponseFollowup, Mentionable, Permissions,
};
use std::sync::Arc;
use tracing::info;

pub struct BattleRoyaleRegister {
    register_battle_royale_venue_use_case: Arc<RegisterBattleRoyaleVenueUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl BattleRoyaleRegister {
    pub fn new(
        register_battle_royale_venue_use_case: Arc<RegisterBattleRoyaleVenueUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            register_battle_royale_venue_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

#[async_trait]
impl CommandRunner for BattleRoyaleRegister {
    async fn run(&self, context: &Context, interaction: &CommandInteraction) -> CommandResult {
        // The registration concerns the guild as a whole, so it is never shown to the members
        interaction.defer_ephemeral(&context.http).await?;

        let now = Utc::now();

        let Some(guild_id) = interaction.guild_id else {
            let error_message = self
                .fluent_proxy
                .get_message("battle-royale--error--guild-only", None);
            interaction
                .create_followup(
                    &context.http,
                    CreateInteractionResponseFollowup::new().content(error_message),
                )
                .await?;
            return Ok(());
        };

        let options = interaction.data.options();
        let command_option_extractor = CommandOptionExtractor::new(&options);
        let announcement_channel_id = command_option_extractor.get_channel_id("channel")?;

        let use_case_result = self.register_battle_royale_venue_use_case.run(
            &guild_id.to_string(),
            &announcement_channel_id.to_string(),
            &now,
        );

        if use_case_result.is_updated {
            info!(
                "Moved the battle royale venue of guild {} to channel {}",
                guild_id, announcement_channel_id
            );
        } else {
            info!(
                "Registered guild {} as a battle royale venue announcing to channel {}",
                guild_id, announcement_channel_id
            );
        }

        // The hour is the domain's rule; how it reads on screen belongs to this layer
        let battle_time = format!("{:02}:00", BattleSchedule::BATTLE_HOUR_IN_TOKYO);
        let fluent_args = fluent_args![
            "channel" => announcement_channel_id.mention().to_string(),
            "battle-time" => battle_time.as_str(),
        ];
        let message_key = if use_case_result.is_updated {
            "battle-royale--response--venue-updated"
        } else {
            "battle-royale--response--venue-registered"
        };
        let response_message = self
            .fluent_proxy
            .get_message(message_key, Some(&fluent_args));

        interaction
            .create_followup(
                &context.http,
                CreateInteractionResponseFollowup::new().content(response_message),
            )
            .await?;

        self.battle_royale_announcer
            .announce_venue_registered(
                &context.http,
                &announcement_channel_id.to_string(),
                &battle_time,
                use_case_result.is_updated,
            )
            .await;

        Ok(())
    }
}

pub struct Factory {
    register_battle_royale_venue_use_case: Arc<RegisterBattleRoyaleVenueUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl Factory {
    pub fn new(
        register_battle_royale_venue_use_case: Arc<RegisterBattleRoyaleVenueUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            register_battle_royale_venue_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

impl CommandFactory for Factory {
    fn command_name(&self) -> String {
        "battle-royale-register".to_string()
    }

    fn command_specification(&self) -> CreateCommand {
        let channel_option = CreateCommandOption::new(
            CommandOptionType::Channel,
            "channel",
            self.fluent_proxy
                .get_message("battle-royale--command-option--channel--description", None),
        )
        .required(true)
        .channel_types(vec![ChannelType::Text]);

        CreateCommand::new(self.command_name())
            .description(
                self.fluent_proxy
                    .get_message("battle-royale--command--register--description", None),
            )
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .dm_permission(false)
            .set_options(vec![channel_option])
    }

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync> {
        Box::new(BattleRoyaleRegister::new(
            self.register_battle_royale_venue_use_case.clone(),
            self.battle_royale_announcer.clone(),
            self.fluent_proxy.clone(),
        ))
    }
}
