// Import the number reader - Purpose: Range checks
use crate::exact_decimal::exact_decimal_parse;
// Import the rule types - Purpose: The stated space
use crate::rule_reader::{Rule, Space};
// Import the note helpers - Purpose: Warnings and equality
use crate::selection::{selection_equal, selection_note, Note};
// Import the trial index - Purpose: The settings used
use crate::trial_reader::Trials;

// Define the function search_space_contains - Purpose: Test one setting against its allowed choices
fn search_space_contains(space: &Space, setting: &str) -> bool {
    // Choose by shape - Purpose: List or range
    match space {
        // Arm for a list - Purpose: Any item may match
        Space::Values(items) => items.iter().any(|item| selection_equal(setting, item)),
        // Arm for a range - Purpose: A number between the ends
        Space::Range(range) => {
            // Read an end - Purpose: Ends were checked to be numbers
            let end = |value: &serde_json::Value| value.as_str().and_then(exact_decimal_parse);
            // Test the setting - Purpose: Text is never inside a numeric range
            exact_decimal_parse(setting).is_some_and(|number| end(&range.minimum).is_some_and(|low| low <= number) && end(&range.maximum).is_some_and(|high| number <= high))
        }
    }
}

// Define the function search_space_check - Purpose: Warn about settings outside the stated space
pub fn search_space_check(trials: &Trials, rule: &Rule) -> Vec<Note> {
    // Note a missing space - Purpose: Nothing can be checked
    let Some(space) = &rule.search_space else { return vec![selection_note("search_space_missing", None, "no search_space is stated")]; };
    // Name parameter columns the space leaves out - Purpose: Unchecked settings are not skipped silently
    let mut warnings: Vec<Note> = rule.parameter_columns.iter().filter(|name| !space.contains_key(*name)).map(|name| selection_note("parameter_outside_search_space", None, format!("parameter {name} has no stated choices"))).collect();
    // Visit each trial - Purpose: Every setting
    for (identifier, trial) in trials {
        // Test each used setting - Purpose: An empty cell means the trial did not set it
        for (name, setting) in trial.parameters.iter().filter_map(|(name, cell)| cell.as_ref().map(|setting| (name, setting))) {
            // Warn when outside - Purpose: Name the parameter and value
            if space.get(name).is_some_and(|choices| !search_space_contains(choices, setting)) { warnings.push(selection_note("parameter_outside_search_space", Some(identifier), format!("parameter {name} has the setting {setting}"))); }
        }
    }
    // Return the warnings - Purpose: Sorted by the caller
    warnings
}
