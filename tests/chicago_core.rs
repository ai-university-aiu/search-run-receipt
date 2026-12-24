// Import the shared helpers - Purpose: Example files and command running
mod common;
// Import the helpers by name - Purpose: Short test bodies
use common::*;
// Import the exact decimal reader - Purpose: Test comparison without rounding
use search_run_receipt::exact_decimal::{exact_decimal_parse, exact_decimal_text};
// Import the storage trait - Purpose: Write edited receipts back
use search_run_receipt::storage_adapter::StorageAdapter;

// Define a function called rule_with with extra members - Purpose: Add members to the example rule
fn rule_with(extra: &str) -> String {
    // Return the rule with the members added - Purpose: One rule for many cases
    format!("{},{extra}}}", RULE.trim_end_matches('}'))
}

// Mark the test - Purpose: acceptance_wrong_winner_named
#[test]
// Define the test - Purpose: The better trial is named
fn wrong_winner_names_the_better_trial() {
    // Run the check - Purpose: trial_37 is not best
    let (code, report) = common_check(TRIALS, RULE, "trial_37");
    // Expect a finding - Purpose: Exit code one
    assert_eq!(code, 1);
    // Expect the finding code - Purpose: A better trial exists
    assert_eq!(common_codes(&report, "findings"), ["better_trial_exists"]);
    // Expect the name - Purpose: trial_52 should have won
    assert_eq!(report["computed_winner"], "trial_52");
    // Expect the finding to name it - Purpose: The reader needs the trial
    assert_eq!(report["findings"][0]["trial_identifier"], "trial_52");
    // Expect the warnings - Purpose: Nothing is skipped silently
    assert_eq!(common_codes(&report, "warnings"), ["data_hash_missing", "search_space_missing"]);
    // Expect the set aside trial - Purpose: trial_44 is too large and is reported
    assert_eq!(report["set_aside"][0]["trial_identifier"], "trial_44");
}

// Mark the test - Purpose: A correct winner passes
#[test]
// Define the test - Purpose: Exit code zero
fn right_winner_passes() {
    // Run the check - Purpose: trial_52 is best
    let (code, report) = common_check(TRIALS, RULE, "trial_52");
    // Expect success - Purpose: No finding
    assert_eq!((code, report["verdict"].as_str()), (0, Some("valid")));
}

// Mark the test - Purpose: Each finding about the declared trial
#[test]
// Define the test - Purpose: Absent, ineligible and over limit winners
fn declared_trial_findings() {
    // Check an absent trial - Purpose: declared_winner_not_found
    assert_eq!(common_codes(&common_check(TRIALS, RULE, "trial_99").1, "findings"), ["declared_winner_not_found"]);
    // Check a too large trial - Purpose: The constraint is named and the better trial too
    assert_eq!(common_codes(&common_check(TRIALS, RULE, "trial_44").1, "findings"), ["better_trial_exists", "constraint_violated"]);
    // Check a failed trial - Purpose: Status decides eligibility
    let trials = TRIALS.replace("trial_37,complete", "trial_37,failed");
    // Expect the finding - Purpose: ineligible_winner
    assert_eq!(common_codes(&common_check(&trials, RULE, "trial_37").1, "findings"), ["better_trial_exists", "ineligible_winner"]);
    // Check the eligible list - Purpose: An unlisted trial may not win
    assert_eq!(common_codes(&common_check(TRIALS, &rule_with(r#""eligible_trials":["trial_12"]"#), "trial_52").1, "findings"), ["better_trial_exists", "ineligible_winner"]);
}

// Mark the test - Purpose: Ties and empty fields
#[test]
// Define the test - Purpose: unresolved_tie and no_eligible_trial
fn ties_and_nothing_eligible() {
    // Make two equal trials - Purpose: Equal on metric and tie-break
    let trials = TRIALS.replace("0.914,48", "0.921,46");
    // Expect the tie even for a tied winner - Purpose: The rule does not choose it
    assert_eq!(common_codes(&common_check(&trials, RULE, "trial_52").1, "findings"), ["unresolved_tie"]);
    // Make every trial failed - Purpose: Nobody may win
    let failed = TRIALS.replace("complete", "failed");
    // Expect both findings - Purpose: No better trial is invented
    assert_eq!(common_codes(&common_check(&failed, RULE, "trial_52").1, "findings"), ["ineligible_winner", "no_eligible_trial"]);
}

// Mark the test - Purpose: Warnings
#[test]
// Define the test - Purpose: Omission, unusable values and the search space
fn warnings_are_reported() {
    // Drop a row - Purpose: acceptance_omission_warned
    let fewer = TRIALS.replace("trial_12,complete,0.902,41,0.01\n", "");
    // Expect the warning with success - Purpose: Warnings keep the exit code
    let (code, report) = common_check(&fewer, RULE, "trial_52");
    // Check both - Purpose: trial_count_differs
    assert!(code == 0 && common_codes(&report, "warnings").contains(&"trial_count_differs".to_string()));
    // Give a not-a-number metric - Purpose: The trial is set aside
    let broken = TRIALS.replace("0.921", "NaN");
    // Expect the warning - Purpose: metric_value_unusable
    assert!(common_codes(&common_check(&broken, RULE, "trial_37").1, "warnings").contains(&"metric_value_unusable".to_string()));
    // Give an empty constrained value - Purpose: It is not skipped silently either
    let empty = TRIALS.replace("0.921,46", "0.921,");
    // Expect the warning - Purpose: Constraint columns count too
    assert!(common_codes(&common_check(&empty, RULE, "trial_37").1, "warnings").contains(&"metric_value_unusable".to_string()));
    // State a search space - Purpose: acceptance_outside_space_warned
    let spaced = rule_with(r#""search_space":{"learning_rate":{"minimum":"0.001","maximum":"0.005"}}"#);
    // Run the check - Purpose: trial_12 used 0.01
    let report = common_check(TRIALS, &spaced, "trial_52").1;
    // Expect the warning to name trial and parameter - Purpose: The reader can find it
    assert!(report["warnings"].as_array().unwrap().iter().any(|item| item["code"] == "parameter_outside_search_space" && item["trial_identifier"] == "trial_12" && item["detail"].as_str().unwrap().contains("learning_rate")));
}

// Mark the test - Purpose: acceptance_ladder_gate
#[test]
// Define the test - Purpose: A round after a failed gate is a finding
fn ladder_gate() {
    // State a ladder with an impossible first gate - Purpose: The second round should not have run
    let ladder = rule_with(r#""tuning_ladder":[{"rung_name":"coarse","trial_identifiers":["trial_12"],"gate":{"column":"accuracy","operator":"greater_than_or_equal","value":"0.99"}},{"rung_name":"fine","trial_identifiers":["trial_52"],"gate":{"column":"accuracy","operator":"greater_than_or_equal","value":"0.9"}}]"#);
    // Expect the finding - Purpose: ladder_gate_not_passed
    assert_eq!(common_codes(&common_check(TRIALS, &ladder, "trial_52").1, "findings"), ["ladder_gate_not_passed"]);
    // Expect the explanation - Purpose: The finding names the round whose gate failed and the gate
    assert!(common_check(TRIALS, &ladder, "trial_52").1["findings"][0]["detail"].as_str().unwrap().contains("gate of rung coarse did not pass: accuracy greater_than_or_equal 0.99"));
    // Lower the gate - Purpose: The near example that does not report
    assert_eq!(common_check(TRIALS, &ladder.replace("0.99", "0.9"), "trial_52").0, 0);
    // Name a missing trial - Purpose: Exit code two
    assert_eq!(common_check(TRIALS, &ladder.replace("\"trial_12\"]", "\"trial_77\"]"), "trial_52").0, 2);
}

// Mark the test - Purpose: acceptance_close_values_ordered
#[test]
// Define the test - Purpose: Twenty decimal places are kept
fn close_values_are_ordered() {
    // Make two values differ far down - Purpose: A floating point number would tie them
    let trials = TRIALS.replace("0.914,48", "0.92100000000000000001,48");
    // Expect trial_37 to win - Purpose: It is larger
    assert_eq!(common_check(&trials, RULE, "trial_37").0, 0);
    // Check equal spellings - Purpose: One normal form
    assert_eq!(exact_decimal_text(&exact_decimal_parse("0.50").unwrap()), exact_decimal_text(&exact_decimal_parse("5e-1").unwrap()));
    // Check ordering across signs and sizes - Purpose: Plain numeric order
    let ordered: Vec<_> = ["-1e5", "-10", "-9.5", "-0.001", "0", "0.001", "1", "9.99", "10", "1e50"].iter().map(|text| exact_decimal_parse(text).unwrap()).collect();
    // Expect each to be smaller than the next - Purpose: Total order
    assert!(ordered.windows(2).all(|pair| pair[0] < pair[1]));
    // Refuse non numbers - Purpose: No guessing
    assert!(["", "nan", "inf", "1.2.3", "0x10", "1_000", " 1", "e5", "."].iter().all(|text| exact_decimal_parse(text).is_none()));
}

// Mark the test - Purpose: acceptance_edits_detected
#[test]
// Define the test - Purpose: Every single field edit is found
fn every_edit_is_detected() {
    // Build a sealed receipt - Purpose: The starting point
    let (storage, receipt) = common_receipt(TRIALS, RULE, "trial_52");
    // Check the untouched receipt - Purpose: It passes
    assert_eq!(common_run(&storage, &["check", "--receipt", "receipt.json"]).0, 0);
    // Collect the edits - Purpose: One per leaf value
    let edits = edited_copies(&receipt);
    // Expect many of them - Purpose: The walk really ran
    assert!(edits.len() > 30);
    // Loop block: for each edited copy, check it - Purpose: None may pass
    for (path, copy) in edits {
        // Write the copy - Purpose: Replace the receipt
        storage.storage_adapter_write_atomically("receipt.json", copy.to_string().as_bytes()).unwrap();
        // Run the check - Purpose: Receipt form
        let (code, output, _) = common_run(&storage, &["check", "--receipt", "receipt.json"]);
        // Expect the mismatch - Purpose: Exit code one with the code
        assert!(path == "/content_hash/removed" || (code == 1 && output.contains("content_hash_mismatch")), "{path}: {code} {output}");
    }
}

// Define a function called edited_copies with a document - Purpose: Make one copy per changed leaf and one per removed member
fn edited_copies(document: &serde_json::Value) -> Vec<(String, serde_json::Value)> {
    // Create the list - Purpose: Collect the copies
    let mut copies = Vec::new();
    // Create the pointer queue - Purpose: Walk every node
    let mut pointers = vec![String::new()];
    // Loop block: while a node is waiting, visit it - Purpose: Depth first
    while let Some(pointer) = pointers.pop() {
        // Read the node - Purpose: Decide what kind it is
        let node = document.pointer(&pointer).unwrap();
        // Conditional block: objects and lists queue their children - Purpose: Leaves are changed
        if let Some(map) = node.as_object() { pointers.extend(map.keys().map(|key| format!("{pointer}/{key}"))); } else if let Some(items) = node.as_array() { pointers.extend((0..items.len()).map(|index| format!("{pointer}/{index}"))); }
        // Skip the root - Purpose: It has no member to change
        if pointer.is_empty() { continue; }
        // Copy the document - Purpose: Change one thing
        let mut copy = document.clone();
        // Change the node - Purpose: A different value of another kind
        *copy.pointer_mut(&pointer).unwrap() = if node.is_string() { serde_json::json!(format!("{}x", node.as_str().unwrap())) } else { serde_json::json!("edited") };
        // Keep the copy - Purpose: One edit
        copies.push((pointer, copy));
    }
    // Add a removed content hash - Purpose: Without it the file is not a receipt
    let mut removed = document.clone();
    // Remove it - Purpose: The special case
    removed.as_object_mut().unwrap().remove("content_hash");
    // Keep it - Purpose: Expected to be a schema error
    copies.push(("/content_hash/removed".to_string(), removed));
    // Return the copies - Purpose: Hand them to the test
    copies
}

// Mark the test - Purpose: A rebuilt receipt with a false verdict
#[test]
// Define the test - Purpose: A matching hash does not hide a wrong verdict
fn resealed_false_verdict_is_found() {
    // Build a failing receipt - Purpose: trial_37 is wrong
    let (storage, mut receipt) = common_receipt(TRIALS, RULE, "trial_37");
    // Claim it is valid - Purpose: Forge the verdict
    receipt["verdict"] = "valid".into();
    // Remove the findings - Purpose: Match the claim
    receipt["findings"] = serde_json::json!([]);
    // Remove the old hash - Purpose: Seal again
    receipt.as_object_mut().unwrap().remove("content_hash");
    // Seal it - Purpose: As a forger would
    receipt["content_hash"] = search_run_receipt::canonical_json::canonical_json_hash(&receipt).into();
    // Write it - Purpose: Replace the receipt
    storage.storage_adapter_write_atomically("receipt.json", receipt.to_string().as_bytes()).unwrap();
    // Run the check - Purpose: The verdict is recomputed
    let (code, output, _) = common_run(&storage, &["check", "--receipt", "receipt.json"]);
    // Expect both findings - Purpose: The truth and the mismatch
    assert!(code == 1 && output.contains("receipt_verdict_mismatch") && output.contains("better_trial_exists") && !output.contains("content_hash_mismatch"));
}
