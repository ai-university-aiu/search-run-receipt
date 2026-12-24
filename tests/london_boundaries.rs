// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the error model - Purpose: The fake raises real errors
use search_run_receipt::error_model::{error_model_unreadable, Outcome};
// Import the storage trait - Purpose: The boundary being faked
use search_run_receipt::storage_adapter::StorageAdapter;
// Import interior mutability - Purpose: Record the conversation
use std::cell::RefCell;

// Define the structure called ScriptedStorage - Purpose: A mock that answers from a script and records every call
struct ScriptedStorage {
    // Field holding the readable locations - Purpose: Anything else fails
    readable: Vec<(&'static str, &'static str)>,
    // Field holding the calls - Purpose: The order of the conversation
    calls: RefCell<Vec<String>>,
}

// Implement the adapter - Purpose: Stand in for real storage
impl StorageAdapter for ScriptedStorage {
    // Define reading - Purpose: Record and answer
    fn storage_adapter_read_bytes(&self, location: &str, maximum: u64) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: With the limit that was passed
        self.calls.borrow_mut().push(format!("read {location} {maximum}"));
        // Answer from the script - Purpose: Unknown locations cannot be read
        self.readable.iter().find(|(name, _)| *name == location).map(|(_, text)| text.as_bytes().to_vec()).ok_or_else(|| error_model_unreadable("scripted failure"))
    }
    // Define writing - Purpose: Record only
    fn storage_adapter_write_atomically(&self, location: &str, _bytes: &[u8]) -> Outcome<()> {
        // Record the call - Purpose: Tests check that it did or did not happen
        self.calls.borrow_mut().push(format!("write {location}"));
        // Succeed - Purpose: Nothing is stored
        Ok(())
    }
}

// Define the constant BUILD - Purpose: The build command used by every case
const BUILD: [&str; 9] = ["build", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_37", "--output", "receipt.json"];

// Mark the test - Purpose: The build conversation
#[test]
// Define the test - Purpose: Rule first, then trials, then one write
fn build_reads_then_writes_once() {
    // Script both inputs - Purpose: A normal run
    let storage = ScriptedStorage { readable: vec![("rule.json", RULE), ("trials.csv", TRIALS)], calls: RefCell::default() };
    // Run the build - Purpose: A failed check still writes
    assert_eq!(common_run(&storage, &BUILD).0, 1);
    // Expect the calls - Purpose: With the default limit
    assert_eq!(*storage.calls.borrow(), ["read rule.json 268435456", "read trials.csv 268435456", "write receipt.json"]);
}

// Mark the test - Purpose: No receipt after a read error
#[test]
// Define the test - Purpose: Nothing is written
fn read_error_writes_nothing() {
    // Script only the rule - Purpose: The trials cannot be read
    let storage = ScriptedStorage { readable: vec![("rule.json", RULE)], calls: RefCell::default() };
    // Expect exit three - Purpose: Unreadable input
    assert_eq!(common_run(&storage, &BUILD).0, 3);
    // Expect no write - Purpose: No partial evidence
    assert!(!storage.calls.borrow().iter().any(|call| call.starts_with("write")));
}

// Mark the test - Purpose: No receipt after a schema error
#[test]
// Define the test - Purpose: Nothing is written
fn schema_error_writes_nothing() {
    // Script a broken rule - Purpose: Not JSON
    let storage = ScriptedStorage { readable: vec![("rule.json", "{"), ("trials.csv", TRIALS)], calls: RefCell::default() };
    // Expect exit two - Purpose: Schema error
    assert_eq!(common_run(&storage, &BUILD).0, 2);
    // Expect only the rule read - Purpose: Stop at the first problem
    assert_eq!(storage.calls.borrow().len(), 1);
}

// Mark the test - Purpose: The files check writes nothing
#[test]
// Define the test - Purpose: A report goes to standard output unless an output is named
fn check_writes_only_when_asked() {
    // Script both inputs - Purpose: A normal run
    let storage = ScriptedStorage { readable: vec![("rule.json", RULE), ("trials.csv", TRIALS)], calls: RefCell::default() };
    // Check without an output - Purpose: Printed
    let printed = common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52"]).1;
    // Expect a report and no write - Purpose: Standard output only
    assert!(printed.contains("\"verdict\": \"valid\"") && storage.calls.borrow().len() == 2);
    // Check with an output - Purpose: Written
    let quiet = common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52", "--output", "report.json"]).1;
    // Expect one write and nothing printed - Purpose: The report went to the location
    assert!(quiet.is_empty() && storage.calls.borrow().last().unwrap() == "write report.json");
}

// Mark the test - Purpose: The log line
#[test]
// Define the test - Purpose: One JSON line without trial values
fn one_log_line_without_values() {
    // Run a check - Purpose: With a finding
    let errors = common_run(&common_storage(TRIALS, RULE), &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_37"]).2;
    // Parse the line - Purpose: It is JSON
    let line: serde_json::Value = serde_json::from_str(errors.trim()).unwrap();
    // Expect the members - Purpose: The documented log
    assert!(line["command"] == "check" && line["exit_code"] == 1 && line["trial_count"] == 4 && line["finding_codes"][0] == "better_trial_exists" && !errors.contains("0.914"));
}

// Mark the test - Purpose: A failed run is logged too
#[test]
// Define the test - Purpose: The message comes first and the log line last
fn failed_run_is_logged() {
    // Run against a missing file - Purpose: Exit three
    let errors = common_run(&common_storage(TRIALS, RULE), &["check", "--receipt", "absent.json"]).2;
    // Parse the last line - Purpose: It is the log line
    let line: serde_json::Value = serde_json::from_str(errors.lines().last().unwrap()).unwrap();
    // Expect the members - Purpose: No verdict was reached
    assert!(line["command"] == "check" && line["exit_code"] == 3 && line["verdict"].is_null() && errors.lines().count() == 2);
}
