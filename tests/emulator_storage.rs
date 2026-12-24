// Build only with all three platforms - Purpose: Each emulator needs its adapter
#![cfg(all(feature = "google_cloud", feature = "amazon_web_services", feature = "microsoft_azure"))]
// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the adapter - Purpose: The real one under test
use search_run_receipt::cloud_storage::{CloudStorage, CloudStoreFactory};
// Import the outcome type - Purpose: The factory returns it
use search_run_receipt::error_model::{error_model_exit_code, Outcome};
// Import the location type - Purpose: The factory receives it
use search_run_receipt::location::ParsedLocation;
// Import the platform builders - Purpose: Point them at the emulators
use search_run_receipt::{platform_amazon_web_services::*, platform_google_cloud::*, platform_microsoft_azure::*};
// Import the storage trait - Purpose: Call through the same door as the core
use search_run_receipt::storage_adapter::StorageAdapter;
// Import the clients - Purpose: Builders and stores
use object_store::{aws::AmazonS3Builder, azure::MicrosoftAzureBuilder, gcp::GoogleCloudStorageBuilder, ObjectStore};
// Import shared pointers - Purpose: Stores are shared
use std::sync::Arc;

// Define the structure Factory - Purpose: Open real stores pointed at an emulator
struct Factory(fn(&str) -> Outcome<Arc<dyn ObjectStore>>);

// Implement the factory - Purpose: Use the function for the container
impl CloudStoreFactory for Factory {
    // Define opening - Purpose: One call
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> { (self.0)(&location.container) }
}

// Define a function called emulator_enabled with a name and port - Purpose: A plain cargo test never uses the network, and a missing emulator is said plainly
fn emulator_enabled(name: &str, port: u16) -> bool {
    // Read the switch - Purpose: Only the value 1 turns the tests on
    if std::env::var("EMULATOR_TESTS").as_deref() != Ok("1") { println!("SKIPPED {name}: set EMULATOR_TESTS=1"); return false; }
    // Require an answering port - Purpose: Asking for emulator tests with no emulator is a failure
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_ok(), "{name} does not answer on port {port}");
    // Run the test - Purpose: Both conditions hold
    true
}

// Define a function called request with a method, address, headers and body - Purpose: One local request giving status and body
fn request(method: &str, url: &str, headers: &[&str], body: &[u8]) -> (u16, Vec<u8>) {
    // Import the writer - Purpose: The body goes through standard input
    use std::io::Write;
    // Build the command - Purpose: Status code after the body
    let mut command = std::process::Command::new("curl");
    // Add the arguments - Purpose: Silent with a time limit
    command.args(["-s", "-m", "60", "-w", "\n%{http_code}", "-X", method, "--data-binary", "@-", url]);
    // Add the headers - Purpose: Types and signatures
    for header in headers { command.args(["-H", header]); }
    // Start it - Purpose: With pipes
    let mut child = command.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().expect("curl is needed");
    // Send the body - Purpose: Then close the pipe
    child.stdin.take().unwrap().write_all(body).unwrap();
    // Collect the answer - Purpose: Body and status
    let output = child.wait_with_output().unwrap().stdout;
    // Find the last line break - Purpose: The status follows it
    let split = output.iter().rposition(|byte| *byte == b'\n').unwrap_or(0);
    // Return both - Purpose: Zero means no answer
    (String::from_utf8_lossy(&output[split..]).trim().parse().unwrap_or(0), output[..split].to_vec())
}

// Define a function called unique with a platform - Purpose: A container name no other tool uses
fn unique(platform: &str) -> String { format!("search-run-receipt-{platform}-{}", std::process::id()) }

// Define a function called round_trip with an adapter and a base address - Purpose: Build and recheck a receipt through the adapter and compare with the local bytes
fn round_trip(storage: &CloudStorage, base: &str) {
    // Name the files - Purpose: Under the base
    let (trials, rule, output) = (format!("{base}/trials.csv"), format!("{base}/rule.json"), format!("{base}/receipt.json"));
    // Build the receipt - Purpose: Through the cloud
    let (code, _, errors) = common_run(storage, &["build", "--trials", &trials, "--rule", &rule, "--declared_winner", "trial_52", "--output", &output]);
    // Expect success - Purpose: Show the message otherwise
    assert_eq!(code, 0, "{errors}");
    // Recheck it from the cloud - Purpose: Read back
    assert_eq!(common_run(storage, &["check", "--receipt", &output]).0, 0);
    // Compare with a memory build - Purpose: Identical bytes
    assert_eq!(storage.storage_adapter_read_bytes(&output, u64::MAX).unwrap(), common_receipt(TRIALS, RULE, "trial_52").0.files.borrow()["receipt.json"]);
    // Refuse an oversized object - Purpose: The limit applies in the cloud
    assert_eq!(error_model_exit_code(&storage.storage_adapter_read_bytes(&output, 10).unwrap_err()), 3);
    // Report a missing object - Purpose: Exit three
    assert_eq!(common_run(storage, &["check", "--receipt", &format!("{base}/absent.json")]).0, 3);
}

// Mark the test - Purpose: Amazon through moto
#[test]
// Define the test - Purpose: Read and write
fn amazon_web_services_emulator() {
    // Skip unless asked - Purpose: Hermetic by default
    if !emulator_enabled("moto", 5001) { return; }
    // Make the bucket - Purpose: Unique to this tool
    let bucket = unique("amazon");
    // Create it - Purpose: moto accepts an unsigned request
    assert_eq!(request("PUT", &format!("http://127.0.0.1:5001/{bucket}"), &[], b"").0, 200);
    // Build the adapter - Purpose: Dummy credentials only
    let storage = CloudStorage::cloud_storage_new(Box::new(Factory(|bucket| platform_amazon_web_services_open_store_from_builder(AmazonS3Builder::new().with_endpoint("http://127.0.0.1:5001").with_allow_http(true).with_region("us-east-1").with_access_key_id("dummy").with_secret_access_key("dummy"), bucket)))).unwrap();
    // Name the base - Purpose: s3 form
    let base = format!("s3://{bucket}/runs");
    // Store the inputs - Purpose: Through the adapter
    for (name, text) in [("trials.csv", TRIALS), ("rule.json", RULE)] { storage.storage_adapter_write_atomically(&format!("{base}/{name}"), text.as_bytes()).unwrap(); }
    // Run the checks - Purpose: Whole commands
    round_trip(&storage, &base);
    // Remove the objects and bucket - Purpose: Leave the shared emulator clean
    for path in ["/runs/trials.csv", "/runs/rule.json", "/runs/receipt.json", ""] { request("DELETE", &format!("http://127.0.0.1:5001/{bucket}{path}"), &[], b""); }
}

// Define a function called azure_container with a method and a container - Purpose: A signed container request using the public development key
fn azure_container(method: &str, container: &str) -> u16 {
    // Import the pieces - Purpose: Base64 and SHA-256
    use base64::Engine;
    // Import the digest trait - Purpose: Hash bytes
    use sha2::{Digest, Sha256};
    // Decode the published development key - Purpose: It is not a secret
    let mut key = base64::engine::general_purpose::STANDARD.decode("Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==").unwrap();
    // Pad to one block - Purpose: The keyed hash works on 64 bytes
    key.resize(64, 0);
    // Read the date - Purpose: The signed text holds it
    let date = String::from_utf8(std::process::Command::new("date").args(["-u", "+%a, %d %b %Y %H:%M:%S GMT"]).output().unwrap().stdout).unwrap().trim().to_string();
    // Build the text to sign - Purpose: The documented layout
    let text = format!("{method}\n{}x-ms-date:{date}\nx-ms-version:2021-08-06\n/devstoreaccount1/devstoreaccount1/{container}\nrestype:container", "\n".repeat(11));
    // Hash the inner part - Purpose: First pass
    let first = Sha256::digest(key.iter().map(|byte| byte ^ 0x36).chain(text.bytes()).collect::<Vec<u8>>());
    // Hash the outer part - Purpose: Second pass
    let signature = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(key.iter().map(|byte| byte ^ 0x5c).chain(first.iter().copied()).collect::<Vec<u8>>()));
    // Send the request - Purpose: The emulator answers with a code
    request(method, &format!("http://127.0.0.1:10000/devstoreaccount1/{container}?restype=container"), &[&format!("x-ms-date: {date}"), "x-ms-version: 2021-08-06", "Content-Type:", &format!("Authorization: SharedKey devstoreaccount1:{signature}")], b"").0
}

// Mark the test - Purpose: Azure through Azurite
#[test]
// Define the test - Purpose: Read and write through the blob endpoint
fn microsoft_azure_emulator() {
    // Skip unless asked - Purpose: Hermetic by default
    if !emulator_enabled("Azurite", 10000) { return; }
    // Make the container - Purpose: Unique to this tool
    let container = unique("azure");
    // Create it - Purpose: Signed request
    assert_eq!(azure_container("PUT", &container), 201);
    // Build the adapter - Purpose: The public development account
    let storage = CloudStorage::cloud_storage_new(Box::new(Factory(|container| platform_microsoft_azure_open_store_from_builder(MicrosoftAzureBuilder::new().with_use_emulator(true), container, "devstoreaccount1")))).unwrap();
    // Name the base - Purpose: abfss form
    let base = format!("abfss://{container}@devstoreaccount1.dfs.core.windows.net/runs");
    // Store the inputs - Purpose: Through the adapter
    for (name, text) in [("trials.csv", TRIALS), ("rule.json", RULE)] { storage.storage_adapter_write_atomically(&format!("{base}/{name}"), text.as_bytes()).unwrap(); }
    // Run the checks - Purpose: Whole commands
    round_trip(&storage, &base);
    // Remove the container - Purpose: Leave nothing
    azure_container("DELETE", &container);
}

// Define a function called google_bucket with a port and a name - Purpose: Create a bucket and report the status
fn google_bucket(port: u16, bucket: &str) -> u16 {
    // Post the bucket - Purpose: The JSON interface
    request("POST", &format!("http://127.0.0.1:{port}/storage/v1/b?project=test"), &["content-type: application/json"], format!("{{\"name\":\"{bucket}\"}}").as_bytes()).0
}

// Define a function called google_remove with a port, a bucket and names - Purpose: Delete the objects and then the bucket
fn google_remove(port: u16, bucket: &str, names: &[&str]) {
    // Delete each object - Purpose: Buckets must be empty
    for name in names { request("DELETE", &format!("http://127.0.0.1:{port}/storage/v1/b/{bucket}/o/runs%2F{name}"), &[], b""); }
    // Delete the bucket - Purpose: Leave nothing
    request("DELETE", &format!("http://127.0.0.1:{port}/storage/v1/b/{bucket}"), &[], b"");
}

// Define a function called google_storage with an emulator host function - Purpose: An adapter pointed at one Google look-alike
fn google_storage(open: fn(&str) -> Outcome<Arc<dyn ObjectStore>>) -> CloudStorage { CloudStorage::cloud_storage_new(Box::new(Factory(open))).unwrap() }

// Mark the test - Purpose: Google reading through fake-gcs-server
#[test]
// Define the test - Purpose: Reading works and writing is refused by this emulator
fn google_cloud_emulator_reading() {
    // Skip unless asked - Purpose: Hermetic by default
    if !emulator_enabled("fake-gcs-server", 4443) { return; }
    // Make the bucket - Purpose: Unique to this tool
    let bucket = unique("google");
    // Create it - Purpose: JSON interface
    assert_eq!(google_bucket(4443, &bucket), 200);
    // Seed the inputs through the JSON upload - Purpose: This emulator refuses the client's upload
    for (name, text) in [("trials.csv", TRIALS), ("rule.json", RULE)] { assert_eq!(request("POST", &format!("http://127.0.0.1:4443/upload/storage/v1/b/{bucket}/o?uploadType=media&name=runs%2F{name}"), &["content-type: application/octet-stream"], text.as_bytes()).0, 200); }
    // Build the adapter - Purpose: No real credential
    let storage = google_storage(|bucket| platform_google_cloud_open_store_from_builder(platform_google_cloud_apply_emulator(GoogleCloudStorageBuilder::new(), "127.0.0.1:4443"), bucket));
    // Check through the cloud - Purpose: Reading is proved
    let (code, output, errors) = common_run(&storage, &["check", "--trials", &format!("gs://{bucket}/runs/trials.csv"), "--rule", &format!("gs://{bucket}/runs/rule.json"), "--declared_winner", "trial_52"]);
    // Expect a valid report - Purpose: Show the message otherwise
    assert!(code == 0 && output.contains("\"valid\""), "{code} {errors}");
    // Write through the adapter - Purpose: Record what this emulator does
    let written = storage.storage_adapter_write_atomically(&format!("gs://{bucket}/runs/receipt.json"), b"x");
    // Print the outcome - Purpose: The documents report it
    println!("fake-gcs-server write outcome: {}", written.as_ref().map(|_| "accepted".to_string()).unwrap_or_else(|error| error.message.clone()));
    // Remove the bucket - Purpose: Leave nothing
    google_remove(4443, &bucket, &["trials.csv", "rule.json", "receipt.json"]);
}

// Mark the test - Purpose: Google writing through storage-testbench
#[test]
// Define the test - Purpose: The written bytes arrive, proved by a second path
fn google_cloud_testbench_writing() {
    // Skip unless asked - Purpose: Hermetic by default
    if !emulator_enabled("storage-testbench", 9000) { return; }
    // Make the bucket - Purpose: Unique to this tool
    let bucket = unique("testbench");
    // Create it - Purpose: JSON interface
    assert_eq!(google_bucket(9000, &bucket), 200);
    // Build the adapter - Purpose: No real credential
    let storage = google_storage(|bucket| platform_google_cloud_open_store_from_builder(platform_google_cloud_apply_emulator(GoogleCloudStorageBuilder::new(), "127.0.0.1:9000"), bucket));
    // Build the expected receipt - Purpose: The local bytes
    let expected = common_receipt(TRIALS, RULE, "trial_52").0.files.borrow()["receipt.json"].clone();
    // Write it through the adapter - Purpose: The answer may lack a header the client wants
    let written = storage.storage_adapter_write_atomically(&format!("gs://{bucket}/runs/receipt.json"), &expected);
    // Print the outcome - Purpose: The documents report it
    println!("storage-testbench write outcome: {}", written.as_ref().map(|_| "accepted".to_string()).unwrap_or_else(|error| error.message.clone()));
    // Read it back by the JSON interface - Purpose: Independent of the adapter
    assert_eq!(request("GET", &format!("http://127.0.0.1:9000/storage/v1/b/{bucket}/o/runs%2Freceipt.json?alt=media"), &[], b""), (200, expected));
    // Remove the bucket - Purpose: Leave nothing
    google_remove(9000, &bucket, &["receipt.json"]);
}
