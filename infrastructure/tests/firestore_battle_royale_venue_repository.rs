//! Runs against the Firestore emulator at `FIRESTORE_EMULATOR_HOST`.
//! `task test` starts one for the run.

mod common;

use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetError, RemoveError,
};
use chrono::{DateTime, TimeZone, Utc};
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

fn is_listed(battle_royale_venues: &[BattleRoyaleVenue], guild_id: &str) -> bool {
    battle_royale_venues
        .iter()
        .any(|battle_royale_venue| battle_royale_venue.guild_id() == guild_id)
}

// The venues are written through a repository of their own, whose writes the cache of the one
// listing them never hears of, so that whether a listing is cached shows in whether they are listed
#[tokio::test]
async fn venues_listed_again_are_the_cached_ones() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("cached");

    repository.get_all().await.unwrap();
    writing_repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venues = repository.get_all().await.unwrap();
    assert!(!is_listed(&battle_royale_venues, &guild_id));
}

#[tokio::test]
async fn a_venue_set_is_listed_right_after() {
    let repository = repository().await;
    let guild_id = guild_id("set-listed");

    repository.get_all().await.unwrap();
    repository
        .set(BattleRoyaleVenue::new(
            guild_id.clone(),
            "channel".to_string(),
            registered_at(),
        ))
        .await
        .unwrap();

    let battle_royale_venues = repository.get_all().await.unwrap();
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

    repository.get_all().await.unwrap();
    repository.remove(&guild_id).await.unwrap();

    let battle_royale_venues = repository.get_all().await.unwrap();
    assert!(!is_listed(&battle_royale_venues, &guild_id));
}

fn venue(guild_id: &str, announcement_channel_id: &str) -> BattleRoyaleVenue {
    BattleRoyaleVenue::new(
        guild_id.to_string(),
        announcement_channel_id.to_string(),
        registered_at(),
    )
}

#[tokio::test]
async fn a_venue_got_again_is_the_cached_one() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("got-cached");
    writing_repository
        .set(venue(&guild_id, "old channel"))
        .await
        .unwrap();
    repository.get(&guild_id).await.unwrap();

    writing_repository
        .set(venue(&guild_id, "new channel"))
        .await
        .unwrap();

    let battle_royale_venue = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_venue.announcement_channel_id(), "old channel");
}

#[tokio::test]
async fn a_venue_set_after_being_got_is_got_right_after() {
    let repository = repository().await;
    let guild_id = guild_id("set-got");
    repository
        .set(venue(&guild_id, "old channel"))
        .await
        .unwrap();
    repository.get(&guild_id).await.unwrap();

    repository
        .set(venue(&guild_id, "new channel"))
        .await
        .unwrap();

    let battle_royale_venue = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_venue.announcement_channel_id(), "new channel");
}

#[tokio::test]
async fn a_venue_removed_after_being_got_is_not_found_right_after() {
    let repository = repository().await;
    let guild_id = guild_id("remove-got");
    repository.set(venue(&guild_id, "channel")).await.unwrap();
    repository.get(&guild_id).await.unwrap();

    repository.remove(&guild_id).await.unwrap();

    assert!(matches!(
        repository.get(&guild_id).await,
        Err(GetError::EntryNotFound(_))
    ));
}

#[tokio::test]
async fn a_venue_not_found_is_found_once_it_has_been_set() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("not-found");
    assert!(matches!(
        repository.get(&guild_id).await,
        Err(GetError::EntryNotFound(_))
    ));

    writing_repository
        .set(venue(&guild_id, "channel"))
        .await
        .unwrap();

    assert!(repository.get(&guild_id).await.is_ok());
}

#[tokio::test]
async fn a_venue_set_leaves_the_venue_got_for_another_guild_cached() {
    let writing_repository = repository().await;
    let repository = repository().await;
    let guild_id = guild_id("other-guild");
    writing_repository
        .set(venue(&guild_id, "old channel"))
        .await
        .unwrap();
    repository.get(&guild_id).await.unwrap();

    writing_repository
        .set(venue(&guild_id, "new channel"))
        .await
        .unwrap();
    repository
        .set(venue(&format!("{}-other", guild_id), "channel"))
        .await
        .unwrap();

    let battle_royale_venue = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_venue.announcement_channel_id(), "old channel");
}
