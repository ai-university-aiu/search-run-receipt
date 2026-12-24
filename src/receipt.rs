// Import the canonical form - Purpose: Hashes and normal values
use crate::canonical_json::{canonical_json_hash, canonical_json_hash_bytes};
// Import the settings - Purpose: Locations and limits
use crate::configuration::Settings;
// Import the error helpers - Purpose: Refusals
use crate::error_model::{error_model_configuration, error_model_internal, error_model_schema, Outcome};
// Import the rule pieces - Purpose: Read the rule file and the stored rule
use crate::rule_reader::{rule_reader_from_value, Rule};
// Import the judge - Purpose: The central check
use crate::selection::{selection_judge, selection_note, Judgement};
// Import the storage trait - Purpose: All reading
use crate::storage_adapter::StorageAdapter;
// Import the strict parser - Purpose: Rule and receipt documents
use crate::strict_json::strict_json_parse;
// Import the trial pieces - Purpose: Read exports and stored trials
use crate::trial_reader::{trial_reader_check_numbers, trial_reader_collect, trial_reader_parse, Trial, Trials};
// Import the value type - Purpose: Documents
use serde_json::{json, Value};

// Name the version of this tool - Purpose: Written into receipts and reports
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
// Hold the published receipt schema - Purpose: The same file users read
const RECEIPT_SCHEMA: &str = include_str!("../schemas/receipt.schema.json");

// Define the structure Inputs - Purpose: Everything read from the trial and rule files
pub struct Inputs {
    // Field holding the trials - Purpose: Sorted by identifier
    pub trials: Trials,
    // Field holding the rule - Purpose: Checked and normalized
    pub rule: Rule,
    // Field holding the declared winner - Purpose: From one of the two sources
    pub declared_winner: String,
    // Field holding the export hash - Purpose: Ties a receipt to its file
    pub trials_source_hash: String,
    // Field holding the rule hash - Purpose: Ties a receipt to its file
    pub rule_source_hash: String,
}

// Define the function receipt_declared_winner - Purpose: Exactly one stated winner
fn receipt_declared_winner(option: Option<&String>, rule: &Rule) -> Outcome<String> {
    // Choose between the two sources - Purpose: Neither or a disagreement stops the run
    match (option, rule.declared_winner.as_ref()) {
        // Arm for disagreement - Purpose: No guessing
        (Some(left), Some(right)) if left != right => Err(error_model_configuration(format!("the command line declares {left} and the rule declares {right}"))),
        // Arm for any one source - Purpose: Use it
        (Some(found), _) | (None, Some(found)) => Ok(found.clone()),
        // Arm for none - Purpose: Nothing to check
        (None, None) => Err(error_model_configuration("no declared winner: give --declared_winner or declared_winner in the rule")),
    }
}

// Define the function receipt_read_inputs - Purpose: Read the rule, then the trials
pub fn receipt_read_inputs(settings: &Settings, storage: &dyn StorageAdapter) -> Outcome<Inputs> {
    // Read the rule bytes - Purpose: The rule names the columns
    let rule_bytes = storage.storage_adapter_read_bytes(&settings.rule, settings.maximum_file_bytes)?;
    // Parse and check the rule - Purpose: Fail before reading trials
    let rule = rule_reader_from_value(strict_json_parse(&rule_bytes, "the rule")?)?;
    // Settle the declared winner - Purpose: From option or rule
    let declared_winner = receipt_declared_winner(settings.declared_winner.as_ref(), &rule)?;
    // Read the trial bytes - Purpose: The export
    let trial_bytes = storage.storage_adapter_read_bytes(&settings.trials, settings.maximum_file_bytes)?;
    // Parse the trials - Purpose: Keep the named columns
    let trials = trial_reader_parse(&settings.trials, &trial_bytes, &rule, settings.maximum_trial_count)?;
    // Return everything - Purpose: Ready to judge
    Ok(Inputs { trials, rule, declared_winner, trials_source_hash: canonical_json_hash_bytes(&trial_bytes), rule_source_hash: canonical_json_hash_bytes(&rule_bytes) })
}

// Define the function receipt_value - Purpose: Turn a record into plain data
fn receipt_value<T: serde::Serialize>(item: &T) -> Outcome<Value> {
    // Convert it - Purpose: A failure would be a fault here
    serde_json::to_value(item).map_err(|error| error_model_internal(error.to_string()))
}

// Define the function receipt_assemble - Purpose: Gather the evidence and seal it
pub fn receipt_assemble(inputs: &Inputs, judgement: &Judgement) -> Outcome<Value> {
    // List the trials in identifier order - Purpose: Row order does not matter
    let trials: Vec<&Trial> = inputs.trials.values().collect();
    // Start from the judgement - Purpose: Verdict, winner, findings, warnings and set aside
    let mut receipt = receipt_value(judgement)?;
    // Add the other members - Purpose: The documented data model
    let members = [("receipt_version", json!("1")), ("tool_version", json!(TOOL_VERSION)), ("data_hash", json!(inputs.rule.data_hash)), ("search_space", receipt_value(&inputs.rule.search_space)?), ("tuning_ladder", receipt_value(&inputs.rule.tuning_ladder)?), ("trials", receipt_value(&trials)?), ("trial_count", json!(trials.len())), ("rule", receipt_value(&inputs.rule)?), ("declared_winner", json!(inputs.declared_winner)), ("trials_source_hash", json!(inputs.trials_source_hash)), ("rule_source_hash", json!(inputs.rule_source_hash))];
    // Insert each member - Purpose: One object
    for (name, value) in members { receipt[name] = value; }
    // Seal the document - Purpose: The hash covers everything above
    receipt["content_hash"] = json!(canonical_json_hash(&receipt));
    // Return the receipt - Purpose: Ready to write
    Ok(receipt)
}

// Define the function receipt_check_schema - Purpose: Refuse a document that is not a receipt
fn receipt_check_schema(receipt: &Value) -> Outcome<()> {
    // Load the published schema - Purpose: It ships inside the program
    let schema: Value = serde_json::from_str(RECEIPT_SCHEMA).map_err(|error| error_model_internal(error.to_string()))?;
    // Build the validator - Purpose: Once per check
    let validator = jsonschema::validator_for(&schema).map_err(|error| error_model_internal(error.to_string()))?;
    // Report the first problem - Purpose: Name where it is
    validator.validate(receipt).map_err(|error| error_model_schema(format!("the receipt does not match its schema at {}", error.instance_path())))
}

// Define the function receipt_restore_rule - Purpose: Rebuild the full rule from a stored receipt
fn receipt_restore_rule(receipt: &Value) -> Outcome<Rule> {
    // Copy the stored rule - Purpose: Add the members kept at the top level
    let mut document = receipt["rule"].clone();
    // Require an object - Purpose: Members are added to it
    if !document.is_object() { return Err(error_model_schema("the receipt rule must be an object")); }
    // Add each top level member - Purpose: Absent ones stay null
    for name in ["data_hash", "search_space", "tuning_ladder", "declared_winner"] { document[name] = receipt[name].clone(); }
    // Read and check it - Purpose: The same checks as a rule file
    rule_reader_from_value(document)
}

// Define the structure Rechecked - Purpose: What checking a stored receipt concluded
pub struct Rechecked {
    // Field holding the judgement - Purpose: Findings include any mismatch
    pub judgement: Judgement,
    // Field holding the declared winner - Purpose: Nothing when unreadable
    pub declared_winner: Option<String>,
    // Field holding the trial count - Purpose: Nothing when unreadable
    pub trial_count: Option<usize>,
}

// Define the function receipt_rejudge - Purpose: Judge the stored evidence again and compare
fn receipt_rejudge(receipt: &Value) -> Outcome<Rechecked> {
    // Require the shape of a receipt - Purpose: Schema first
    receipt_check_schema(receipt)?;
    // Restore the rule - Purpose: As it was judged
    let rule = receipt_restore_rule(receipt)?;
    // Restore the trials - Purpose: Unique identifiers
    let list: Vec<Trial> = serde_json::from_value(receipt["trials"].clone()).map_err(|error| error_model_schema(format!("the receipt trials are not acceptable: {error}")))?;
    // Index them - Purpose: As when built
    let trials = trial_reader_collect(list)?;
    // Check the numbers - Purpose: The same refusal as for an export
    trial_reader_check_numbers(&trials, &rule)?;
    // Read the declared winner - Purpose: The schema requires text
    let declared = receipt["declared_winner"].as_str().unwrap_or_default().to_string();
    // Judge again - Purpose: From the receipt alone
    let mut judgement = selection_judge(&trials, &rule, &declared)?;
    // Build the stored claims as they should read - Purpose: Compare every derived member
    let mut expected = receipt_value(&judgement)?;
    // Add count, trials and rule in normal form - Purpose: A resealed odd spelling is found too
    (expected["trial_count"], expected["trials"], expected["rule"]) = (json!(trials.len()), receipt_value(&trials.values().collect::<Vec<_>>())?, receipt_value(&rule)?);
    // Name the members that differ - Purpose: Explain the mismatch
    let differing: Vec<&str> = expected.as_object().into_iter().flatten().filter(|(name, value)| receipt[name.as_str()] != **value).map(|(name, _)| name.as_str()).collect();
    // Add the finding - Purpose: A matching hash does not prove a true verdict
    if !differing.is_empty() { judgement.findings.push(selection_note("receipt_verdict_mismatch", None, format!("the stored members differ from the recomputed ones: {}", differing.join(", ")))); }
    // Return the result - Purpose: Hand it to the report
    Ok(Rechecked { judgement, declared_winner: Some(declared), trial_count: Some(trials.len()) })
}

// Define the function receipt_check - Purpose: Test the seal, then the verdict
pub fn receipt_check(bytes: &[u8]) -> Outcome<Rechecked> {
    // Parse strictly - Purpose: A repeated key would hide an edit
    let receipt = strict_json_parse(bytes, "the receipt")?;
    // Require a seal - Purpose: Without one it is not a receipt
    let stored = receipt["content_hash"].as_str().filter(|_| receipt["receipt_version"] != Value::Null).ok_or_else(|| error_model_schema("the document is not a receipt: receipt_version and content_hash are required"))?.to_string();
    // Copy without the seal - Purpose: The hash covers the rest
    let mut unsealed = receipt.clone();
    // Remove the seal - Purpose: As when built
    if let Some(map) = unsealed.as_object_mut() { map.remove("content_hash"); }
    // Accept a matching seal - Purpose: Judge, and refuse what cannot be judged
    if canonical_json_hash(&unsealed) == stored { return receipt_rejudge(&receipt); }
    // Judge an edited receipt when possible - Purpose: The edit is reported even when the rest is unreadable
    let mut found = receipt_rejudge(&receipt).unwrap_or_else(|_| Rechecked { judgement: Judgement { verdict: String::new(), computed_winner: None, findings: Vec::new(), warnings: Vec::new(), set_aside: Vec::new() }, declared_winner: None, trial_count: None });
    // Add the mismatch - Purpose: The receipt changed after sealing
    found.judgement.findings.push(selection_note("content_hash_mismatch", None, "the receipt was changed after it was sealed"));
    // Keep the order stable - Purpose: Deterministic output
    found.judgement.findings.sort();
    // Mark it inconsistent - Purpose: Any finding fails
    found.judgement.verdict = "inconsistent".to_string();
    // Return the result - Purpose: Hand it to the report
    Ok(found)
}
