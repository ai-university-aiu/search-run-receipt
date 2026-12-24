// Import the error helper - Purpose: A bad ladder is a schema error
use crate::error_model::{error_model_schema, Outcome};
// Import the rule type - Purpose: The stated rounds
use crate::rule_reader::Rule;
// Import the note helpers - Purpose: Findings and gate tests
use crate::selection::{selection_constraint_holds, selection_describe, selection_note, Note};
// Import the trial index - Purpose: The attempts of each round
use crate::trial_reader::Trials;
// Import the ordered set - Purpose: Each trial belongs to one round
use std::collections::BTreeSet;

// Define the function ladder_check - Purpose: No round may run after a gate that did not pass
pub fn ladder_check(trials: &Trials, rule: &Rule) -> Outcome<Vec<Note>> {
    // Create the collections - Purpose: Findings and trials already placed
    let (mut findings, mut seen) = (Vec::new(), BTreeSet::new());
    // Remember the first gate that did not pass - Purpose: The first round is always allowed
    let mut failed: Option<String> = None;
    // Visit each round in order - Purpose: The ladder is a sequence
    for rung in rule.tuning_ladder.iter().flatten() {
        // Place each trial once - Purpose: Unknown or shared trials make the ladder meaningless
        for identifier in &rung.trial_identifiers {
            // Refuse a bad placement - Purpose: Name it
            if !trials.contains_key(identifier) || !seen.insert(identifier) { return Err(error_model_schema(format!("rung {} names trial {identifier}, which is missing from the export or already placed", rung.rung_name))); }
        }
        // Report a round that should not have run - Purpose: The finding
        if let Some(reason) = &failed && !rung.trial_identifiers.is_empty() { findings.push(selection_note("ladder_gate_not_passed", None, format!("rung {} ran although the {reason}", rung.rung_name))); }
        // Test this gate on eligible status trials - Purpose: One passing trial is enough
        let passed = rung.trial_identifiers.iter().filter_map(|identifier| trials.get(identifier)).any(|trial| rule.eligible_statuses.contains(&trial.status) && selection_constraint_holds(trial, &rung.gate) == Some(true));
        // Keep the first failure - Purpose: A failed gate stays failed and explains the verdict
        if !passed && failed.is_none() { failed = Some(format!("gate of rung {} did not pass: {}", rung.rung_name, selection_describe(&rung.gate))); }
    }
    // Return the findings - Purpose: Hand them to the selection
    Ok(findings)
}
