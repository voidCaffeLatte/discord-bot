use crate::repository::firestore_support::{
    from_firestore_instant, into_backoff_error, into_firestore_instant, transaction_options,
};
use application::repository::battle_royale_champion_repository::{
    BattleRoyaleChampionRepository, GetError, RemoveError, SetError,
};
use async_trait::async_trait;
use domain::model::battle_royale_champion::BattleRoyaleChampion;
use firestore::errors::FirestoreError;
use firestore::{FirestoreDb, FirestoreInstant};
use serde::{Deserialize, Serialize};

/// Each champion is a document keyed by its guild ID, so that a guild can never hold two thrones.
pub struct FirestoreBattleRoyaleChampionRepository {
    firestore_db: FirestoreDb,
}

impl FirestoreBattleRoyaleChampionRepository {
    const COLLECTION_NAME: &'static str = "battle_royale_champions";

    pub fn new(firestore_db: FirestoreDb) -> Self {
        Self { firestore_db }
    }
}

#[async_trait]
impl BattleRoyaleChampionRepository for FirestoreBattleRoyaleChampionRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleChampion, GetError> {
        let battle_royale_champion_document = self
            .firestore_db
            .fluent()
            .select()
            .by_id_in(Self::COLLECTION_NAME)
            .obj::<BattleRoyaleChampionDocument>()
            .one(guild_id)
            .await
            .map_err(|error| GetError::Unexpected(error.into()))?
            .ok_or_else(|| GetError::EntryNotFound(guild_id.to_string()))?;

        battle_royale_champion_document
            .try_into()
            .map_err(GetError::Unexpected)
    }

    async fn set(&self, battle_royale_champion: BattleRoyaleChampion) -> Result<(), SetError> {
        let battle_royale_champion_document =
            BattleRoyaleChampionDocument::try_from(&battle_royale_champion)
                .map_err(SetError::Unexpected)?;

        self.firestore_db
            .run_transaction_with_options::<_, _, FirestoreError>(
                |firestore_db, transaction| {
                    let result = firestore_db
                        .fluent()
                        .update()
                        .in_col(Self::COLLECTION_NAME)
                        .document_id(&battle_royale_champion_document.guild_id)
                        .object(&battle_royale_champion_document)
                        .add_to_transaction(transaction)
                        .map(|_| ())
                        .map_err(into_backoff_error);
                    Box::pin(async move { result })
                },
                transaction_options(),
            )
            .await
            .map_err(|error| SetError::Unexpected(error.into()))
    }

    async fn remove(&self, guild_id: &str) -> Result<(), RemoveError> {
        // The champion is looked up within the transaction deleting it, so that a removal racing
        // another one is told apart from a removal of a champion that was never there
        let is_removed = self
            .firestore_db
            .run_transaction_with_options::<_, _, FirestoreError>(
                |firestore_db, transaction| {
                    let guild_id = guild_id.to_string();
                    Box::pin(async move {
                        let battle_royale_champion_document = firestore_db
                            .fluent()
                            .select()
                            .by_id_in(Self::COLLECTION_NAME)
                            .obj::<BattleRoyaleChampionDocument>()
                            .one(&guild_id)
                            .await
                            .map_err(into_backoff_error)?;
                        if battle_royale_champion_document.is_none() {
                            return Ok(false);
                        }

                        firestore_db
                            .fluent()
                            .delete()
                            .from(Self::COLLECTION_NAME)
                            .document_id(guild_id)
                            .add_to_transaction(transaction)
                            .map_err(into_backoff_error)?;
                        Ok(true)
                    })
                },
                transaction_options(),
            )
            .await
            .map_err(|error| RemoveError::Unexpected(error.into()))?;

        if is_removed {
            Ok(())
        } else {
            Err(RemoveError::EntryNotFound(guild_id.to_string()))
        }
    }
}

#[derive(Serialize, Deserialize)]
struct BattleRoyaleChampionDocument {
    #[serde(alias = "_firestore_id", skip_serializing)]
    guild_id: String,
    participant_display_name: String,
    character_name: String,
    character_profile: String,
    scars: Vec<String>,
    #[serde(with = "firestore::serialize_as_timestamp")]
    crowned_at: FirestoreInstant,
}

impl TryFrom<&BattleRoyaleChampion> for BattleRoyaleChampionDocument {
    type Error = anyhow::Error;

    fn try_from(battle_royale_champion: &BattleRoyaleChampion) -> Result<Self, Self::Error> {
        Ok(Self {
            guild_id: battle_royale_champion.guild_id().to_string(),
            participant_display_name: battle_royale_champion
                .participant_display_name()
                .to_string(),
            character_name: battle_royale_champion.character_name().to_string(),
            character_profile: battle_royale_champion.character_profile().to_string(),
            scars: battle_royale_champion.scars().to_vec(),
            crowned_at: into_firestore_instant(battle_royale_champion.crowned_at())?,
        })
    }
}

impl TryFrom<BattleRoyaleChampionDocument> for BattleRoyaleChampion {
    type Error = anyhow::Error;

    fn try_from(
        battle_royale_champion_document: BattleRoyaleChampionDocument,
    ) -> Result<Self, Self::Error> {
        let mut battle_royale_champion = BattleRoyaleChampion::new(
            battle_royale_champion_document.guild_id,
            battle_royale_champion_document.participant_display_name,
            battle_royale_champion_document.character_name,
            battle_royale_champion_document.character_profile,
            from_firestore_instant(&battle_royale_champion_document.crowned_at)?,
        );
        // The scars are added back the way they were won, so that a document edited by hand is
        // still held to the limits a champion is kept within
        for scar in &battle_royale_champion_document.scars {
            battle_royale_champion.add_scar(scar);
        }

        Ok(battle_royale_champion)
    }
}
