// Import the table reader - Purpose: The comma separated form
use crate::csv_table::csv_table_parse;
// Import the error helper - Purpose: A bad export is a schema error
use crate::error_model::{error_model_schema, Outcome};
// Import the number reader - Purpose: Normalize cells
use crate::exact_decimal::{exact_decimal_parse, exact_decimal_text, ExactDecimal};
// Import the rule types - Purpose: The rule names the columns
use crate::rule_reader::{Operator, Rule};
// Import the strict parser - Purpose: The JSON form
use crate::strict_json::strict_json_parse;
// Import the serializing traits - Purpose: Trials are stored in receipts
use serde::{Deserialize, Serialize};
// Import the value type - Purpose: JSON cells
use serde_json::Value;
// Import the ordered collections - Purpose: Stable order
use std::collections::{BTreeMap, BTreeSet};

// Define the type Cells - Purpose: Column name to text, with nothing for an empty cell
pub type Cells = BTreeMap<String, Option<String>>;
// Define the type Trials - Purpose: Trials by identifier, therefore sorted
pub type Trials = BTreeMap<String, Trial>;

// Derive the usual traits - Purpose: Read, write and copy
#[derive(Clone, Debug, Deserialize, Serialize)]
// Refuse unknown members - Purpose: A receipt trial has exactly these
#[serde(deny_unknown_fields)]
// Define the structure Trial - Purpose: What the tool keeps of one attempt
pub struct Trial {
    // Field holding the identifier - Purpose: Unique in an export
    pub trial_identifier: String,
    // Field holding the status - Purpose: Eligibility
    pub status: String,
    // Field holding the searched settings - Purpose: Search space check
    pub parameters: Cells,
    // Field holding the columns the rule uses - Purpose: Judging
    pub values: Cells,
}

// Define the function trial_reader_cell - Purpose: Give a cell its normal spelling
pub fn trial_reader_cell(text: &str) -> Option<String> {
    // Return nothing for empty text, decimals in normal form and other text as written - Purpose: One rule for both formats
    (!text.is_empty()).then(|| exact_decimal_parse(text).map(|number| exact_decimal_text(&number)).unwrap_or_else(|| text.to_string()))
}

// Define the function trial_reader_is_unusable - Purpose: Recognize missing and non-finite spellings
fn trial_reader_is_unusable(cell: &Option<String>) -> bool {
    // Return true for an empty cell or a known word - Purpose: These set a trial aside with a warning
    cell.as_deref().is_none_or(|text| matches!(text.to_ascii_lowercase().as_str(), "nan" | "+nan" | "-nan" | "inf" | "+inf" | "-inf" | "infinity" | "+infinity" | "-infinity" | "null" | "none"))
}

// Define the function trial_reader_number - Purpose: Read the number in a cell when it holds one
pub fn trial_reader_number(cell: &Option<String>) -> Option<ExactDecimal> {
    // Return the decimal or nothing - Purpose: Unusable cells give nothing
    cell.as_deref().and_then(exact_decimal_parse)
}

// Define the function trial_reader_numeric_columns - Purpose: The columns that must hold numbers
fn trial_reader_numeric_columns(rule: &Rule) -> BTreeSet<&str> {
    // Gather constraints and gates that order values - Purpose: Equality may compare text
    let ordered = rule.constraints.iter().chain(rule.tuning_ladder.iter().flatten().map(|rung| &rung.gate)).filter(|item| !matches!(item.operator, Operator::Equal | Operator::NotEqual | Operator::OneOf)).map(|item| item.column.as_str());
    // Return them with the metric and tie-break - Purpose: One set
    ordered.chain(std::iter::once(rule.metric.as_str())).chain(rule.tie_break.iter().map(|key| key.column.as_str())).collect()
}

// Define the function trial_reader_value_columns - Purpose: Every column the rule reads
fn trial_reader_value_columns(rule: &Rule) -> BTreeSet<&str> {
    // Start with the numeric columns - Purpose: Metric, tie-break and ordering
    let mut columns = trial_reader_numeric_columns(rule);
    // Add the equality columns - Purpose: Constraints and gates
    columns.extend(rule.constraints.iter().chain(rule.tuning_ladder.iter().flatten().map(|rung| &rung.gate)).map(|item| item.column.as_str()));
    // Return the set - Purpose: Stored in the receipt
    columns
}

// Define the function trial_reader_check_numbers - Purpose: Refuse text where a number is needed
pub fn trial_reader_check_numbers(trials: &Trials, rule: &Rule) -> Outcome<()> {
    // Find the numeric columns once - Purpose: Used for every trial
    let columns = trial_reader_numeric_columns(rule);
    // Visit each trial and column - Purpose: No guessing about odd text
    for (identifier, trial) in trials {
        // Check each numeric column - Purpose: Number or unusable
        for column in &columns {
            // Read the cell - Purpose: A receipt may lack it
            let cell = trial.values.get(*column).ok_or_else(|| error_model_schema(format!("trial {identifier} has no column {column}")))?;
            // Refuse other text - Purpose: Name the place
            if !trial_reader_is_unusable(cell) && trial_reader_number(cell).is_none() { return Err(error_model_schema(format!("trial {identifier} has text that is not a number in column {column}"))); }
        }
    }
    // Return success - Purpose: All cells are usable or marked
    Ok(())
}

// Define the function trial_reader_csv_rows - Purpose: Turn a table into rows of named cells
fn trial_reader_csv_rows(text: &str) -> Outcome<(Vec<String>, Vec<Cells>)> {
    // Split the table - Purpose: Strict reading
    let mut lines = csv_table_parse(text)?.into_iter();
    // Take the header - Purpose: An empty file has none
    let header = lines.next().ok_or_else(|| error_model_schema("the trial table has no header row"))?;
    // Refuse repeated column names - Purpose: Ambiguous
    if header.iter().collect::<BTreeSet<_>>().len() != header.len() { return Err(error_model_schema("the trial table has a repeated column name")); }
    // Name the cells of each row - Purpose: A wrong field count would shift values
    let rows = lines.enumerate().map(|(index, line)| if line.len() == header.len() { Ok(header.iter().cloned().zip(line.iter().map(|field| trial_reader_cell(field))).collect()) } else { Err(error_model_schema(format!("data row {} has {} fields where the header has {}", index + 1, line.len(), header.len()))) }).collect::<Outcome<Vec<Cells>>>()?;
    // Return header and rows - Purpose: The header is checked even with no rows
    Ok((header, rows))
}

// Define the function trial_reader_json_row - Purpose: Turn one flat object into named cells
fn trial_reader_json_row(item: &Value) -> Outcome<Cells> {
    // Require an object - Purpose: A row has names
    let object = item.as_object().ok_or_else(|| error_model_schema("each trial in a JSON export must be an object"))?;
    // Read each member - Purpose: Only flat values
    object.iter().map(|(name, value)| match value {
        // Arm for null - Purpose: An empty cell
        Value::Null => Ok((name.clone(), None)),
        // Arm for text - Purpose: Normalize as in a table
        Value::String(text) => Ok((name.clone(), trial_reader_cell(text))),
        // Arm for numbers and booleans - Purpose: Their written spelling
        Value::Number(_) | Value::Bool(_) => Ok((name.clone(), trial_reader_cell(&value.to_string()))),
        // Arm for nesting - Purpose: The user must flatten first
        _ => Err(error_model_schema(format!("the member {name} is nested; trial objects must be flat"))),
    // Gather the cells - Purpose: The first nested member stops the row
    }).collect()
}

// Define the function trial_reader_json_rows - Purpose: Accept a list or an object with a trials list
fn trial_reader_json_rows(bytes: &[u8]) -> Outcome<Vec<Cells>> {
    // Parse strictly - Purpose: Repeated keys are refused
    let document = strict_json_parse(bytes, "the trial export")?;
    // Find the list - Purpose: The two documented shapes
    let list = match &document { Value::Object(map) if map.len() == 1 => map.get("trials"), other => Some(other) }.and_then(Value::as_array);
    // Read every row - Purpose: Or refuse the shape
    list.ok_or_else(|| error_model_schema("a JSON export must be a list, or an object holding only a trials list"))?.iter().map(trial_reader_json_row).collect()
}

// Define the function trial_reader_trial - Purpose: Keep the columns the rule names
fn trial_reader_trial(row: &Cells, rule: &Rule, columns: &BTreeSet<&str>) -> Outcome<Trial> {
    // Read a required column - Purpose: An absent column is named
    let cell = |name: &str| row.get(name).cloned().ok_or_else(|| error_model_schema(format!("a trial row has no column {name}")));
    // Read the identifier - Purpose: It must not be empty
    let trial_identifier = cell(&rule.trial_identifier_column)?.ok_or_else(|| error_model_schema("a trial has an empty identifier"))?;
    // Read the status - Purpose: An empty status is not eligible
    let status = cell(&rule.status_column)?.unwrap_or_default();
    // Read the parameters - Purpose: Every listed column
    let parameters = rule.parameter_columns.iter().map(|name| Ok((name.clone(), cell(name)?))).collect::<Outcome<Cells>>()?;
    // Read the values - Purpose: Every column the rule uses
    let values = columns.iter().map(|name| Ok((name.to_string(), cell(name)?))).collect::<Outcome<Cells>>()?;
    // Return the trial - Purpose: Nothing else is kept
    Ok(Trial { trial_identifier, status, parameters, values })
}

// Define the function trial_reader_collect - Purpose: Index trials and refuse repeated identifiers
pub fn trial_reader_collect(list: impl IntoIterator<Item = Trial>) -> Outcome<Trials> {
    // Create the index - Purpose: Sorted by identifier
    let mut trials = Trials::new();
    // Insert each trial - Purpose: A repeat is ambiguous
    for trial in list {
        // Refuse a repeat - Purpose: Name it
        if trials.contains_key(&trial.trial_identifier) { return Err(error_model_schema(format!("repeated trial identifier {}", trial.trial_identifier))); }
        // Store the trial - Purpose: Under its identifier
        trials.insert(trial.trial_identifier.clone(), trial);
    }
    // Return the index - Purpose: Ready to judge
    Ok(trials)
}

// Define the function trial_reader_parse - Purpose: Read an export whose format the name states
pub fn trial_reader_parse(location: &str, bytes: &[u8], rule: &Rule, maximum_trials: u64) -> Outcome<Trials> {
    // Lower the name - Purpose: Extensions in either case
    let name = location.to_ascii_lowercase();
    // Find the columns once - Purpose: Used for every row
    let columns = trial_reader_value_columns(rule);
    // Read the rows by format - Purpose: The extension decides
    let rows = if name.ends_with(".csv") {
        // Decode the text - Purpose: Tables must be UTF-8
        let (header, rows) = trial_reader_csv_rows(std::str::from_utf8(bytes).map_err(|_| error_model_schema("the trial table is not UTF-8 text"))?)?;
        // Require every named column in the header - Purpose: Even when there are no rows
        for column in columns.iter().copied().chain([rule.trial_identifier_column.as_str(), rule.status_column.as_str()]).chain(rule.parameter_columns.iter().map(String::as_str)) { if !header.iter().any(|found| found == column) { return Err(error_model_schema(format!("the trial table has no column {column}"))); } }
        // Return the rows - Purpose: Continue
        rows
    // Handle the second format - Purpose: A name ending in json
    } else if name.ends_with(".json") {
        // Read the JSON rows - Purpose: The second format
        trial_reader_json_rows(bytes)?
    // Handle every other name - Purpose: No format is guessed
    } else {
        // Refuse other formats - Purpose: No guessing
        return Err(error_model_schema(format!("unsupported trial format: {location} must end in .csv or .json")));
    };
    // Apply the trial limit - Purpose: Bounded work
    if rows.len() as u64 > maximum_trials { return Err(crate::error_model::error_model_unreadable(format!("the export holds more than maximum_trial_count, {maximum_trials}, trials"))); }
    // Build and index the trials - Purpose: Keep only what is judged
    let trials = trial_reader_collect(rows.iter().map(|row| trial_reader_trial(row, rule, &columns)).collect::<Outcome<Vec<_>>>()?)?;
    // Check the numeric columns - Purpose: Fail before judging
    trial_reader_check_numbers(&trials, rule)?;
    // Return the trials - Purpose: Hand them to the selection
    Ok(trials)
}
