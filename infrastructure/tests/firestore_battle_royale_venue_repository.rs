//! Runs against the Firestore emulator at `FIRESTORE_EMULATOR_HOST`.
//! `task test` starts one for the run.

mod common;

use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetError, RemoveError,
};
use chrono::{DateTime, Duration, TimeZone, Utc};
use common::guild_id;
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use infrastructure::repository::firestore_battle_royale_venue_repository::FirestoreBattleRoyaleVenueRepository;

async fn repository() -> FirestoreBattleRoyaleVenueRepository {
    FirestoreBattleRoyaleVenueRepository::new(common::emulator_firestore_db().await)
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

    let battle_royale_venues = repository.get_all(&Utc::now()).await.unwrap();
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

fn listed_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 10, 29, 12, 0, 0).unwrap()
}

fn is_listed(battle_royale_venues: &[BattleRoyaleVenue], guild_id: &str) -> bool {
    battle_royale_venues
        .iter()
        .any(|battle_royale_venue| battle_royale_venue.guild_id() == guild_id)
}

// The venues are written through a repository of their own, whose writes the cache of the one
// listing them never hears of, so that whether a listing is cached shows in whether they are listed
#[tokio::test]
async fn venues_listed_again_within_30_minutes_are_the_cached_ones() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("cached");

    repository.get_all(&listed_at()).await.unwrap();
    writing_repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venues = repository
        .get_all(&(listed_at() + Duration::minutes(30)))
        .await
        .unwrap();
    assert!(!is_listed(&battle_royale_venues, &guild_id));
}

#[tokio::test]
async fn venues_listed_again_after_30_minutes_are_queried_afresh() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("expired");

    repository.get_all(&listed_at()).await.unwrap();
    writing_repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venues = repository
        .get_all(&(listed_at() + Duration::minutes(30) + Duration::seconds(1)))
        .await
        .unwrap();
    assert!(is_listed(&battle_royale_venues, &guild_id));
}

#[tokio::test]
async fn a_venue_set_is_listed_right_after() {
    let repository = repository().await;
    let guild_id = guild_id("set-listed");

    repository.get_all(&listed_at()).await.unwrap();
    repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venues = repository.get_all(&listed_at()).await.unwrap();
    assert!(is_listed(&battle_royale_venues, &guild_id));
}

#[tokio::test]
async fn a_venue_removed_is_not_listed_right_after() {
    let repository = repository().await;
    let guild_id = guild_id("remove-listed");
    repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    repository.get_all(&listed_at()).await.unwrap();
    repository.remove(&guild_id).await.unwrap();

    let battle_royale_venues = repository.get_all(&listed_at()).await.unwrap();
    assert!(!is_listed(&battle_royale_venues, &guild_id));
}
