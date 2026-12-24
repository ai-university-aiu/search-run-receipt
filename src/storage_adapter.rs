// Import the error helpers - Purpose: Every failure is an unreadable or unwritable error
use crate::error_model::{error_model_unreadable, Outcome};
// Import the location parser - Purpose: The local adapter refuses cloud addresses
use crate::location::{location_parse, LocationPlatform};
// Import interior mutability - Purpose: The memory store is written through a shared reference
use std::cell::RefCell;
// Import the ordered map - Purpose: The memory store holds files by name
use std::collections::BTreeMap;
// Import the reading and writing traits - Purpose: Bounded reads and complete writes
use std::io::{Read, Write};

// Define the trait StorageAdapter - Purpose: The only door through which the tool touches stored files
pub trait StorageAdapter {
    // Declare reading - Purpose: Fetch one file of at most the given size
    fn storage_adapter_read_bytes(&self, location: &str, maximum: u64) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store one file completely or not at all
    fn storage_adapter_write_atomically(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define the function storage_adapter_too_large - Purpose: One message for every oversized input
pub fn storage_adapter_too_large(location: &str, maximum: u64) -> crate::error_model::SearchRunReceiptError {
    // Return the error - Purpose: Name the limit
    error_model_unreadable(format!("cannot read {location}: it is larger than maximum_file_bytes, {maximum}"))
}

// Define the function storage_adapter_local_path - Purpose: Refuse cloud addresses where no cloud adapter exists
fn storage_adapter_local_path(location: &str) -> Outcome<String> {
    // Parse the address - Purpose: Learn its platform
    let parsed = location_parse(location)?;
    // Refuse a cloud address - Purpose: Tell the user how to get the adapter
    if parsed.platform != LocationPlatform::Local { return Err(error_model_unreadable(format!("the location {location} needs a cloud adapter; rebuild with the feature google_cloud, amazon_web_services or microsoft_azure"))); }
    // Return the path - Purpose: Hand it to the caller
    Ok(parsed.path)
}

// Define the structure LocalStorage - Purpose: The always built local file adapter
pub struct LocalStorage;

// Implement the adapter for local files - Purpose: The open source path
impl StorageAdapter for LocalStorage {
    // Define reading - Purpose: Never hold more than the limit
    fn storage_adapter_read_bytes(&self, location: &str, maximum: u64) -> Outcome<Vec<u8>> {
        // Require a local path - Purpose: No cloud part here
        let path = storage_adapter_local_path(location)?;
        // Describe a failure - Purpose: The same words for opening and reading
        let failed = |error: std::io::Error| error_model_unreadable(format!("cannot read {location}: {error}"));
        // Create the buffer - Purpose: Collect the bytes
        let mut bytes = Vec::new();
        // Read one byte past the limit - Purpose: Detect an oversized or endless file
        std::fs::File::open(path).map_err(failed)?.take(maximum.saturating_add(1)).read_to_end(&mut bytes).map_err(failed)?;
        // Refuse an oversized file - Purpose: The stated limit
        if bytes.len() as u64 > maximum { return Err(storage_adapter_too_large(location, maximum)); }
        // Return the bytes - Purpose: Hand them to the reader
        Ok(bytes)
    }

    // Define writing - Purpose: A reader never sees half a file
    fn storage_adapter_write_atomically(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Require a local path - Purpose: No cloud part here
        let path = storage_adapter_local_path(location)?;
        // Name a temporary neighbour - Purpose: Renaming within one folder is atomic
        let partial = format!("{path}.{}.partial", std::process::id());
        // Write, flush and rename - Purpose: The target changes in one step
        let outcome = std::fs::File::create_new(&partial).and_then(|mut file| file.write_all(bytes).and_then(|_| file.sync_all())).and_then(|_| std::fs::rename(&partial, &path));
        // Report a failure after removing the leftover - Purpose: Exit code three
        outcome.map_err(|error| { let _ = std::fs::remove_file(&partial); error_model_unreadable(format!("cannot write {location}: {error}")) })
    }
}

// Derive the empty default - Purpose: A store starts with no files
#[derive(Default)]
// Define the structure MemoryStorage - Purpose: Files held in memory for tests and library callers
pub struct MemoryStorage {
    // Field holding the files - Purpose: Name to bytes
    pub files: RefCell<BTreeMap<String, Vec<u8>>>,
}

// Implement the adapter for memory - Purpose: Run without a disk
impl StorageAdapter for MemoryStorage {
    // Define reading - Purpose: The same limit as on disk
    fn storage_adapter_read_bytes(&self, location: &str, maximum: u64) -> Outcome<Vec<u8>> {
        // Find the file - Purpose: A missing name cannot be read
        let bytes = self.files.borrow().get(location).cloned().ok_or_else(|| error_model_unreadable(format!("cannot read {location}: not found")))?;
        // Refuse an oversized file - Purpose: The stated limit
        if bytes.len() as u64 > maximum { return Err(storage_adapter_too_large(location, maximum)); }
        // Return the bytes - Purpose: Hand them to the reader
        Ok(bytes)
    }

    // Define writing - Purpose: Replace the named file
    fn storage_adapter_write_atomically(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Store the bytes - Purpose: Later reads see them
        self.files.borrow_mut().insert(location.to_string(), bytes.to_vec());
        // Return success - Purpose: Memory writes do not fail
        Ok(())
    }
}
