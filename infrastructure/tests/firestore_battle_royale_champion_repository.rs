//! Runs against the Firestore emulator at `FIRESTORE_EMULATOR_HOST`.
//! `task test` starts one for the run.

mod common;

use application::repository::battle_royale_champion_repository::{
    BattleRoyaleChampionRepository, GetError, RemoveError,
};
use chrono::{DateTime, TimeZone, Utc};
use common::guild_id;
use domain::model::battle_royale_champion::BattleRoyaleChampion;
use infrastructure::repository::firestore_battle_royale_champion_repository::FirestoreBattleRoyaleChampionRepository;

async fn repository() -> FirestoreBattleRoyaleChampionRepository {
    FirestoreBattleRoyaleChampionRepository::new(common::emulator_firestore_db().await)
}

/// Firestore keeps timestamps to the microsecond, so the moments written are whole microseconds
/// for them to be read back unchanged.
fn crowned_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 10, 24, 22, 0, 0).unwrap() + chrono::Duration::microseconds(789)
}

fn battle_royale_champion(guild_id: &str, character_name: &str) -> BattleRoyaleChampion {
    BattleRoyaleChampion::new(
        guild_id.to_string(),
        "participant".to_string(),
        character_name.to_string(),
        "a swordsman".to_string(),
        crowned_at(),
    )
}

#[tokio::test]
async fn a_champion_set_is_got_back_as_it_was() {
    let repository = repository().await;
    let guild_id = guild_id("set");
    let mut battle_royale_champion = battle_royale_champion(&guild_id, "a hero");
    battle_royale_champion.add_scar("a scarred knee");
    battle_royale_champion.add_scar("a broken sword");

    repository.set(battle_royale_champion).await.unwrap();

    let battle_royale_champion = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_champion.guild_id(), guild_id);
    assert_eq!(
        battle_royale_champion.participant_display_name(),
        "participant"
    );
    assert_eq!(battle_royale_champion.character_name(), "a hero");
    assert_eq!(battle_royale_champion.character_profile(), "a swordsman");
    assert_eq!(
        battle_royale_champion.scars(),
        &["a scarred knee", "a broken sword"]
    );
    assert_eq!(*battle_royale_champion.crowned_at(), crowned_at());
}

#[tokio::test]
async fn a_champion_set_again_replaces_the_one_before() {
    let repository = repository().await;
    let guild_id = guild_id("replace");

    let mut old_battle_royale_champion = battle_royale_champion(&guild_id, "an old hero");
    old_battle_royale_champion.add_scar("a scarred knee");
    repository.set(old_battle_royale_champion).await.unwrap();
    repository
        .set(battle_royale_champion(&guild_id, "a new hero"))
        .await
        .unwrap();

    let battle_royale_champion = repository.get(&guild_id).await.unwrap();
    assert_eq!(battle_royale_champion.character_name(), "a new hero");
    assert!(battle_royale_champion.scars().is_empty());
}

#[tokio::test]
async fn a_champion_never_set_is_not_found() {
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
async fn a_champion_removed_is_gone() {
    let repository = repository().await;
    let guild_id = guild_id("remove");
    repository
        .set(battle_royale_champion(&guild_id, "a hero"))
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
