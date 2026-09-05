use crate::presentation::battle_royale_announcer::{BattleRoyaleAnnouncer, ParticipationNotice};
use crate::presentation::command::{CommandFactory, CommandResult, CommandRunner};
use application::use_case::leave_battle_royale_use_case;
use application::use_case::leave_battle_royale_use_case::LeaveBattleRoyaleUseCase;
use async_trait::async_trait;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup,
};
use std::sync::Arc;

pub struct BattleRoyaleLeave {
    leave_battle_royale_use_case: Arc<LeaveBattleRoyaleUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl BattleRoyaleLeave {
    pub fn new(
        leave_battle_royale_use_case: Arc<LeaveBattleRoyaleUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            leave_battle_royale_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

#[async_trait]
impl CommandRunner for BattleRoyaleLeave {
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

        let participant_id = interaction.user.id.to_string();
        let participant_display_name = interaction
            .member
            .as_ref()
            .and_then(|member| member.nick.clone())
            .or_else(|| interaction.user.global_name.clone())
            .unwrap_or_else(|| interaction.user.name.clone());

        let use_case_result = self.leave_battle_royale_use_case.run(
            &guild_id.to_string(),
            &participant_id,
            &Utc::now(),
        );
        let use_case_result = match use_case_result {
            Ok(use_case_result) => use_case_result,
            Err(error) => {
                let message_key = match error {
                    leave_battle_royale_use_case::Error::NotRecruiting => {
                        "battle-royale--error--not-recruiting"
                    }
                    leave_battle_royale_use_case::Error::AlreadyClosed => {
                        "battle-royale--error--already-closed"
                    }
                    leave_battle_royale_use_case::Error::CombatantNotFound => {
                        "battle-royale--error--character-not-registered"
                    }
                };
                let error_message = self.fluent_proxy.get_message(message_key, None);
                interaction
                    .create_followup(
                        &context.http,
                        CreateInteractionResponseFollowup::new().content(error_message),
                    )
                    .await?;
                return Ok(());
            }
        };

        let response_message = self
            .fluent_proxy
            .get_message("battle-royale--response--character-removed", None);
        interaction
            .create_followup(
                &context.http,
                CreateInteractionResponseFollowup::new().content(response_message),
            )
            .await?;

        self.battle_royale_announcer
            .announce_participation(
                &context.http,
                &use_case_result.announcement_channel_id,
                ParticipationNotice::Left {
                    participant_display_name: &participant_display_name,
                    combatant_count: use_case_result.combatant_count,
                },
            )
            .await;

        Ok(())
    }
}

pub struct Factory {
    leave_battle_royale_use_case: Arc<LeaveBattleRoyaleUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl Factory {
    pub fn new(
        leave_battle_royale_use_case: Arc<LeaveBattleRoyaleUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            leave_battle_royale_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

impl CommandFactory for Factory {
    fn command_name(&self) -> String {
        "battle-royale-leave".to_string()
    }

    fn command_specification(&self) -> CreateCommand {
        CreateCommand::new(self.command_name())
            .description(
                self.fluent_proxy
                    .get_message("battle-royale--command--leave--description", None),
            )
            .dm_permission(false)
    }

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync> {
        Box::new(BattleRoyaleLeave::new(
            self.leave_battle_royale_use_case.clone(),
            self.battle_royale_announcer.clone(),
            self.fluent_proxy.clone(),
        ))
    }
}
