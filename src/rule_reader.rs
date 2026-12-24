// Import the error helper - Purpose: A bad rule is a schema error
use crate::error_model::{error_model_schema, Outcome};
// Import the number reader - Purpose: Normalize stated values
use crate::exact_decimal::{exact_decimal_parse, exact_decimal_text};
// Import the serializing traits - Purpose: Rules are read and written back into receipts
use serde::{Deserialize, Serialize};
// Import the value type - Purpose: A stated value may be text, number, boolean or list
use serde_json::Value;
// Import the ordered collections - Purpose: Stable order
use std::collections::{BTreeMap, BTreeSet};

// Derive the usual traits - Purpose: Directions are copied and written
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
// Spell variants as in the file - Purpose: maximize and minimize
#[serde(rename_all = "snake_case")]
// Define the enumeration Direction - Purpose: Which end of a column is better
pub enum Direction { Maximize, Minimize }

// Derive the usual traits - Purpose: Operators are copied and written
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
// Spell variants as in the file - Purpose: Whole words
#[serde(rename_all = "snake_case")]
// Define the enumeration Operator - Purpose: The comparisons a constraint may make
pub enum Operator { LessThan, LessThanOrEqual, GreaterThan, GreaterThanOrEqual, Equal, NotEqual, OneOf }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A misspelling must not be ignored
#[serde(deny_unknown_fields)]
// Define the structure SortKey - Purpose: One tie-break step
pub struct SortKey { pub column: String, pub direction: Direction }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A misspelling must not be ignored
#[serde(deny_unknown_fields)]
// Define the structure Constraint - Purpose: One condition a winner must meet, also used as a ladder gate
pub struct Constraint { pub column: String, pub operator: Operator, pub value: Value }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A misspelling must not be ignored
#[serde(deny_unknown_fields)]
// Define the structure Rung - Purpose: One tuning round and its gate
pub struct Rung { pub rung_name: String, pub trial_identifiers: Vec<String>, pub gate: Constraint }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Accept a list or a range - Purpose: The two documented shapes
#[serde(untagged)]
// Define the enumeration Space - Purpose: The allowed choices of one parameter
pub enum Space { Values(Vec<Value>), Range(Range) }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A misspelling must not be ignored
#[serde(deny_unknown_fields)]
// Define the structure Range - Purpose: An inclusive numeric interval
pub struct Range { pub minimum: Value, pub maximum: Value }

// Define the function rule_reader_default_identifier - Purpose: The documented default column
fn rule_reader_default_identifier() -> String { "trial_identifier".to_string() }
// Define the function rule_reader_default_status - Purpose: The documented default column
fn rule_reader_default_status() -> String { "status".to_string() }
// Define the function rule_reader_default_eligible - Purpose: The documented default statuses
fn rule_reader_default_eligible() -> Vec<String> { vec!["complete".to_string()] }

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A misspelling must not be ignored
#[serde(deny_unknown_fields)]
// Define the structure Rule - Purpose: The stated selection rule
pub struct Rule {
    // Field holding the format version - Purpose: Only the text 1
    pub rule_version: String,
    // Field holding the judged column - Purpose: The metric
    pub metric: String,
    // Field holding the direction - Purpose: Which end is better
    pub direction: Direction,
    // Field holding the tie-break - Purpose: Required, checked after reading
    #[serde(default)]
    // Define the list - Purpose: Applied in order
    pub tie_break: Vec<SortKey>,
    // Field holding the constraints - Purpose: May be empty
    #[serde(default)]
    // Define the list - Purpose: All must hold
    pub constraints: Vec<Constraint>,
    // Field with its default - Purpose: Name the identifier column
    #[serde(default = "rule_reader_default_identifier")]
    // Define the field - Purpose: Column name
    pub trial_identifier_column: String,
    // Field with its default - Purpose: Name the status column
    #[serde(default = "rule_reader_default_status")]
    // Define the field - Purpose: Column name
    pub status_column: String,
    // Field with its default - Purpose: Statuses that may win
    #[serde(default = "rule_reader_default_eligible")]
    // Define the field - Purpose: Status texts
    pub eligible_statuses: Vec<String>,
    // Field left out when absent - Purpose: An optional allow list
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Define the field - Purpose: Identifiers
    pub eligible_trials: Option<Vec<String>>,
    // Field holding the searched settings - Purpose: May be empty
    #[serde(default)]
    // Define the list - Purpose: Column names
    pub parameter_columns: Vec<String>,
    // Field left out when absent - Purpose: The stated number of trials
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Define the field - Purpose: A whole number
    pub declared_trial_count: Option<u64>,
    // Field kept outside the receipt rule - Purpose: The receipt carries it at the top level
    #[serde(default, skip_serializing)]
    // Define the field - Purpose: The declared winner
    pub declared_winner: Option<String>,
    // Field kept outside the receipt rule - Purpose: The receipt carries it at the top level
    #[serde(default, skip_serializing)]
    // Define the field - Purpose: The data version
    pub data_hash: Option<String>,
    // Field kept outside the receipt rule - Purpose: The receipt carries it at the top level
    #[serde(default, skip_serializing)]
    // Define the field - Purpose: Allowed choices per parameter
    pub search_space: Option<BTreeMap<String, Space>>,
    // Field kept outside the receipt rule - Purpose: The receipt carries it at the top level
    #[serde(default, skip_serializing)]
    // Define the field - Purpose: Rounds in order
    pub tuning_ladder: Option<Vec<Rung>>,
}

// Define the function rule_reader_scalar - Purpose: Give each stated value one normal spelling
pub fn rule_reader_scalar(value: &Value) -> Outcome<Value> {
    // Read the text of the value - Purpose: Numbers keep every written digit
    let text = match value {
        // Arm for text - Purpose: As written
        Value::String(text) => text.clone(),
        // Arm for numbers and booleans - Purpose: Their JSON spelling
        Value::Number(_) | Value::Bool(_) => value.to_string(),
        // Arm for the rest - Purpose: Null, lists and objects are not values
        _ => return Err(error_model_schema(format!("the value {value} in the rule must be text, a number or a boolean"))),
    };
    // Return decimals in normal form - Purpose: 0.50 and 0.5 are written alike
    Ok(Value::String(exact_decimal_parse(&text).map(|number| exact_decimal_text(&number)).unwrap_or(text)))
}

// Define the function rule_reader_is_number - Purpose: Test a normalized value
fn rule_reader_is_number(value: &Value) -> bool {
    // Return true for decimal text - Purpose: Ordering needs numbers
    value.as_str().and_then(exact_decimal_parse).is_some()
}

// Define the function rule_reader_constraint - Purpose: Check and normalize one constraint or gate
fn rule_reader_constraint(constraint: &mut Constraint) -> Outcome<()> {
    // Treat a list value - Purpose: Only one_of takes a list
    if constraint.operator == Operator::OneOf {
        // Require a filled list - Purpose: An empty list allows nothing by accident
        let items = constraint.value.as_array().filter(|items| !items.is_empty()).ok_or_else(|| error_model_schema(format!("one_of on {} needs a non-empty list", constraint.column)))?;
        // Normalize every item - Purpose: Same spelling as trial values
        constraint.value = Value::Array(items.iter().map(rule_reader_scalar).collect::<Outcome<_>>()?);
        // Return success - Purpose: Done
        return Ok(());
    }
    // Normalize the single value - Purpose: Same spelling as trial values
    constraint.value = rule_reader_scalar(&constraint.value)?;
    // Require a number for ordering - Purpose: Text has no stated order
    if !matches!(constraint.operator, Operator::Equal | Operator::NotEqual) && !rule_reader_is_number(&constraint.value) { return Err(error_model_schema(format!("the ordering operator on {} needs a number, not {}", constraint.column, constraint.value))); }
    // Return success - Purpose: Done
    Ok(())
}

// Define the function rule_reader_space - Purpose: Normalize the stated search space
fn rule_reader_space(rule: &mut Rule) -> Outcome<()> {
    // Visit each parameter - Purpose: Check names and values
    for (name, space) in rule.search_space.iter_mut().flatten() {
        // Require a listed parameter column - Purpose: An unchecked entry would be skipped silently
        if !rule.parameter_columns.contains(name) { return Err(error_model_schema(format!("search_space names {name}, which is not in parameter_columns"))); }
        // Normalize by shape - Purpose: List or range
        match space {
            // Arm for a list - Purpose: Every item
            Space::Values(items) => *items = items.iter().map(rule_reader_scalar).collect::<Outcome<_>>()?,
            // Arm for a range - Purpose: Both ends must be numbers
            Space::Range(range) => {
                // Normalize the ends - Purpose: Same spelling as trial values
                (range.minimum, range.maximum) = (rule_reader_scalar(&range.minimum)?, rule_reader_scalar(&range.maximum)?);
                // Require numbers - Purpose: A range of text means nothing
                if !rule_reader_is_number(&range.minimum) || !rule_reader_is_number(&range.maximum) { return Err(error_model_schema(format!("the range of {name} needs numbers"))); }
            }
        }
    }
    // Return success - Purpose: Done
    Ok(())
}

// Define the function rule_reader_distinct - Purpose: Test for repeated names
fn rule_reader_distinct<'a>(names: impl Iterator<Item = &'a String>) -> bool {
    // Create the set - Purpose: Remember names
    let mut seen = BTreeSet::new();
    // Return true when every name is new and not empty - Purpose: One test for several lists
    names.into_iter().all(|name| !name.is_empty() && seen.insert(name))
}

// Define the function rule_reader_validate - Purpose: Check what the shape alone cannot and normalize values
pub fn rule_reader_validate(rule: &mut Rule) -> Outcome<()> {
    // Require the known version - Purpose: No guessing about newer files
    if rule.rule_version != "1" { return Err(error_model_schema("rule_version must be the text 1")); }
    // Require a tie-break - Purpose: Row order is not a stated rule
    if rule.tie_break.is_empty() { return Err(error_model_schema("a tie-break must be stated: tie_break must list at least one column and direction")); }
    // Require column names - Purpose: An empty name matches nothing
    if [&rule.metric, &rule.trial_identifier_column, &rule.status_column].iter().any(|name| name.is_empty()) || rule.tie_break.iter().any(|key| key.column.is_empty()) { return Err(error_model_schema("column names in the rule must not be empty")); }
    // Require an eligible status - Purpose: Otherwise nothing could ever win
    if rule.eligible_statuses.is_empty() { return Err(error_model_schema("eligible_statuses must not be empty")); }
    // Require distinct parameter and rung names - Purpose: Repeats are ambiguous
    if !rule_reader_distinct(rule.parameter_columns.iter()) || !rule_reader_distinct(rule.tuning_ladder.iter().flatten().map(|rung| &rung.rung_name)) { return Err(error_model_schema("parameter_columns and rung_name values must be distinct and not empty")); }
    // Check the data hash form - Purpose: The documented form
    if let Some(hash) = &rule.data_hash && !hash.strip_prefix("sha256:").is_some_and(|digits| digits.len() == 64 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())) { return Err(error_model_schema("data_hash must be sha256: followed by sixty-four hexadecimal digits")); }
    // Normalize constraints and gates - Purpose: Same rule for both
    for constraint in rule.constraints.iter_mut().chain(rule.tuning_ladder.iter_mut().flatten().map(|rung| &mut rung.gate)) { rule_reader_constraint(constraint)?; }
    // Normalize the search space - Purpose: Last step
    rule_reader_space(rule)
}

// Define the function rule_reader_from_value - Purpose: Turn a parsed document into a checked rule
pub fn rule_reader_from_value(document: Value) -> Outcome<Rule> {
    // Read the shape - Purpose: Unknown and missing members are named
    let mut rule: Rule = serde_json::from_value(document).map_err(|error| error_model_schema(format!("the rule is not acceptable: {error}")))?;
    // Check the meaning - Purpose: Versions, tie-break and values
    rule_reader_validate(&mut rule)?;
    // Return the rule - Purpose: Ready to use
    Ok(rule)
}
