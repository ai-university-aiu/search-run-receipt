// Build these tests only with a cloud feature - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the adapter under test - Purpose: With a fake store behind it
use search_run_receipt::cloud_storage::{CloudStorage, CloudStoreFactory};
// Import the error pieces - Purpose: Check exit codes
use search_run_receipt::error_model::{error_model_exit_code, Outcome};
// Import the location type - Purpose: The factory receives it
use search_run_receipt::location::ParsedLocation;
// Import the storage trait - Purpose: Call through the same door as the core
use search_run_receipt::storage_adapter::StorageAdapter;
// Import the in memory object store - Purpose: A stand in for every platform
use object_store::{memory::InMemory, ObjectStore};
// Import shared pointers - Purpose: One store is shared
use std::sync::Arc;

// Define the structure Fake - Purpose: A factory that always returns the same memory store
struct Fake(Arc<InMemory>);

// Implement the factory - Purpose: No network
impl CloudStoreFactory for Fake {
    // Define opening - Purpose: Hand out the shared store
    fn cloud_storage_open_store(&self, _: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> { Ok(self.0.clone()) }
}

// Define a function called fake_storage - Purpose: A fresh adapter over a fresh store
fn fake_storage() -> CloudStorage {
    // Build the adapter - Purpose: With the fake factory
    CloudStorage::cloud_storage_new(Box::new(Fake(Arc::new(InMemory::new())))).unwrap()
}

// Mark the test - Purpose: acceptance_four_location_forms
#[test]
// Define the test - Purpose: The same inputs from every location form give identical receipts
fn four_location_forms_give_identical_receipts() {
    // Collect the receipts - Purpose: One per form
    let mut receipts = Vec::new();
    // Create a local folder - Purpose: The first form
    let folder = std::env::temp_dir().join(format!("search_run_receipt_forms_{}", std::process::id()));
    // Make it - Purpose: Local writes need it
    std::fs::create_dir_all(&folder).unwrap();
    // Loop block: for each form, build a receipt - Purpose: Local, Google, Amazon and Azure
    for base in [folder.to_str().unwrap().to_string(), "gs://bucket/runs".to_string(), "s3://bucket/runs".to_string(), "abfss://box@account.dfs.core.windows.net/runs".to_string()] {
        // Create the adapter - Purpose: Fake clouds
        let storage = fake_storage();
        // Name the three files - Purpose: Under this base
        let (trials, rule, output) = (format!("{base}/trials.csv"), format!("{base}/rule.json"), format!("{base}/receipt.json"));
        // Store the trials - Purpose: Input
        storage.storage_adapter_write_atomically(&trials, TRIALS.as_bytes()).unwrap();
        // Store the rule - Purpose: Input
        storage.storage_adapter_write_atomically(&rule, RULE.as_bytes()).unwrap();
        // Build the receipt - Purpose: The command under test
        assert_eq!(common_run(&storage, &["build", "--trials", &trials, "--rule", &rule, "--declared_winner", "trial_52", "--output", &output]).0, 0);
        // Keep the bytes - Purpose: Compare
        receipts.push(storage.storage_adapter_read_bytes(&output, u64::MAX).unwrap());
    }
    // Remove the folder - Purpose: Leave nothing behind
    std::fs::remove_dir_all(&folder).unwrap();
    // Expect identical bytes - Purpose: The promise
    assert!(receipts.windows(2).all(|pair| pair[0] == pair[1]));
}

// Mark the test - Purpose: Limits, missing objects and odd addresses
#[test]
// Define the test - Purpose: All are exit code three
fn cloud_failures_are_unreadable_input() {
    // Create the adapter - Purpose: Fake clouds
    let storage = fake_storage();
    // Store an object - Purpose: Ten bytes
    storage.storage_adapter_write_atomically("s3://bucket/ten", b"0123456789").unwrap();
    // Loop block: for each bad read, expect the code - Purpose: Missing, oversized, no object, dotted path, bad account host
    for (location, maximum) in [("s3://bucket/absent", 100), ("s3://bucket/ten", 9), ("s3://bucket", 100), ("s3://bucket/a/../ten", 100), ("abfss://box@elsewhere/x", 100), ("gs:///x", 100)] {
        // Expect exit three - Purpose: Unreadable input
        assert_eq!(error_model_exit_code(&storage.storage_adapter_read_bytes(location, maximum).unwrap_err()), 3, "{location}");
    }
    // Read at the exact limit - Purpose: The near example
    assert_eq!(storage.storage_adapter_read_bytes("s3://bucket/ten", 10).unwrap().len(), 10);
}
