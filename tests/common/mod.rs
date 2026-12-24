// Allow unused helpers - Purpose: Each test file uses only some of them
#![allow(dead_code)]
// Import the command line - Purpose: Run whole commands
use search_run_receipt::command_line::command_line_execute;
// Import the storage pieces - Purpose: Tests keep files in memory
use search_run_receipt::storage_adapter::{MemoryStorage, StorageAdapter};

// Define the constant TRIALS - Purpose: The example export from the Demonstration document
pub const TRIALS: &str = "trial_identifier,status,accuracy,size_megabytes,learning_rate\ntrial_12,complete,0.902,41,0.01\ntrial_37,complete,0.914,48,0.003\ntrial_44,complete,0.951,77,0.001\ntrial_52,complete,0.921,46,0.002\n";

// Define the constant RULE - Purpose: The example rule from the Demonstration document
pub const RULE: &str = r#"{"rule_version":"1","metric":"accuracy","direction":"maximize","tie_break":[{"column":"size_megabytes","direction":"minimize"}],"constraints":[{"column":"size_megabytes","operator":"less_than_or_equal","value":"50"}],"parameter_columns":["learning_rate"],"declared_trial_count":4}"#;

// Define a function called common_storage with trials and rule texts - Purpose: Put both inputs into a fresh memory store
pub fn common_storage(trials: &str, rule: &str) -> MemoryStorage {
    // Create the store - Purpose: No disk is touched
    let storage = MemoryStorage::default();
    // Write the trials - Purpose: The export
    storage.storage_adapter_write_atomically("trials.csv", trials.as_bytes()).unwrap();
    // Write the rule - Purpose: The stated selection rule
    storage.storage_adapter_write_atomically("rule.json", rule.as_bytes()).unwrap();
    // Return the store - Purpose: Hand it to the test
    storage
}

// Define a function called common_run with a store and arguments - Purpose: Run a command and collect its exit code and both streams
pub fn common_run(storage: &dyn StorageAdapter, arguments: &[&str]) -> (i32, String, String) {
    // Build the argument list - Purpose: The program name comes first
    let mut argv = vec!["search_run_receipt".to_string()];
    // Add the arguments - Purpose: As a shell would
    argv.extend(arguments.iter().map(|text| text.to_string()));
    // Create the output buffers - Purpose: Capture both streams
    let (mut output, mut errors) = (Vec::new(), Vec::new());
    // Run the command - Purpose: The same entry the program uses
    let code = command_line_execute(&argv, storage, &mut output, &mut errors);
    // Return the results - Purpose: Tests look at all three
    (code, String::from_utf8(output).unwrap(), String::from_utf8(errors).unwrap())
}

// Define a function called common_check with trials, rule and a winner - Purpose: The shortest route to a report
pub fn common_check(trials: &str, rule: &str, winner: &str) -> (i32, serde_json::Value) {
    // Run the check command - Purpose: Files form
    let (code, output, _) = common_run(&common_storage(trials, rule), &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", winner]);
    // Return the code and the parsed report - Purpose: Null when nothing was printed
    (code, serde_json::from_str(&output).unwrap_or(serde_json::Value::Null))
}

// Define a function called common_codes with a report and a list name - Purpose: Collect the codes of findings or warnings
pub fn common_codes(report: &serde_json::Value, list: &str) -> Vec<String> {
    // Return the codes in order - Purpose: Compare them in one line
    report[list].as_array().map(|items| items.iter().map(|item| item["code"].as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
}

// Define a function called common_receipt with trials, rule and a winner - Purpose: Build a receipt and return the store holding it
pub fn common_receipt(trials: &str, rule: &str, winner: &str) -> (MemoryStorage, serde_json::Value) {
    // Prepare the inputs - Purpose: In memory
    let storage = common_storage(trials, rule);
    // Build the receipt - Purpose: The command under test
    common_run(&storage, &["build", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", winner, "--output", "receipt.json"]);
    // Read it back - Purpose: Tests inspect and edit it
    let receipt = serde_json::from_slice(&storage.files.borrow()["receipt.json"]).unwrap();
    // Return both - Purpose: Hand them to the test
    (storage, receipt)
}
