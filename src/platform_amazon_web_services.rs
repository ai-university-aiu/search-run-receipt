// Import the error helper - Purpose: Setup failures are unreadable input
use crate::error_model::{error_model_unreadable, Outcome};
// Import the Amazon client - Purpose: The only place it is named
use object_store::{aws::AmazonS3Builder, ObjectStore};
// Import shared pointers - Purpose: One common type
use std::sync::Arc;

// Define the function platform_amazon_web_services_open_store_from_builder - Purpose: Tests pass a builder that reads no real environment
pub fn platform_amazon_web_services_open_store_from_builder(builder: AmazonS3Builder, bucket: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Build the store - Purpose: The vendor error is not copied because it could name a credential file
    let store = builder.with_bucket_name(bucket).build().map_err(|_| error_model_unreadable(format!("the Amazon store for s3://{bucket} could not be set up; check the standard credentials and region")))?;
    // Return the store - Purpose: Hand it to the adapter
    Ok(Arc::new(store))
}

// Define the function platform_amazon_web_services_open_store - Purpose: The standard environment settings
pub fn platform_amazon_web_services_open_store(bucket: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Start from the environment - Purpose: Variables and attached identity
    platform_amazon_web_services_open_store_from_builder(AmazonS3Builder::from_env(), bucket)
}
