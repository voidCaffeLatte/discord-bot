use crate::presentation::common::tokyo_datetime_formatter::format_datetime_in_tokyo;
use crate::presentation::webhook_logger::WebhookLogger;
use application::use_case::finish_battle_royale_use_case::{
    FinishBattleRoyaleUseCase, FinishOutcome, FinishedBattleRoyale,
};
use common::fluent_proxy::FluentProxy;
use domain::model::battle_royale::BattleRoyale;
use domain::value_object::battle_royale::battle_result::BattleResult;
use fluent::fluent_args;
use serenity::all::{ChannelId, CreateMessage, Http};
use std::sync::Arc;
use std::time::Duration;
use tracing::error;

/// Both the scheduler and the commands announce to the same channel, so the message building and
/// the Discord I/O live here instead of being copied into each of them.
pub struct BattleRoyaleAnnouncer {
    fluent_proxy: Arc<FluentProxy>,
    webhook_logger: Option<Arc<WebhookLogger>>,
}

impl BattleRoyaleAnnouncer {
    /// Result messages are posted one by one, so this keeps them readable instead of arriving
    /// at once.
    const RESULT_POSTING_INTERVAL: Duration = Duration::from_secs(5);

    const MAX_MESSAGE_LENGTH: usize = 1950;

    pub fn new(fluent_proxy: Arc<FluentProxy>, webhook_logger: Option<Arc<WebhookLogger>>) -> Self {
        Self {
            fluent_proxy,
            webhook_logger,
        }
    }

    /// A round opens with nobody but the champion of the last one, so this invites the members in
    /// rather than listing anybody, and names the title they have to take.
    pub async fn announce_opening(&self, http: &Arc<Http>, battle_royale: &BattleRoyale) {
        let champion = battle_royale
            .combatants()
            .iter()
            .find(|combatant| combatant.combatant_kind().is_champion());

        let starts_at = format_datetime_in_tokyo(battle_royale.starts_at());
        let message = match champion {
            Some(champion) => {
                let fluent_args = fluent_args![
                    "starts-at" => starts_at,
                    "champion-scars" => champion.scars().iter().map(|scar| format!("・{}", scar)).collect::<Vec<_>>().join("\n"),
                    "scar-count" => champion.scars().len(),
                    "champion-name" => self.combatant_label(
                        champion.character_name(),
                        champion.participant_display_name(),
                    ),
                ];
                self.fluent_proxy.get_message(
                    "battle-royale--announcement--opening-with-champion",
                    Some(&fluent_args),
                )
            }
            // A guild that has never held a round has no champion to be challenged yet
            None => {
                let fluent_args = fluent_args![
                    "starts-at" => starts_at,
                ];
                self.fluent_proxy
                    .get_message("battle-royale--announcement--opening", Some(&fluent_args))
            }
        };

        self.send_message(http, battle_royale.announcement_channel_id(), &message)
            .await;
    }

    pub async fn announce_finish(
        &self,
        http: &Arc<Http>,
        finished_battle_royale: &FinishedBattleRoyale,
    ) {
        let announcement_channel_id = finished_battle_royale
            .battle_royale
            .announcement_channel_id();

        match &finished_battle_royale.outcome {
            FinishOutcome::Fought(battle_result) => {
                self.announce_battle_result(http, announcement_channel_id, battle_result)
                    .await;
            }
            FinishOutcome::NotEnoughCombatants { combatant_count } => {
                let fluent_args = fluent_args![
                    "combatant-count" => *combatant_count,
                    "minimum-combatant-count" => FinishBattleRoyaleUseCase::MINIMUM_COMBATANT_COUNT,
                ];
                let message = self.fluent_proxy.get_message(
                    "battle-royale--result--not-enough-combatants",
                    Some(&fluent_args),
                );
                self.send_message(http, announcement_channel_id, &message)
                    .await;
            }
        }
    }

    /// Tells the channel it has just become the venue, so that the members learn about the
    /// battle royale without having to be told by the administrator who set it up.
    pub async fn announce_venue_registered(
        &self,
        http: &Arc<Http>,
        announcement_channel_id: &str,
        battle_time: &str,
        is_moved: bool,
    ) {
        let fluent_args = fluent_args![
            "battle-time" => battle_time,
        ];
        let message_key = if is_moved {
            "battle-royale--announcement--venue-moved"
        } else {
            "battle-royale--announcement--venue-registered"
        };
        let message = self
            .fluent_proxy
            .get_message(message_key, Some(&fluent_args));

        self.send_message(http, announcement_channel_id, &message)
            .await;
    }

    pub async fn announce_venue_unregistered(
        &self,
        http: &Arc<Http>,
        announcement_channel_id: &str,
    ) {
        let message = self
            .fluent_proxy
            .get_message("battle-royale--announcement--venue-unregistered", None);

        self.send_message(http, announcement_channel_id, &message)
            .await;
    }

    pub async fn announce_generation_failure(
        &self,
        http: &Arc<Http>,
        announcement_channel_id: &str,
    ) {
        let message = self
            .fluent_proxy
            .get_message("battle-royale--result--generation-failed", None);
        self.send_message(http, announcement_channel_id, &message)
            .await;
    }

    pub async fn announce_participation(
        &self,
        http: &Arc<Http>,
        announcement_channel_id: &str,
        participation_notice: ParticipationNotice<'_>,
    ) {
        let (message_key, participant_display_name, combatant_count) = match participation_notice {
            ParticipationNotice::Joined {
                participant_display_name,
                combatant_count,
            } => (
                "battle-royale--announcement--participation-joined",
                participant_display_name,
                combatant_count,
            ),
            ParticipationNotice::Rewrote {
                participant_display_name,
                combatant_count,
            } => (
                "battle-royale--announcement--participation-rewrote",
                participant_display_name,
                combatant_count,
            ),
            ParticipationNotice::Left {
                participant_display_name,
                combatant_count,
            } => (
                "battle-royale--announcement--participation-left",
                participant_display_name,
                combatant_count,
            ),
        };

        let fluent_args = fluent_args![
            "participant-name" => participant_display_name,
            "combatant-count" => combatant_count,
        ];
        let message = self
            .fluent_proxy
            .get_message(message_key, Some(&fluent_args));

        self.send_message(http, announcement_channel_id, &message)
            .await;
    }

    pub async fn report_error(&self, error: &anyhow::Error) {
        error!("Battle royale error occurred!: {:?}", error);

        if let Some(webhook_logger) = &self.webhook_logger {
            webhook_logger.report_error(error).await;
        }
    }

    async fn announce_battle_result(
        &self,
        http: &Arc<Http>,
        announcement_channel_id: &str,
        battle_result: &BattleResult,
    ) {
        for (index, message) in self
            .build_battle_result_messages(battle_result)
            .iter()
            .enumerate()
        {
            // The opening message starts the result, so only the ones following it need spacing
            if index > 0 {
                tokio::time::sleep(Self::RESULT_POSTING_INTERVAL).await;
            }

            self.send_message(http, announcement_channel_id, message)
                .await;
        }
    }

    /// The whole result is built before any of it is posted, so that the pacing between the
    /// messages lives in one loop instead of being sprinkled over the building.
    fn build_battle_result_messages(&self, battle_result: &BattleResult) -> Vec<String> {
        let fluent_args = fluent_args![
            "stage-title" => battle_result.battle_stage().title(),
            "stage-description" => battle_result.battle_stage().description(),
        ];
        let mut messages = vec![
            self.fluent_proxy
                .get_message("battle-royale--result--stage", Some(&fluent_args))
                .to_string(),
        ];

        messages.extend(self.combatant_messages(battle_result));

        for battle_round in battle_result.battle_rounds() {
            let fluent_args = fluent_args![
                "round-title" => battle_round.title(),
                "round-narrative" => battle_round.narrative(),
            ];
            messages.push(
                self.fluent_proxy
                    .get_message("battle-royale--result--round", Some(&fluent_args))
                    .to_string(),
            );
        }

        messages.push(
            self.fluent_proxy
                .get_message("battle-royale--result--ranking-header", None)
                .to_string(),
        );

        // The ranking is counted down from the last place, so that the crown is the message the
        // channel is left on rather than the one it opens with
        for (index, combatant_placement) in battle_result
            .combatant_placements_in_rank_order()
            .iter()
            .enumerate()
            .rev()
        {
            let fluent_args = fluent_args![
                "rank" => combatant_placement.rank(),
                "combatant-name" => self.combatant_label(
                    combatant_placement.character_name(),
                    combatant_placement.participant_display_name(),
                ),
                "epilogue" => combatant_placement.epilogue(),
            ];
            // Only the combatant left standing wears the crown, whatever ranks the generator gave
            let message_key = if index == 0 {
                "battle-royale--result--ranking-winner"
            } else {
                "battle-royale--result--ranking-entry"
            };
            messages.push(
                self.fluent_proxy
                    .get_message(message_key, Some(&fluent_args))
                    .to_string(),
            );
        }

        messages
    }

    fn combatant_messages(&self, battle_result: &BattleResult) -> Vec<String> {
        let fluent_args = fluent_args![
            "combatant-count" => battle_result.combatant_placements().len(),
        ];
        let header = self
            .fluent_proxy
            .get_message(
                "battle-royale--result--combatants-header",
                Some(&fluent_args),
            )
            .to_string();

        let entries = battle_result
            .combatant_placements()
            .iter()
            .map(|combatant_placement| {
                let fluent_args = fluent_args![
                    "combatant-name" => self.combatant_label(
                        combatant_placement.character_name(),
                        combatant_placement.participant_display_name(),
                    ),
                    "character-profile" => combatant_placement.character_profile(),
                ];
                let mut entry = self.fluent_proxy
                    .get_message("battle-royale--result--combatant", Some(&fluent_args))
                    .to_string();
                if !combatant_placement.scars().is_empty() {
                    let fluent_args = fluent_args![
                        "scars" => combatant_placement.scars().iter().map(|scar| format!("・{}", scar)).collect::<Vec<_>>().join("\n"),
                    ];
                    entry.push('\n');
                    entry.push_str(&self.fluent_proxy.get_message(
                        "battle-royale--result--combatant-scars", Some(&fluent_args),
                    ));
                }
                entry
            })
            .collect::<Vec<_>>();

        Self::chunk_entries(header, entries)
    }

    /// How a combatant is named once the battle is public: the character is shown together with
    /// its owner, so that the ranking still says who won.
    ///
    /// The two parts are taken apart rather than as a whole combatant, so that the roster being
    /// entered and the roster being ranked are named the very same way.
    fn combatant_label(&self, character_name: &str, participant_display_name: &str) -> String {
        // A stand-in is its own owner, and a member may well name a character after themselves —
        // either way the same name twice reads as a mistake rather than as a label
        if character_name == participant_display_name {
            return character_name.to_string();
        }

        let fluent_args = fluent_args![
            "character-name" => character_name,
            "participant-name" => participant_display_name,
        ];
        self.fluent_proxy
            .get_message("battle-royale--result--combatant-label", Some(&fluent_args))
            .to_string()
    }

    /// Spreads the entries over as few messages as fit within the length limit, so that a full
    /// roster is split up rather than silently cut off by [`Self::truncate`].
    fn chunk_entries(header: String, entries: Vec<String>) -> Vec<String> {
        let mut messages = Vec::new();
        let mut current_message = header;

        for entry in entries {
            if current_message.chars().count() + 1 + entry.chars().count()
                > Self::MAX_MESSAGE_LENGTH
            {
                messages.push(current_message);
                current_message = entry;
            } else {
                current_message.push('\n');
                current_message.push_str(&entry);
            }
        }
        messages.push(current_message);

        messages
    }

    async fn send_message(&self, http: &Arc<Http>, channel_id: &str, content: &str) {
        let channel_id = match channel_id.parse::<u64>() {
            Ok(channel_id) => ChannelId::new(channel_id),
            Err(error) => {
                self.report_error(
                    &anyhow::Error::new(error)
                        .context(format!("Invalid announcement channel ID: {}", channel_id)),
                )
                .await;
                return;
            }
        };

        let content = Self::truncate(content);
        if let Err(error) = channel_id
            .send_message(http, CreateMessage::new().content(content))
            .await
        {
            self.report_error(&anyhow::Error::new(error).context(format!(
                "Failed to post a battle royale message to channel {}",
                channel_id
            )))
            .await;
        }
    }

    fn truncate(content: &str) -> String {
        content.chars().take(Self::MAX_MESSAGE_LENGTH).collect()
    }
}

pub enum ParticipationNotice<'a> {
    Joined {
        participant_display_name: &'a str,
        combatant_count: usize,
    },
    Rewrote {
        participant_display_name: &'a str,
        combatant_count: usize,
    },
    Left {
        participant_display_name: &'a str,
        combatant_count: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::value_object::battle_royale::battle_round::BattleRound;
    use domain::value_object::battle_royale::battle_stage::BattleStage;
    use domain::value_object::battle_royale::combatant_placement::CombatantPlacement;
    use domain::value_object::battle_royale::participant_id::ParticipantId;
    use fluent::FluentResource;
    use fluent::concurrent::FluentBundle;
    use unic_langid::LanguageIdentifier;

    /// Names every message after the key it was built from, so that a test can assert on the order
    /// the result is told in without depending on the wording of the real locale.
    fn announcer() -> BattleRoyaleAnnouncer {
        let source = [
            "battle-royale--result--stage = stage { $stage-title }",
            "battle-royale--result--combatants-header = combatants-header",
            "battle-royale--result--combatant = combatant { $combatant-name }",
            "battle-royale--result--round = round { $round-title }",
            "battle-royale--result--ranking-header = ranking-header",
            "battle-royale--result--ranking-winner = ranking-winner { $combatant-name }",
            "battle-royale--result--ranking-entry = ranking-entry { $combatant-name }",
            "battle-royale--result--combatant-label = { $character-name }（{ $participant-name }）",
        ]
        .join("\n");

        let language_identifier: LanguageIdentifier = "ja-JP".parse().unwrap();
        let mut fluent_bundle = FluentBundle::new_concurrent(vec![language_identifier]);
        fluent_bundle.set_use_isolating(false);
        fluent_bundle
            .add_resource(FluentResource::try_new(source).unwrap())
            .unwrap();

        BattleRoyaleAnnouncer::new(Arc::new(FluentProxy::new(fluent_bundle)), None)
    }

    fn battle_result(ranks: &[(&str, u32)], round_count: usize) -> BattleResult {
        let combatant_placements = ranks
            .iter()
            .map(|(character_name, rank)| {
                CombatantPlacement::new(
                    ParticipantId::Test(character_name.to_string()),
                    format!("owner-{}", character_name),
                    character_name.to_string(),
                    "a character".to_string(),
                    *rank,
                    "epilogue".to_string(),
                )
            })
            .collect();
        let battle_rounds = (1..=round_count)
            .map(|round_number| {
                BattleRound::new(format!("round{}", round_number), "narrative".to_string())
            })
            .collect();

        BattleResult::new(
            BattleStage::new("a stage".to_string(), "description".to_string()),
            battle_rounds,
            combatant_placements,
        )
    }

    #[test]
    fn introductions_show_only_scars_carried_into_the_battle() {
        use domain::model::battle_royale_champion::BattleRoyaleChampion;
        use domain::value_object::battle_royale::combatant::Combatant;

        let now = chrono::Utc::now();
        let mut champion = BattleRoyaleChampion::new(
            "guild".into(),
            "owner".into(),
            "騎士".into(),
            "鎧の騎士".into(),
            now,
        );
        champion.add_scar("左膝の損傷");
        champion.add_scar("炎に弱い");
        let placement = CombatantPlacement::from_combatant(
            &Combatant::new_as_champion(&champion, now),
            1,
            "勝利".into(),
        );
        champion.add_scar("今回の新しい傷");
        let result = BattleResult::new(
            BattleStage::new("舞台".into(), "説明".into()),
            vec![],
            vec![placement],
        );
        let mut bundle = FluentBundle::new_concurrent(vec!["ja-JP".parse().unwrap()]);
        bundle.set_use_isolating(false);
        bundle
            .add_resource(
                FluentResource::try_new(include_str!("../../resource/locale/ja-JP.ftl").into())
                    .unwrap(),
            )
            .unwrap();
        let announcer = BattleRoyaleAnnouncer::new(Arc::new(FluentProxy::new(bundle)), None);
        let introduction = announcer.combatant_messages(&result).join("\n");
        assert!(introduction.contains("鎧の騎士"));
        assert!(introduction.contains("🩹 持ち越した傷・弱点\n・左膝の損傷\n・炎に弱い"));
        assert!(!introduction.contains("今回の新しい傷"));
        let unscarred = announcer
            .combatant_messages(&battle_result(&[("新人", 1)], 0))
            .join("\n");
        assert!(!unscarred.contains("🩹"));
    }

    // The result is told as one sequence, so the order it is built in is the order it is posted in
    #[test]
    fn build_battle_result_messages_should_tell_the_result_from_the_stage_to_the_ranking() {
        let messages = announcer().build_battle_result_messages(&battle_result(&[("first", 1)], 2));

        assert_eq!(
            messages,
            vec![
                "stage a stage".to_string(),
                "combatants-header\ncombatant first（owner-first）".to_string(),
                "round round1".to_string(),
                "round round2".to_string(),
                "ranking-header".to_string(),
                "ranking-winner first（owner-first）".to_string(),
            ]
        );
    }

    // Only the combatant left standing wears the crown, however many combatants fought, and the
    // ranking is counted down so that the crown comes last
    #[test]
    fn build_battle_result_messages_should_crown_the_best_ranked_combatant_last() {
        let messages = announcer().build_battle_result_messages(&battle_result(
            &[("second", 2), ("first", 1), ("third", 3)],
            1,
        ));
        let ranking_messages = &messages[messages.len() - 3..];

        assert_eq!(
            ranking_messages,
            [
                "ranking-entry third（owner-third）".to_string(),
                "ranking-entry second（owner-second）".to_string(),
                "ranking-winner first（owner-first）".to_string(),
            ]
        );
    }

    // A stand-in is its own owner, so labelling it would otherwise read "dummy1（dummy1）"
    #[test]
    fn combatant_label_should_name_a_combatant_owning_itself_only_once() {
        assert_eq!(announcer().combatant_label("dummy1", "dummy1"), "dummy1");
    }

    #[test]
    fn combatant_label_should_name_a_character_together_with_its_owner() {
        assert_eq!(
            announcer().combatant_label("a hero", "participant"),
            "a hero（participant）"
        );
    }

    // A roster too long for one message is spread over several, and every one of them is paced
    #[test]
    fn build_battle_result_messages_should_keep_every_chunk_of_a_long_roster() {
        // Long enough that three of them outgrow one message once each is labelled with its owner
        let long_name = "あ".repeat(BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH / 5);
        let ranks = [
            (long_name.as_str(), 1),
            (long_name.as_str(), 2),
            (long_name.as_str(), 3),
        ];
        let messages = announcer().build_battle_result_messages(&battle_result(&ranks, 1));

        // The stage, the one round, the ranking header and one entry per combatant surround the
        // roster, so whatever is left over is the roster spread over more than one chunk
        let roster_chunk_count = messages.len() - (3 + ranks.len());
        assert!(roster_chunk_count > 1);
        for message in &messages {
            assert!(message.chars().count() <= BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH);
        }
    }

    #[test]
    fn chunk_entries_should_keep_short_entries_in_a_single_message() {
        let messages = BattleRoyaleAnnouncer::chunk_entries(
            "header".to_string(),
            vec!["first".to_string(), "second".to_string()],
        );
        assert_eq!(messages, vec!["header\nfirst\nsecond".to_string()]);
    }

    // A full roster easily outgrows one message, and truncating it would drop combatants
    #[test]
    fn chunk_entries_should_split_entries_that_do_not_fit_into_one_message() {
        let entry = "あ".repeat(BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH / 2);
        let messages = BattleRoyaleAnnouncer::chunk_entries(
            "header".to_string(),
            vec![entry.clone(), entry.clone(), entry.clone()],
        );

        assert_eq!(messages.len(), 3);
        for message in &messages {
            assert!(message.chars().count() <= BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH);
        }
        assert_eq!(
            messages
                .iter()
                .filter(|message| message.contains(&entry))
                .count(),
            3
        );
    }

    #[test]
    fn chunk_entries_should_keep_the_header_without_any_entry() {
        let messages = BattleRoyaleAnnouncer::chunk_entries("header".to_string(), Vec::new());
        assert_eq!(messages, vec!["header".to_string()]);
    }

    #[test]
    fn truncate_should_keep_content_within_the_message_length_limit() {
        let content = "あ".repeat(BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH + 100);
        let truncated = BattleRoyaleAnnouncer::truncate(&content);
        assert_eq!(
            truncated.chars().count(),
            BattleRoyaleAnnouncer::MAX_MESSAGE_LENGTH
        );
    }
}
