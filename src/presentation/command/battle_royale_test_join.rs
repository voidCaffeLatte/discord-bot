use crate::presentation::battle_royale_announcer::{BattleRoyaleAnnouncer, ParticipationNotice};
use crate::presentation::command::{CommandFactory, CommandResult, CommandRunner};
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use application::use_case::join_battle_royale_for_test_use_case;
use application::use_case::join_battle_royale_for_test_use_case::JoinBattleRoyaleForTestUseCase;
use async_trait::async_trait;
use chrono::Utc;
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::{BattleRoyale, CombatantRegistration};
use fluent::fluent_args;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponseFollowup, Permissions,
};
use std::sync::Arc;

/// Registers a combatant nobody owns, so that an administrator alone can fill a roster and try a
/// round out.
pub struct BattleRoyaleTestJoin {
    join_battle_royale_for_test_use_case: Arc<JoinBattleRoyaleForTestUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl BattleRoyaleTestJoin {
    const MAX_TEST_NAME_LENGTH: u16 = 32;
    const MAX_CHARACTER_PROFILE_LENGTH: u16 = 300;

    pub fn new(
        join_battle_royale_for_test_use_case: Arc<JoinBattleRoyaleForTestUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            join_battle_royale_for_test_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

#[async_trait]
impl CommandRunner for BattleRoyaleTestJoin {
    async fn run(&self, context: &Context, interaction: &CommandInteraction) -> CommandResult {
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
        let test_name = command_option_extractor.get_string("name")?;
        let character_profile = command_option_extractor.get_string("character")?;

        let use_case_result = self.join_battle_royale_for_test_use_case.run(
            &guild_id.to_string(),
            test_name,
            character_profile,
            &now,
        );
        let use_case_result = match use_case_result {
            Ok(use_case_result) => use_case_result,
            Err(error) => {
                let error_message = match error {
                    join_battle_royale_for_test_use_case::Error::NotRecruiting => self
                        .fluent_proxy
                        .get_message("battle-royale--error--not-recruiting", None),
                    join_battle_royale_for_test_use_case::Error::AlreadyClosed => self
                        .fluent_proxy
                        .get_message("battle-royale--error--already-closed", None),
                    join_battle_royale_for_test_use_case::Error::RosterFull => {
                        let fluent_args = fluent_args![
                            "maximum-combatant-count" => BattleRoyale::MAXIMUM_COMBATANT_COUNT,
                        ];
                        self.fluent_proxy
                            .get_message("battle-royale--error--roster-full", Some(&fluent_args))
                    }
                };
                interaction
                    .create_followup(
                        &context.http,
                        CreateInteractionResponseFollowup::new().content(error_message),
                    )
                    .await?;
                return Ok(());
            }
        };

        let fluent_args = fluent_args![
            "test-name" => use_case_result.test_name.as_str(),
            "character-profile" => use_case_result.character_profile.as_str(),
            "combatant-count" => use_case_result.combatant_count,
        ];
        let message_key = match use_case_result.combatant_registration {
            CombatantRegistration::Created => "battle-royale--response--test-character-registered",
            CombatantRegistration::Updated => "battle-royale--response--test-character-updated",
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

        // A stand-in is announced like anybody else, so that the notice itself gets tried out too
        let participation_notice = match use_case_result.combatant_registration {
            CombatantRegistration::Created => ParticipationNotice::Joined {
                participant_display_name: &use_case_result.test_name,
                combatant_count: use_case_result.combatant_count,
            },
            CombatantRegistration::Updated => ParticipationNotice::Rewrote {
                participant_display_name: &use_case_result.test_name,
                combatant_count: use_case_result.combatant_count,
            },
        };
        self.battle_royale_announcer
            .announce_participation(
                &context.http,
                &use_case_result.announcement_channel_id,
                participation_notice,
            )
            .await;

        Ok(())
    }
}

pub struct Factory {
    join_battle_royale_for_test_use_case: Arc<JoinBattleRoyaleForTestUseCase>,
    battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
    fluent_proxy: Arc<FluentProxy>,
}

impl Factory {
    pub fn new(
        join_battle_royale_for_test_use_case: Arc<JoinBattleRoyaleForTestUseCase>,
        battle_royale_announcer: Arc<BattleRoyaleAnnouncer>,
        fluent_proxy: Arc<FluentProxy>,
    ) -> Self {
        Self {
            join_battle_royale_for_test_use_case,
            battle_royale_announcer,
            fluent_proxy,
        }
    }
}

impl CommandFactory for Factory {
    fn command_name(&self) -> String {
        "battle-royale-test-join".to_string()
    }

    fn command_specification(&self) -> CreateCommand {
        let name_option = CreateCommandOption::new(
            CommandOptionType::String,
            "name",
            self.fluent_proxy.get_message(
                "battle-royale--command-option--test-name--description",
                None,
            ),
        )
        .required(true)
        .min_length(1)
        .max_length(BattleRoyaleTestJoin::MAX_TEST_NAME_LENGTH);

        let character_option = CreateCommandOption::new(
            CommandOptionType::String,
            "character",
            self.fluent_proxy.get_message(
                "battle-royale--command-option--test-character--description",
                None,
            ),
        )
        .required(true)
        .min_length(1)
        .max_length(BattleRoyaleTestJoin::MAX_CHARACTER_PROFILE_LENGTH);

        CreateCommand::new(self.command_name())
            .description(
                self.fluent_proxy
                    .get_message("battle-royale--command--test-join--description", None),
            )
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .dm_permission(false)
            .set_options(vec![name_option, character_option])
    }

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync> {
        Box::new(BattleRoyaleTestJoin::new(
            self.join_battle_royale_for_test_use_case.clone(),
            self.battle_royale_announcer.clone(),
            self.fluent_proxy.clone(),
        ))
    }
}
