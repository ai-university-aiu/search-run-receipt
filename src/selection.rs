// Import the error type - Purpose: The ladder can refuse its input
use crate::error_model::Outcome;
// Import the number reader - Purpose: Equality of numbers
use crate::exact_decimal::exact_decimal_parse;
// Import the ladder check - Purpose: Tuning rounds
use crate::ladder::ladder_check;
// Import the rule types - Purpose: Judging follows the rule
use crate::rule_reader::{Constraint, Direction, Operator, Rule};
// Import the search space check - Purpose: Parameter warnings
use crate::search_space::search_space_check;
// Import the trial types - Purpose: What is judged
use crate::trial_reader::{trial_reader_number, Trial, Trials};
// Import the serializing traits - Purpose: Notes are written into reports
use serde::{Deserialize, Serialize};
// Import the value type - Purpose: Stated constraint values
use serde_json::Value;
// Import the ordering type - Purpose: Better, worse or tied
use std::cmp::Ordering;

// Derive the usual traits - Purpose: Sorted, compared and written
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
// Define the structure Note - Purpose: One finding or warning
pub struct Note {
    // Field holding the code - Purpose: A stable name for the reason
    pub code: String,
    // Field holding the trial - Purpose: Absent when no single trial is meant
    pub trial_identifier: Option<String>,
    // Field holding the explanation - Purpose: Every verdict is explained
    pub detail: String,
}

// Derive the usual traits - Purpose: Compared and written
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
// Define the structure SetAside - Purpose: A trial that may not win and why
pub struct SetAside { pub trial_identifier: String, pub reasons: Vec<String> }

// Derive the usual traits - Purpose: Compared with a stored judgement
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
// Define the structure Judgement - Purpose: Everything the selection concluded
pub struct Judgement {
    // Field holding the verdict - Purpose: valid or inconsistent
    pub verdict: String,
    // Field holding the recomputed winner - Purpose: Nothing when tied or empty
    pub computed_winner: Option<String>,
    // Field holding the findings - Purpose: They fail the check
    pub findings: Vec<Note>,
    // Field holding the warnings - Purpose: They are reported only
    pub warnings: Vec<Note>,
    // Field holding the trials set aside - Purpose: Nothing is skipped silently
    pub set_aside: Vec<SetAside>,
}

// Define the function selection_note - Purpose: Build one finding or warning
pub fn selection_note(code: &str, trial: Option<&str>, detail: impl Into<String>) -> Note {
    // Return the note - Purpose: Owned text
    Note { code: code.to_string(), trial_identifier: trial.map(str::to_string), detail: detail.into() }
}

// Define the function selection_equal - Purpose: Compare a cell with a stated value
pub fn selection_equal(cell: &str, stated: &Value) -> bool {
    // Read the stated text - Purpose: Values are normalized text
    let stated = stated.as_str().unwrap_or_default();
    // Compare as numbers when both are numbers, otherwise as text - Purpose: 1.0 equals 1
    match (exact_decimal_parse(cell), exact_decimal_parse(stated)) { (Some(left), Some(right)) => left == right, _ => cell == stated }
}

// Define the function selection_constraint_holds - Purpose: Test one constraint, giving nothing when the value is unusable
pub fn selection_constraint_holds(trial: &Trial, constraint: &Constraint) -> Option<bool> {
    // Read the cell - Purpose: An absent or empty cell is unusable
    let cell = trial.values.get(&constraint.column)?;
    // Choose by operator - Purpose: Text equality or numeric order
    let held = match constraint.operator {
        // Arm for equality - Purpose: Exact match
        Operator::Equal => selection_equal(cell.as_deref()?, &constraint.value),
        // Arm for inequality - Purpose: No match
        Operator::NotEqual => !selection_equal(cell.as_deref()?, &constraint.value),
        // Arm for membership - Purpose: Match any item
        Operator::OneOf => { let text = cell.as_deref()?; constraint.value.as_array()?.iter().any(|item| selection_equal(text, item)) }
        // Arm for ordering - Purpose: Compare exact decimals
        operator => {
            // Order the two numbers - Purpose: Both were checked to be numbers
            let order = trial_reader_number(cell)?.cmp(&exact_decimal_parse(constraint.value.as_str()?)?);
            // Test the order - Purpose: Match the operator
            match operator { Operator::LessThan => order.is_lt(), Operator::LessThanOrEqual => order.is_le(), Operator::GreaterThan => order.is_gt(), _ => order.is_ge() }
        }
    };
    // Return the result - Purpose: True or false
    Some(held)
}

// Define the function selection_describe - Purpose: Write a constraint in words
pub fn selection_describe(constraint: &Constraint) -> String {
    // Return column, operator and value - Purpose: Name the broken rule part
    format!("{} {} {}", constraint.column, serde_json::to_string(&constraint.operator).unwrap_or_default().trim_matches('"'), constraint.value.as_str().map(str::to_string).unwrap_or_else(|| constraint.value.to_string()))
}

// Define the function selection_reasons - Purpose: Why a trial may not win
pub fn selection_reasons(trial: &Trial, rule: &Rule) -> Vec<String> {
    // Create the list - Purpose: Collect every reason
    let mut reasons = Vec::new();
    // Check the status - Purpose: Only eligible statuses
    if !rule.eligible_statuses.contains(&trial.status) { reasons.push("status_not_eligible".to_string()); }
    // Check the allow list - Purpose: When the rule has one
    if rule.eligible_trials.as_ref().is_some_and(|listed| !listed.contains(&trial.trial_identifier)) { reasons.push("trial_not_listed".to_string()); }
    // Check the judged columns - Purpose: Metric and tie-break must be numbers
    for column in std::iter::once(&rule.metric).chain(rule.tie_break.iter().map(|key| &key.column)) {
        // Record an unusable value - Purpose: It cannot be compared
        if trial.values.get(column).and_then(trial_reader_number).is_none() { reasons.push(format!("value_unusable: {column}")); }
    }
    // Check each constraint - Purpose: All must hold
    for constraint in &rule.constraints {
        // Choose by outcome - Purpose: Broken or unusable
        match selection_constraint_holds(trial, constraint) {
            // Arm for a broken constraint - Purpose: Name it
            Some(false) => reasons.push(format!("constraint_violated: {}", selection_describe(constraint))),
            // Arm for an unusable value - Purpose: Name the column
            None => reasons.push(format!("value_unusable: {}", constraint.column)),
            // Arm for a constraint that holds - Purpose: Nothing to record
            Some(true) => {}
        }
    }
    // Drop repeats - Purpose: One column may serve twice
    reasons.sort();
    // Remove equal neighbours - Purpose: Each reason once
    reasons.dedup();
    // Return the reasons - Purpose: Empty means eligible
    reasons
}

// Define the function selection_compare - Purpose: Greater means the first trial is better
pub fn selection_compare(first: &Trial, second: &Trial, rule: &Rule) -> Ordering {
    // List the keys - Purpose: The metric, then the tie-break
    let keys = std::iter::once((&rule.metric, rule.direction)).chain(rule.tie_break.iter().map(|key| (&key.column, key.direction)));
    // Apply each key until one differs - Purpose: The stated order
    keys.fold(Ordering::Equal, |order, (column, direction)| order.then_with(|| {
        // Compare the two numbers - Purpose: Exact decimals
        let found = first.values.get(column).and_then(trial_reader_number).cmp(&second.values.get(column).and_then(trial_reader_number));
        // Reverse when smaller is better - Purpose: Direction of the key
        if direction == Direction::Minimize { found.reverse() } else { found }
    }))
}

// Define the function selection_best - Purpose: All eligible trials that share first place
fn selection_best<'a>(eligible: &[&'a Trial], rule: &Rule) -> Vec<&'a Trial> {
    // Create the list - Purpose: Holds the leaders
    let mut best: Vec<&Trial> = Vec::new();
    // Visit each eligible trial - Purpose: One pass
    for trial in eligible {
        // Compare with the leader - Purpose: Replace, join or ignore
        match best.first().map(|leader| selection_compare(trial, leader, rule)) {
            // Arm for a new leader - Purpose: Start over
            None | Some(Ordering::Greater) => best = vec![trial],
            // Arm for a tie - Purpose: Join the leaders
            Some(Ordering::Equal) => best.push(trial),
            // Arm for a worse trial - Purpose: Ignore it
            Some(Ordering::Less) => {}
        }
    }
    // Return the leaders - Purpose: One means a winner
    best
}

// Define the function selection_declared - Purpose: Findings about the declared winner
fn selection_declared(trials: &Trials, rule: &Rule, declared: &str, best: &[&Trial], findings: &mut Vec<Note>) {
    // Find the declared trial - Purpose: It may be absent
    let Some(trial) = trials.get(declared) else { findings.push(selection_note("declared_winner_not_found", Some(declared), "the declared trial is not in the export")); return; };
    // Find its reasons - Purpose: Empty means eligible
    let reasons = selection_reasons(trial, rule);
    // Report each reason - Purpose: Name what was broken
    for reason in &reasons {
        // Split constraint breaks from other ineligibility - Purpose: The documented codes
        let code = if reason.starts_with("constraint_violated") { "constraint_violated" } else { "ineligible_winner" };
        // Add the finding - Purpose: With the reason
        findings.push(selection_note(code, Some(declared), reason.clone()));
    }
    // Name the better trial - Purpose: Beaten, or standing where another should have won
    if let Some(leader) = best.first() && (!reasons.is_empty() || selection_compare(leader, trial, rule).is_gt()) {
        // Add the finding - Purpose: The reader needs the trial
        findings.push(selection_note("better_trial_exists", Some(&leader.trial_identifier), format!("under the stated rule this trial should have won instead of {declared}")));
    }
}

// Define the function selection_warnings - Purpose: Doubts that do not change the verdict
fn selection_warnings(trials: &Trials, rule: &Rule) -> Vec<Note> {
    // Start with the search space - Purpose: Parameter checks
    let mut warnings = search_space_check(trials, rule);
    // Note a missing data hash - Purpose: The data version is unknown
    if rule.data_hash.is_none() { warnings.push(selection_note("data_hash_missing", None, "no data_hash is stated")); }
    // Compare the declared count - Purpose: Trials may be missing
    if rule.declared_trial_count.is_some_and(|count| count != trials.len() as u64) { warnings.push(selection_note("trial_count_differs", None, format!("the export holds {} trials and the rule declares {}", trials.len(), rule.declared_trial_count.unwrap_or_default()))); }
    // Find the columns that must be usable - Purpose: Judged, constrained and gated
    let gates = rule.tuning_ladder.iter().flatten().map(|rung| &rung.gate);
    // Report unusable values trial by trial - Purpose: Never set aside silently
    for (identifier, trial) in trials {
        // Collect unusable judged and constrained columns - Purpose: From the reasons
        let mut columns: Vec<String> = selection_reasons(trial, rule).iter().filter_map(|reason| reason.strip_prefix("value_unusable: ").map(str::to_string)).collect();
        // Add unusable gate columns - Purpose: Gates read values too
        columns.extend(gates.clone().filter(|gate| selection_constraint_holds(trial, gate).is_none()).map(|gate| gate.column.clone()));
        // Keep each name once - Purpose: A short message
        columns.sort();
        // Remove equal neighbours - Purpose: Each column once
        columns.dedup();
        // Add the warning - Purpose: Name the columns
        if !columns.is_empty() { warnings.push(selection_note("metric_value_unusable", Some(identifier), format!("missing or non-finite value in: {}", columns.join(", ")))); }
    }
    // Return the warnings - Purpose: Sorted by the caller
    warnings
}

// Define the function selection_judge - Purpose: Recheck the declared winner under the rule
pub fn selection_judge(trials: &Trials, rule: &Rule, declared: &str) -> Outcome<Judgement> {
    // Create the collections - Purpose: Eligible and set aside
    let (mut eligible, mut set_aside) = (Vec::new(), Vec::new());
    // Sort trials into the two - Purpose: Every trial is accounted for
    for (identifier, trial) in trials {
        // Find the reasons - Purpose: Empty means eligible
        let reasons = selection_reasons(trial, rule);
        // File the trial - Purpose: One of the two lists
        if reasons.is_empty() { eligible.push(trial); } else { set_aside.push(SetAside { trial_identifier: identifier.clone(), reasons }); }
    }
    // Find the leaders - Purpose: The recomputed result
    let best = selection_best(&eligible, rule);
    // Check the ladder - Purpose: Findings about rounds
    let mut findings = ladder_check(trials, rule)?;
    // Report an empty field - Purpose: Nothing may win
    if best.is_empty() { findings.push(selection_note("no_eligible_trial", None, "no trial may win under the stated rule")); }
    // Report a tie - Purpose: The rule does not choose
    if best.len() > 1 { findings.push(selection_note("unresolved_tie", None, format!("equal after every tie-break: {}", best.iter().map(|trial| trial.trial_identifier.as_str()).collect::<Vec<_>>().join(", ")))); }
    // Check the declared winner - Purpose: The central question
    selection_declared(trials, rule, declared, &best, &mut findings);
    // Collect the warnings - Purpose: Doubts
    let mut warnings = selection_warnings(trials, rule);
    // Sort both lists - Purpose: Deterministic output
    findings.sort();
    // Sort the warnings - Purpose: Deterministic output
    warnings.sort();
    // Name the winner only when single - Purpose: No guessing
    let computed_winner = match best.as_slice() { [only] => Some(only.trial_identifier.clone()), _ => None };
    // State the verdict - Purpose: Any finding fails
    let verdict = if findings.is_empty() { "valid" } else { "inconsistent" }.to_string();
    // Return the judgement - Purpose: Hand it to the receipt
    Ok(Judgement { verdict, computed_winner, findings, warnings, set_aside })
}
