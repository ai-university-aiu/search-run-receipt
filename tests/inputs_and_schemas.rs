// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the storage trait - Purpose: Write more input files
use search_run_receipt::storage_adapter::{LocalStorage, StorageAdapter};

// Define a function called exit_of with trials and rule - Purpose: Run a check and keep the code and message
fn exit_of(trials: &str, rule: &str) -> (i32, String) {
    // Run the check - Purpose: trial_52 is the right winner
    let (code, _, errors) = common_run(&common_storage(trials, rule), &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52"]);
    // Return the code and the message - Purpose: Tests look at both
    (code, errors)
}

// Mark the test - Purpose: acceptance_ambiguity_refused and the missing tie-break
#[test]
// Define the test - Purpose: Every ambiguous input is exit code two and names the problem
fn ambiguous_inputs_are_refused() {
    // List the bad rules with the word each message must hold - Purpose: One table for many cases
    let rules = [
        // A repeated key - Purpose: Two metrics
        (RULE.replacen("\"direction\":\"maximize\"", "\"direction\":\"maximize\",\"direction\":\"minimize\"", 1), "repeated key"),
        // A missing tie-break - Purpose: acceptance_missing_tie_break_refused
        (RULE.replace("\"tie_break\":[{\"column\":\"size_megabytes\",\"direction\":\"minimize\"}],", ""), "tie-break"),
        // An empty tie-break - Purpose: The same rule
        (RULE.replace("[{\"column\":\"size_megabytes\",\"direction\":\"minimize\"}]", "[]"), "tie-break"),
        // An unknown field - Purpose: A misspelling must not be ignored
        (RULE.replace("declared_trial_count", "declared_trial_cuont"), "declared_trial_cuont"),
        // An absent column - Purpose: Named
        (RULE.replace("\"accuracy\"", "\"precision\""), "precision"),
        // An unknown operator - Purpose: Named
        (RULE.replace("less_than_or_equal", "at_most"), "at_most"),
        // A bad data hash - Purpose: The form is fixed
        (RULE.replace("\"declared_trial_count\":4", "\"data_hash\":\"abc\""), "data_hash"),
    ];
    // Loop block: for each rule, run it - Purpose: All are refused
    for (rule, word) in rules {
        // Run the check - Purpose: Collect the outcome
        let (code, message) = exit_of(TRIALS, &rule);
        // Expect the refusal - Purpose: Exit two naming the problem
        assert!(code == 2 && message.contains(word), "{rule}: {code} {message}");
    }
    // List the bad exports - Purpose: Table problems
    let exports = [
        // A repeated column name - Purpose: Ambiguous
        (TRIALS.replace("size_megabytes,learning_rate", "accuracy,learning_rate"), "repeated column"),
        // A repeated trial identifier - Purpose: Ambiguous
        (TRIALS.replace("trial_12", "trial_37"), "repeated trial identifier"),
        // A short row - Purpose: Cells would shift
        (TRIALS.replace("0.902,41,0.01", "0.902,41"), "fields"),
        // An open quote - Purpose: Broken text
        (TRIALS.replace("trial_12,", "\"trial_12,"), "quote"),
        // Text where a number is needed - Purpose: No guessing
        (TRIALS.replace("0.902", "high"), "accuracy"),
    ];
    // Loop block: for each export, run it - Purpose: All are refused
    for (trials, word) in exports {
        // Run the check - Purpose: Collect the outcome
        let (code, message) = exit_of(&trials, RULE);
        // Expect the refusal - Purpose: Exit two naming the problem
        assert!(code == 2 && message.contains(word), "{trials}: {code} {message}");
    }
}

// Mark the test - Purpose: acceptance_formats_agree
#[test]
// Define the test - Purpose: CSV and JSON give the same trials and verdict
fn formats_agree() {
    // Write the same trials as JSON - Purpose: Numbers and text mixed, with a quoted comma column
    let json = r#"{"trials":[{"trial_identifier":"trial_12","status":"complete","accuracy":0.902,"size_megabytes":41,"learning_rate":0.01},{"trial_identifier":"trial_37","status":"complete","accuracy":"0.914","size_megabytes":48,"learning_rate":3e-3},{"trial_identifier":"trial_44","status":"complete","accuracy":0.951,"size_megabytes":77,"learning_rate":0.001},{"trial_identifier":"trial_52","status":"complete","accuracy":0.9210,"size_megabytes":46,"learning_rate":0.002}]}"#;
    // Build from CSV - Purpose: The first form
    let (storage, from_csv) = common_receipt(TRIALS, RULE, "trial_52");
    // Store the JSON - Purpose: The second form
    storage.storage_adapter_write_atomically("trials.json", json.as_bytes()).unwrap();
    // Build from JSON - Purpose: Same rule
    assert_eq!(common_run(&storage, &["build", "--trials", "trials.json", "--rule", "rule.json", "--declared_winner", "trial_52", "--output", "other.json"]).0, 0);
    // Read it - Purpose: Compare
    let from_json: serde_json::Value = serde_json::from_slice(&storage.files.borrow()["other.json"]).unwrap();
    // Expect equal trials, findings and verdict - Purpose: Only the source hash and seal differ
    assert!(["trials", "verdict", "findings", "warnings", "computed_winner"].iter().all(|key| from_csv[*key] == from_json[*key]));
    // Refuse a repeated key in the export - Purpose: Strict JSON
    storage.storage_adapter_write_atomically("trials.json", json.replacen("\"status\"", "\"status\":\"failed\",\"status\"", 1).as_bytes()).unwrap();
    // Expect exit two - Purpose: Named refusal
    assert_eq!(common_run(&storage, &["check", "--trials", "trials.json", "--rule", "rule.json", "--declared_winner", "trial_52"]).0, 2);
}

// Mark the test - Purpose: The declared winner sources
#[test]
// Define the test - Purpose: Neither or a disagreement is exit two
fn declared_winner_sources() {
    // Prepare a rule that names a winner - Purpose: The second source
    let storage = common_storage(TRIALS, &RULE.replace("\"rule_version\":\"1\"", "\"rule_version\":\"1\",\"declared_winner\":\"trial_52\""));
    // Use the rule winner - Purpose: Success
    assert_eq!(common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json"]).0, 0);
    // Disagree - Purpose: Exit two
    assert_eq!(common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_37"]).0, 2);
    // Give neither - Purpose: Exit two
    assert_eq!(common_run(&common_storage(TRIALS, RULE), &["check", "--trials", "trials.csv", "--rule", "rule.json"]).0, 2);
}

// Mark the test - Purpose: Exit codes for usage, reading, limits and writing
#[test]
// Define the test - Purpose: Each error class has its code
fn usage_and_reading_errors() {
    // Prepare the store - Purpose: Good inputs
    let storage = common_storage(TRIALS, RULE);
    // Name an unknown command and option, a repeated option and a missing value - Purpose: All exit two
    for arguments in [&["run"][..], &["check", "--colour", "x"], &["check", "--rule", "a", "--rule", "b"], &["check", "--trials"], &[], &["check", "--receipt", "r", "--trials", "t"]] {
        // Expect exit two - Purpose: A configuration error
        assert_eq!(common_run(&storage, arguments).0, 2, "{arguments:?}");
    }
    // Name a missing file - Purpose: Exit three
    assert_eq!(common_run(&storage, &["check", "--receipt", "absent.json"]).0, 3);
    // Set a tiny limit - Purpose: Oversized inputs are exit three
    storage.storage_adapter_write_atomically("settings.json", br#"{"maximum_file_bytes":10}"#).unwrap();
    // Expect exit three - Purpose: The limit applies
    assert_eq!(common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52", "--configuration", "settings.json"]).0, 3);
    // Set a tiny trial limit - Purpose: Too many trials is exit three
    storage.storage_adapter_write_atomically("settings.json", br#"{"maximum_trial_count":2}"#).unwrap();
    // Expect exit three - Purpose: The limit applies
    assert_eq!(common_run(&storage, &["check", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52", "--configuration", "settings.json"]).0, 3);
    // Refuse overwriting an input - Purpose: The evidence must survive
    assert_eq!(common_run(&storage, &["build", "--trials", "trials.csv", "--rule", "rule.json", "--declared_winner", "trial_52", "--output", "trials.csv"]).0, 2);
    // Write into a missing folder - Purpose: Unwritable output is exit three
    let folder = std::env::temp_dir().join(format!("search_run_receipt_absent_{}", std::process::id()));
    // Name the target - Purpose: Below a folder that does not exist
    let target = folder.join("receipt.json");
    // Expect exit three - Purpose: The local adapter reports it
    assert!(LocalStorage.storage_adapter_write_atomically(target.to_str().unwrap(), b"x").is_err_and(|error| search_run_receipt::error_model::error_model_exit_code(&error) == 3));
}

// Define a function called schema_check with a schema file and a document - Purpose: Validate one document
fn schema_check(name: &str, document: &serde_json::Value) {
    // Read the schema - Purpose: The published file
    let schema: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{}/schemas/{name}.schema.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    // Build the validator - Purpose: The schema itself must be sound
    let validator = jsonschema::validator_for(&schema).unwrap();
    // List the problems - Purpose: Show them on failure
    let problems: Vec<String> = validator.iter_errors(document).map(|error| format!("{} at {}", error, error.instance_path())).collect();
    // Expect none - Purpose: The document passes
    assert!(problems.is_empty(), "{name}: {problems:?}");
}

// Mark the test - Purpose: acceptance_schema_validation
#[test]
// Define the test - Purpose: Every written and read document passes its schema
fn documents_pass_their_schemas() {
    // Add every optional member - Purpose: The widest receipt
    let rule = RULE.replace("\"rule_version\":\"1\"", r#""rule_version":"1","data_hash":"sha256:0000000000000000000000000000000000000000000000000000000000000000","search_space":{"learning_rate":["0.001","0.002"]},"tuning_ladder":[{"rung_name":"only","trial_identifiers":["trial_52"],"gate":{"column":"accuracy","operator":"greater_than","value":"0.9"}}]"#);
    // Check the rule - Purpose: rule_file
    schema_check("rule_file", &serde_json::from_str(&rule).unwrap());
    // Build both kinds of receipt - Purpose: Failing and passing
    for winner in ["trial_37", "trial_52"] {
        // Build it - Purpose: The command under test
        let (storage, receipt) = common_receipt(TRIALS, &rule, winner);
        // Check the receipt - Purpose: receipt
        schema_check("receipt", &receipt);
        // Check the report - Purpose: report
        schema_check("report", &serde_json::from_str(&common_run(&storage, &["check", "--receipt", "receipt.json"]).1).unwrap());
    }
    // Check the other two schemas - Purpose: trial_export and configuration_file
    schema_check("trial_export", &serde_json::json!([{"trial_identifier":"a","status":"complete","accuracy":1}]));
    // Check the settings - Purpose: configuration_file
    schema_check("configuration_file", &serde_json::json!({"maximum_file_bytes":10,"maximum_trial_count":10}));
}
