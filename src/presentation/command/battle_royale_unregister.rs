use crate::presentation::battle_royale_announcer::BattleRoyaleAnnouncer;
use crate::presentation::command::{CommandFactory, CommandResult, CommandRunner};
use application::use_case::unregister_battle_royale_venue_use_case;
use application::use_case::unregister_battle_royale_venue_use_case::UnregisterBattleRoyaleVenueUseCase;
use async_trait::async_trait;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup, Permissions,
};
use std::sync::Arc;
use tracing::info;

pub struct BattleRoyaleUnregister {
    unregister_battle_royale_venue_use_case: Arc<UnregisterBattleRoyaleVenueUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl BattleRoyaleUnregister {
    pub fn new(
        unregister_battle_royale_venue_use_case: Arc<UnregisterBattleRoyaleVenueUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            unregister_battle_royale_venue_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

#[async_trait]
impl CommandRunner for BattleRoyaleUnregister {
    async fn run(&self, context: &Context, interaction: &CommandInteraction) -> CommandResult {
        interaction.defer_ephemeral(&context.http).await?;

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

        let use_case_result = self
            .unregister_battle_royale_venue_use_case
            .run(&guild_id.to_string());
        let use_case_result = match use_case_result {
            Ok(use_case_result) => use_case_result,
            Err(unregister_battle_royale_venue_use_case::Error::VenueNotFound) => {
                let error_message = self
                    .fluent_proxy
                    .get_message("battle-royale--error--venue-not-registered", None);
                interaction
                    .create_followup(
                        &context.http,
                        CreateInteractionResponseFollowup::new().content(error_message),
                    )
                    .await?;
                return Ok(());
            }
        };

        info!("Unregistered guild {} as a battle royale venue", guild_id);

        let response_message = self
            .fluent_proxy
            .get_message("battle-royale--response--venue-unregistered", None);
        interaction
            .create_followup(
                &context.http,
                CreateInteractionResponseFollowup::new().content(response_message),
            )
            .await?;

        // The channel it used to announce to is told last, so that the members watching it learn
        // the battle royale has ended there
        self.battle_royale_announcer
            .announce_venue_unregistered(&context.http, &use_case_result.announcement_channel_id)
            .await;

        Ok(())
    }
}

pub struct Factory {
    unregister_battle_royale_venue_use_case: Arc<UnregisterBattleRoyaleVenueUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl Factory {
    pub fn new(
        unregister_battle_royale_venue_use_case: Arc<UnregisterBattleRoyaleVenueUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            unregister_battle_royale_venue_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

impl CommandFactory for Factory {
    fn command_name(&self) -> String {
        "battle-royale-unregister".to_string()
    }

    fn command_specification(&self) -> CreateCommand {
        CreateCommand::new(self.command_name())
            .description(
                self.fluent_proxy
                    .get_message("battle-royale--command--unregister--description", None),
            )
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .dm_permission(false)
    }

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync> {
        Box::new(BattleRoyaleUnregister::new(
            self.unregister_battle_royale_venue_use_case.clone(),
            self.battle_royale_announcer.clone(),
            self.fluent_proxy.clone(),
        ))
    }
}
