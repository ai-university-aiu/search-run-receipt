// Import the error helpers - Purpose: Usage problems
use crate::error_model::{error_model_configuration, Outcome};
// Import the storage trait - Purpose: Read the settings file
use crate::storage_adapter::StorageAdapter;
// Import the strict parser - Purpose: The settings file is JSON
use crate::strict_json::strict_json_parse;
// Import the map - Purpose: Options by name
use std::collections::BTreeMap;

// Name the default size limit - Purpose: 256 mebibytes
pub const DEFAULT_MAXIMUM_FILE_BYTES: u64 = 268_435_456;
// Name the default trial limit - Purpose: Bounded work
pub const DEFAULT_MAXIMUM_TRIAL_COUNT: u64 = 1_000_000;

// Derive the usual traits - Purpose: Commands are compared
#[derive(Clone, Copy, Debug, PartialEq)]
// Define the enumeration Command - Purpose: The three forms of work
pub enum Command { Build, CheckFiles, CheckReceipt }

// Define the structure Settings - Purpose: Everything one run needs
pub struct Settings {
    // Field holding the command - Purpose: What to do
    pub command: Command,
    // Field holding the export location - Purpose: Empty for a receipt check
    pub trials: String,
    // Field holding the rule location - Purpose: Empty for a receipt check
    pub rule: String,
    // Field holding the receipt location - Purpose: Only for a receipt check
    pub receipt: String,
    // Field holding the output location - Purpose: Required by build
    pub output: Option<String>,
    // Field holding the declared winner option - Purpose: May come from the rule instead
    pub declared_winner: Option<String>,
    // Field holding the size limit - Purpose: Inputs
    pub maximum_file_bytes: u64,
    // Field holding the trial limit - Purpose: Exports
    pub maximum_trial_count: u64,
}

// Define the function configuration_options - Purpose: Read pairs of option name and value
fn configuration_options(arguments: &[String], allowed: &[&str]) -> Outcome<BTreeMap<String, String>> {
    // Create the map - Purpose: One value per option
    let mut options = BTreeMap::new();
    // Read two arguments at a time - Purpose: Every option takes a value
    for pair in arguments.chunks(2) {
        // Require a known option - Purpose: A misspelling must not be ignored
        let name = pair[0].strip_prefix("--").filter(|name| allowed.contains(name)).ok_or_else(|| error_model_configuration(format!("unknown argument {} for this command", pair[0])))?;
        // Require its value - Purpose: An option alone means nothing
        let value = pair.get(1).ok_or_else(|| error_model_configuration(format!("--{name} needs a value")))?;
        // Refuse a repeat - Purpose: Two values are ambiguous
        if options.insert(name.to_string(), value.clone()).is_some() { return Err(error_model_configuration(format!("--{name} is given twice"))); }
    }
    // Return the options - Purpose: Hand them to the caller
    Ok(options)
}

// Define the function configuration_file - Purpose: Apply the optional settings file
fn configuration_file(settings: &mut Settings, location: &str, storage: &dyn StorageAdapter) -> Outcome<()> {
    // Read and parse it - Purpose: With the default limit
    let document = strict_json_parse(&storage.storage_adapter_read_bytes(location, DEFAULT_MAXIMUM_FILE_BYTES)?, "the configuration file")?;
    // Require an object - Purpose: Named settings
    let members = document.as_object().ok_or_else(|| error_model_configuration("the configuration file must hold an object"))?;
    // Apply each setting - Purpose: Unknown names are refused
    for (name, value) in members {
        // Require a whole number - Purpose: Both settings are counts
        let number = value.as_u64().ok_or_else(|| error_model_configuration(format!("the setting {name} must be a whole number")))?;
        // Choose the setting - Purpose: The two documented limits
        match name.as_str() {
            // Arm for the size limit - Purpose: Inputs
            "maximum_file_bytes" => settings.maximum_file_bytes = number,
            // Arm for the trial limit - Purpose: Exports
            "maximum_trial_count" => settings.maximum_trial_count = number,
            // Arm for anything else - Purpose: No silent ignoring
            _ => return Err(error_model_configuration(format!("unknown setting {name}"))),
        }
    }
    // Return success - Purpose: Done
    Ok(())
}

// Define the function configuration_same_place - Purpose: Detect an output that would overwrite an input
fn configuration_same_place(left: &str, right: &str) -> bool {
    // Compare texts, then resolved local paths - Purpose: Different spellings of one file
    left == right || matches!((std::fs::canonicalize(left), std::fs::canonicalize(right)), (Ok(first), Ok(second)) if first == second)
}

// Define the function configuration_load - Purpose: Turn arguments and the settings file into settings
pub fn configuration_load(arguments: &[String], storage: &dyn StorageAdapter) -> Outcome<Settings> {
    // Read the command name - Purpose: It decides the allowed options
    let (name, rest) = arguments.split_first().ok_or_else(|| error_model_configuration("give a command: build or check"))?;
    // List the allowed options - Purpose: Per command
    let allowed: &[&str] = match name.as_str() {
        // Arm for build - Purpose: Inputs, winner and output
        "build" => &["trials", "rule", "declared_winner", "output", "configuration"],
        // Arm for check - Purpose: Either form
        "check" => &["trials", "rule", "declared_winner", "receipt", "output", "configuration"],
        // Arm for anything else - Purpose: Refuse
        _ => return Err(error_model_configuration(format!("unknown command {name}: give build or check"))),
    };
    // Read the options - Purpose: Strictly
    let mut options = configuration_options(rest, allowed)?;
    // Choose the command form - Purpose: A receipt selects the receipt check
    let command = if name == "build" { Command::Build } else if options.contains_key("receipt") { Command::CheckReceipt } else { Command::CheckFiles };
    // Name the required options - Purpose: Per form
    let required: &[&str] = match command { Command::Build => &["trials", "rule", "output"], Command::CheckFiles => &["trials", "rule"], Command::CheckReceipt => &["receipt"] };
    // Require each one - Purpose: Say which is missing
    if let Some(missing) = required.iter().find(|option| !options.contains_key(**option)) { return Err(error_model_configuration(format!("--{missing} is required"))); }
    // Refuse mixing the two check forms - Purpose: One source of evidence
    if command == Command::CheckReceipt && ["trials", "rule", "declared_winner"].iter().any(|option| options.contains_key(*option)) { return Err(error_model_configuration("--receipt cannot be used with --trials, --rule or --declared_winner")); }
    // Take the settings file location - Purpose: Applied after the defaults
    let file = options.remove("configuration");
    // Build the settings - Purpose: Defaults first
    let mut settings = Settings { command, trials: options.remove("trials").unwrap_or_default(), rule: options.remove("rule").unwrap_or_default(), receipt: options.remove("receipt").unwrap_or_default(), output: options.remove("output"), declared_winner: options.remove("declared_winner"), maximum_file_bytes: DEFAULT_MAXIMUM_FILE_BYTES, maximum_trial_count: DEFAULT_MAXIMUM_TRIAL_COUNT };
    // Refuse an output that is an input - Purpose: The evidence must survive
    if let Some(output) = &settings.output && [&settings.trials, &settings.rule, &settings.receipt].into_iter().chain(file.as_ref()).any(|input| !input.is_empty() && configuration_same_place(output, input)) { return Err(error_model_configuration("--output names an input file")); }
    // Apply the settings file - Purpose: When given
    if let Some(location) = file { configuration_file(&mut settings, &location, storage)?; }
    // Return the settings - Purpose: Ready to run
    Ok(settings)
}
