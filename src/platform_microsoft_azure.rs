// Import the error helper - Purpose: Setup failures are unreadable input
use crate::error_model::{error_model_unreadable, Outcome};
// Import the Azure client - Purpose: The only place it is named
use object_store::{azure::MicrosoftAzureBuilder, ObjectStore};
// Import shared pointers - Purpose: One common type
use std::sync::Arc;

// Define the function platform_microsoft_azure_open_store_from_builder - Purpose: Tests pass a builder that reads no real environment
pub fn platform_microsoft_azure_open_store_from_builder(builder: MicrosoftAzureBuilder, container: &str, account: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Name the container - Purpose: The address always has one
    let named = builder.with_container_name(container);
    // Prefer an account named in the address - Purpose: Otherwise the standard variable supplies it
    let named = if account.is_empty() { named } else { named.with_account(account) };
    // Build the store - Purpose: The vendor error is not copied because it could name a credential file
    let store = named.build().map_err(|_| error_model_unreadable(format!("the Azure store for container {container} could not be set up; name the account and check the credentials")))?;
    // Return the store - Purpose: Hand it to the adapter
    Ok(Arc::new(store))
}

// Define the function platform_microsoft_azure_open_store - Purpose: The standard environment settings
pub fn platform_microsoft_azure_open_store(container: &str, account: &str) -> Outcome<Arc<dyn ObjectStore>> {
    // Start from the environment - Purpose: Variables and attached identity
    platform_microsoft_azure_open_store_from_builder(MicrosoftAzureBuilder::from_env(), container, account)
}
