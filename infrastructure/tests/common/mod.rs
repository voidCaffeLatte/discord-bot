use chrono::Utc;
use firestore::gcloud_sdk::google_cloud_auth::credentials::anonymous;
use firestore::{FirestoreDb, FirestoreDbOptions};

/// The URL and the credentials are both given explicitly, so that the client can never fall back
/// to the production service or to the machine's own credentials, whatever the environment holds.
pub async fn emulator_firestore_db() -> FirestoreDb {
    let emulator_host = std::env::var("FIRESTORE_EMULATOR_HOST")
        .expect("Environment variable \"FIRESTORE_EMULATOR_HOST\" is specified");
    let firestore_db_options = FirestoreDbOptions {
        firebase_api_url: Some(format!("http://{}", emulator_host)),
        ..FirestoreDbOptions::new("discord-bot-test".to_string())
    };
    FirestoreDb::with_options_auth(firestore_db_options, anonymous::Builder::new().build())
        .await
        .expect("the Firestore emulator has to be reachable")
}

/// Every test works on guilds of its own, so that the tests sharing the emulator never see each
/// other's documents.
pub fn guild_id(name: &str) -> String {
    format!("{}-{}", name, Utc::now().timestamp_nanos_opt().unwrap())
}
