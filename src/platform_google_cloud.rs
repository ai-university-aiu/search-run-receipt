// Import the error helper - Purpose: Setup failures are unreadable input
use crate::error_model::{error_model_unreadable, Outcome};
// Import the Google client - Purpose: The only place it is named
use object_store::{gcp::{GcpCredential, GoogleCloudStorageBuilder}, ObjectStore, StaticCredentialProvider};
// Import shared pointers - Purpose: One common type
use std::sync::Arc;

// Define the function platform_google_cloud_apply_emulator - Purpose: Point at a local look-alike without any real credential
pub fn platform_google_cloud_apply_emulator(builder: GoogleCloudStorageBuilder, host: &str) -> GoogleCloudStorageBuilder {
    // Add the plain web scheme when absent - Purpose: A bare host and port is allowed
    let base = if host.contains("://") { host.to_string() } else { format!("http://{host}") };
    // Make a placeholder credential - Purpose: The client would otherwise search for a real one; this is not a secret
    let placeholder = Arc::new(StaticCredentialProvider::new(GcpCredential { bearer: "local-emulator-placeholder".to_string() }));
    // Point at the host - Purpose: Unsigned requests with the placeholder
    builder.with_base_url(&base).with_skip_signature(true).with_credentials(placeholder)
}

// Define the function platform_google_cloud_open_store_from_builder - Purpose: Tests pass a builder that reads no real environment
pub fn platform_google_cloud_open_store_from_builder(builder: GoogleCloudStorageBuilder, bucket: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Build the store - Purpose: The vendor error is not copied because it could name a credential file
    let store = builder.with_bucket_name(bucket).build().map_err(|_| error_model_unreadable(format!("the Google store for gs://{bucket} could not be set up; check the standard credentials")))?;
    // Return the store - Purpose: Hand it to the adapter
    Ok(Arc::new(store))
}

// Define the function platform_google_cloud_open_store - Purpose: The standard settings, honoring the emulator variable
pub fn platform_google_cloud_open_store(bucket: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Start from the environment - Purpose: Variables and attached identity
    let builder = GoogleCloudStorageBuilder::from_env();
    // Read the standard emulator variable - Purpose: For local testing only
    let emulator = std::env::var("STORAGE_EMULATOR_HOST").unwrap_or_default();
    // Use the emulator when named - Purpose: Otherwise the real service
    let chosen = if emulator.trim().is_empty() { builder } else { platform_google_cloud_apply_emulator(builder, emulator.trim()) };
    // Finish the store - Purpose: Shared error handling
    platform_google_cloud_open_store_from_builder(chosen, bucket)
}
