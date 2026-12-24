// Import the canonical writer - Purpose: Identical bytes everywhere
use crate::canonical_json::canonical_json_pretty;
// Import the error helper - Purpose: A closed output is unwritable
use crate::error_model::{error_model_unreadable, Outcome};
// Import the version and results - Purpose: Report members
use crate::receipt::{Rechecked, TOOL_VERSION};
// Import the storage trait - Purpose: Writing to a location
use crate::storage_adapter::StorageAdapter;
// Import the value type - Purpose: Documents
use serde_json::{json, Value};

// Define the function report_writer_report - Purpose: Build the report of a check
pub fn report_writer_report(mode: &str, checked: &Rechecked) -> Value {
    // Take the judgement - Purpose: Its parts are report members
    let judgement = &checked.judgement;
    // Return the report - Purpose: The documented members
    json!({"report_version": "1", "tool_version": TOOL_VERSION, "mode": mode, "verdict": judgement.verdict, "trial_count": checked.trial_count, "declared_winner": checked.declared_winner, "computed_winner": judgement.computed_winner, "findings": judgement.findings, "warnings": judgement.warnings, "set_aside": judgement.set_aside})
}

// Define the function report_writer_write - Purpose: Write a document to a location or to the screen
pub fn report_writer_write(storage: &dyn StorageAdapter, location: Option<&str>, screen: &mut dyn std::io::Write, document: &Value) -> Outcome<()> {
    // Write the text once - Purpose: The same bytes for both targets
    let text = canonical_json_pretty(document);
    // Choose the target - Purpose: A named location wins
    match location {
        // Arm for a location - Purpose: Complete or not at all
        Some(target) => storage.storage_adapter_write_atomically(target, text.as_bytes()),
        // Arm for the screen - Purpose: Standard output
        None => screen.write_all(text.as_bytes()).and_then(|_| screen.flush()).map_err(|error| error_model_unreadable(format!("cannot write to standard output: {error}"))),
    }
}
