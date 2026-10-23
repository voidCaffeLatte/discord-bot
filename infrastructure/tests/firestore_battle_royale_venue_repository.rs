//! Runs against the Firestore emulator at `FIRESTORE_EMULATOR_HOST`, else at `localhost:8080`.
//! `task test` starts one for the run.

use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetError, RemoveError,
};
use chrono::{DateTime, TimeZone, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use firestore::gcloud_sdk::google_cloud_auth::credentials::anonymous;
use firestore::{FirestoreDb, FirestoreDbOptions};
use infrastructure::repository::firestore_battle_royale_venue_repository::FirestoreBattleRoyaleVenueRepository;

/// The URL and the credentials are both given explicitly, so that the client can never fall back
/// to the production service or to the machine's own credentials, whatever the environment holds.
async fn repository() -> FirestoreBattleRoyaleVenueRepository {
    let emulator_host =
        std::env::var("FIRESTORE_EMULATOR_HOST").unwrap_or_else(|_| "localhost:8080".to_string());
    let firestore_db_options = FirestoreDbOptions {
        firebase_api_url: Some(format!("http://{}", emulator_host)),
        ..FirestoreDbOptions::new("discord-bot-test".to_string())
    };
    let firestore_db =
        FirestoreDb::with_options_auth(firestore_db_options, anonymous::Builder::new().build())
            .await
            .expect("the Firestore emulator has to be reachable");
    FirestoreBattleRoyaleVenueRepository::new(firestore_db)
}

/// Every test works on guilds of its own, so that the tests sharing the emulator never see each
/// other's venues.
fn guild_id(name: &str) -> String {
    format!("{}-{}", name, Utc::now().timestamp_nanos_opt().unwrap())
}

/// Firestore keeps timestamps to the microsecond, so the moments written are whole microseconds
/// for them to be read back unchanged.
fn registered_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 10, 23, 12, 34, 56).unwrap() + chrono::Duration::microseconds(789)
}

#[tokio::test]
async fn a_venue_set_is_got_back_as_it_was() {
    let repository = repository().await;
    let guild_id = guild_id("set");

    repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venue = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_venue.guild_id(), guild_id);
    assert_eq!(battle_royale_venue.announcement_channel_id(), "channel");
    assert_eq!(*battle_royale_venue.registered_at(), registered_at());
}

#[tokio::test]
async fn a_venue_set_again_replaces_the_one_before() {
    let repository = repository().await;
    let guild_id = guild_id("replace");

    for announcement_channel_id in ["old channel", "new channel"] {
        repository
            .set(BattleRoyaleVenue::new(
                guild_id.clone(),
                announcement_channel_id.to_string(),
                registered_at(),
            ))
            .await
            .unwrap();
    }

    let battle_royale_venues = repository.get_all().await.unwrap();
    let guild_venues: Vec<_> = battle_royale_venues
        .iter()
        .filter(|battle_royale_venue| battle_royale_venue.guild_id() == guild_id)
        .collect();
    assert_eq!(guild_venues.len(), 1);
    assert_eq!(guild_venues[0].announcement_channel_id(), "new channel");
}

#[tokio::test]
async fn a_venue_never_set_is_not_found() {
    let repository = repository().await;
    let guild_id = guild_id("missing");

    assert!(matches!(
        repository.get(&guild_id).await,
        Err(GetError::EntryNotFound(_))
    ));
    assert!(matches!(
        repository.remove(&guild_id).await,
        Err(RemoveError::EntryNotFound(_))
    ));
}

#[tokio::test]
async fn a_venue_removed_is_gone() {
    let repository = repository().await;
    let guild_id = guild_id("remove");
    repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    repository.remove(&guild_id).await.unwrap();

    assert!(matches!(
        repository.get(&guild_id).await,
        Err(GetError::EntryNotFound(_))
    ));
    assert!(matches!(
        repository.remove(&guild_id).await,
        Err(RemoveError::EntryNotFound(_))
    ));
}
