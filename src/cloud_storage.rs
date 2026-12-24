// Import the error helpers - Purpose: Failures are unreadable input or unwritable output
use crate::error_model::{error_model_unreadable, Outcome};
// Import the location parser - Purpose: Choose platform, container and object
use crate::location::{location_parse, LocationPlatform, ParsedLocation};
// Import the adapter trait and local adapter - Purpose: Local paths behave exactly as before
use crate::storage_adapter::{storage_adapter_too_large, LocalStorage, StorageAdapter};
// Import the stream helper - Purpose: Read an object piece by piece
use futures::StreamExt;
// Import the object store pieces - Purpose: One open source interface for three platforms
use object_store::{path::Path as ObjectPath, ObjectStore, ObjectStoreExt};
// Import shared pointers - Purpose: Stores are shared
use std::sync::Arc;

// Define the trait CloudStoreFactory - Purpose: The seam where tests replace a real platform
pub trait CloudStoreFactory {
    // Declare opening a store - Purpose: One store for the container of a location
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>>;
}

// Define the structure EnvironmentStoreFactory - Purpose: Real stores with standard credential search
pub struct EnvironmentStoreFactory;

// Implement the factory - Purpose: One arm for each platform that was built in
impl CloudStoreFactory for EnvironmentStoreFactory {
    // Define opening - Purpose: Choose by platform
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Choose the platform module - Purpose: Only those files name a vendor client
        match location.platform {
            // Apply the gate - Purpose: Google only when built
            #[cfg(feature = "google_cloud")]
            // Arm for Google - Purpose: gs addresses
            LocationPlatform::GoogleCloud => crate::platform_google_cloud::platform_google_cloud_open_store(&location.container),
            // Apply the gate - Purpose: Amazon only when built
            #[cfg(feature = "amazon_web_services")]
            // Arm for Amazon - Purpose: s3 addresses
            LocationPlatform::AmazonWebServices => crate::platform_amazon_web_services::platform_amazon_web_services_open_store(&location.container),
            // Apply the gate - Purpose: Azure only when built
            #[cfg(feature = "microsoft_azure")]
            // Arm for Azure - Purpose: abfss addresses
            LocationPlatform::MicrosoftAzure => crate::platform_microsoft_azure::platform_microsoft_azure_open_store(&location.container, &location.account),
            // Apply the allowance - Purpose: With every feature built only local reaches here
            #[allow(unreachable_patterns)]
            // Arm for a platform that was not built - Purpose: Say which features exist
            _ => Err(error_model_unreadable("this cloud platform is not built into the program; rebuild with the feature google_cloud, amazon_web_services or microsoft_azure")),
        }
    }
}

// Define the function cloud_storage_reason - Purpose: Say what failed without copying error text that could carry tokens
fn cloud_storage_reason(error: &object_store::Error) -> &'static str {
    // Choose by kind - Purpose: Three plain reasons
    match error {
        // Arm for a missing object - Purpose: The common case
        object_store::Error::NotFound { .. } => "the object was not found",
        // Arm for refused access - Purpose: Check credentials
        object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing",
        // Arm for the rest - Purpose: Unreachable or odd
        _ => "the store could not be reached or refused the request",
    }
}

// Define the structure CloudStorage - Purpose: Serve local paths and the three cloud forms
pub struct CloudStorage {
    // Field holding the factory - Purpose: Where stores come from
    factory: Box<dyn CloudStoreFactory>,
    // Field holding the runtime - Purpose: Make the asynchronous calls wait
    runtime: tokio::runtime::Runtime,
}

// Implement construction and helpers - Purpose: Keep the trait methods short
impl CloudStorage {
    // Define the function cloud_storage_new - Purpose: Build the adapter
    pub fn cloud_storage_new(factory: Box<dyn CloudStoreFactory>) -> Outcome<CloudStorage> {
        // Build a one thread runtime - Purpose: No extra workers
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_unreadable("the runtime for cloud storage could not be started"))?;
        // Return the adapter - Purpose: Ready to use
        Ok(CloudStorage { factory, runtime })
    }

    // Define the function cloud_storage_open - Purpose: Open the store and object path of a cloud location
    fn cloud_storage_open(&self, parsed: &ParsedLocation, location: &str) -> Outcome<(Arc<dyn ObjectStore>, ObjectPath)> {
        // Convert the path - Purpose: The store rejects odd characters
        let path = ObjectPath::parse(&parsed.path).map_err(|_| error_model_unreadable(format!("the location {location} has a path the store cannot accept")))?;
        // Return store and path - Purpose: Both calls need them
        Ok((self.factory.cloud_storage_open_store(parsed)?, path))
    }
}

// Implement the adapter - Purpose: One door for every location form
impl StorageAdapter for CloudStorage {
    // Define reading - Purpose: Never hold more than the limit
    fn storage_adapter_read_bytes(&self, location: &str, maximum: u64) -> Outcome<Vec<u8>> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Use the local adapter for local paths - Purpose: Unchanged behavior
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_read_bytes(location, maximum); }
        // Open the store - Purpose: Prepare the request
        let (store, path) = self.cloud_storage_open(&parsed, location)?;
        // Describe a failure - Purpose: A safe reason
        let failed = |error: object_store::Error| error_model_unreadable(format!("cannot read {location}: {}", cloud_storage_reason(&error)));
        // Fetch within the runtime - Purpose: Check the stated size, then count what arrives
        self.runtime.block_on(async {
            // Ask for the object - Purpose: The answer states its size
            let answer = store.get(&path).await.map_err(failed)?;
            // Refuse an oversized object - Purpose: Before its bytes are read
            if answer.meta.size > maximum { return Err(storage_adapter_too_large(location, maximum)); }
            // Prepare to collect - Purpose: Piece by piece
            let (mut stream, mut bytes) = (answer.into_stream(), Vec::new());
            // Read each piece - Purpose: A wrong stated size must not exceed the limit
            while let Some(piece) = stream.next().await {
                // Keep the piece - Purpose: In order
                bytes.extend_from_slice(&piece.map_err(failed)?);
                // Stop past the limit - Purpose: Bounded memory
                if bytes.len() as u64 > maximum { return Err(storage_adapter_too_large(location, maximum)); }
            }
            // Return the bytes - Purpose: The whole object
            Ok(bytes)
        })
    }

    // Define writing - Purpose: An object appears whole or not at all
    fn storage_adapter_write_atomically(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Use the local adapter for local paths - Purpose: Unchanged behavior
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_write_atomically(location, bytes); }
        // Open the store - Purpose: Prepare the request
        let (store, path) = self.cloud_storage_open(&parsed, location)?;
        // Put the object - Purpose: One request
        self.runtime.block_on(store.put(&path, bytes.to_vec().into())).map(|_| ()).map_err(|error| error_model_unreadable(format!("cannot write {location}: {}", cloud_storage_reason(&error))))
    }
}
