// Import the settings - Purpose: Arguments become settings
use crate::configuration::{configuration_load, Command, Settings};
// Import the error pieces - Purpose: Errors become exit codes
use crate::error_model::{error_model_exit_code, Outcome};
// Import the receipt steps - Purpose: The three kinds of work
use crate::receipt::{receipt_assemble, receipt_check, receipt_read_inputs, Rechecked, TOOL_VERSION};
// Import the writer - Purpose: Reports and receipts
use crate::report_writer::{report_writer_report, report_writer_write};
// Import the judge - Purpose: The central check
use crate::selection::selection_judge;
// Import the storage trait - Purpose: All reading and writing
use crate::storage_adapter::StorageAdapter;
// Import the value macro - Purpose: The log line
use serde_json::json;
// Import the writing trait - Purpose: Screen output
use std::io::Write;

// Name the help text - Purpose: Shown on request
const HELP: &str = "search_run_receipt build --trials FILE --rule FILE [--declared_winner ID] --output FILE [--configuration FILE]\nsearch_run_receipt check --trials FILE --rule FILE [--declared_winner ID] [--output FILE] [--configuration FILE]\nsearch_run_receipt check --receipt FILE [--output FILE] [--configuration FILE]\nexit codes: 0 valid, 1 finding, 2 configuration or schema error, 3 unreadable input or unwritable output, 4 internal error\n";

// Define the structure Ran - Purpose: What the log line reports
struct Ran { verdict: String, trial_count: Option<usize>, finding_codes: Vec<String> }

// Define the function command_line_summary - Purpose: Reduce a result to what may be logged
fn command_line_summary(checked: &Rechecked) -> Ran {
    // Return verdict, count and codes - Purpose: No trial values
    Ran { verdict: checked.judgement.verdict.clone(), trial_count: checked.trial_count, finding_codes: checked.judgement.findings.iter().map(|note| note.code.clone()).collect() }
}

// Define the function command_line_work - Purpose: Do the chosen command
fn command_line_work(settings: &Settings, storage: &dyn StorageAdapter, screen: &mut dyn Write) -> Outcome<Ran> {
    // Handle the receipt check - Purpose: It reads one file
    if settings.command == Command::CheckReceipt {
        // Read and recheck - Purpose: From the receipt alone
        let checked = receipt_check(&storage.storage_adapter_read_bytes(&settings.receipt, settings.maximum_file_bytes)?)?;
        // Write the report - Purpose: To the screen or a location
        report_writer_write(storage, settings.output.as_deref(), screen, &report_writer_report("receipt", &checked))?;
        // Return the summary - Purpose: For the log
        return Ok(command_line_summary(&checked));
    }
    // Read the two inputs - Purpose: Shared by build and check
    let inputs = receipt_read_inputs(settings, storage)?;
    // Judge them - Purpose: The central check
    let judgement = selection_judge(&inputs.trials, &inputs.rule, &inputs.declared_winner)?;
    // Keep what the report and log need - Purpose: One shape for both forms
    let checked = Rechecked { judgement, declared_winner: Some(inputs.declared_winner.clone()), trial_count: Some(inputs.trials.len()) };
    // Choose what to write - Purpose: A receipt or a report
    let document = if settings.command == Command::Build { receipt_assemble(&inputs, &checked.judgement)? } else { report_writer_report("files", &checked) };
    // Write it - Purpose: A failed check is written too
    report_writer_write(storage, settings.output.as_deref(), screen, &document)?;
    // Return the summary - Purpose: For the log
    Ok(command_line_summary(&checked))
}

// Define the function command_line_execute - Purpose: Run one command and return its exit code
pub fn command_line_execute(argv: &[String], storage: &dyn StorageAdapter, screen: &mut dyn Write, errors: &mut dyn Write) -> i32 {
    // Take the arguments after the program name - Purpose: The first is the name
    let arguments = argv.get(1..).unwrap_or_default();
    // Answer help and version requests - Purpose: The usual two
    match arguments.first().map(String::as_str) {
        // Arm for help - Purpose: Print the forms
        Some("--help") => return if screen.write_all(HELP.as_bytes()).is_ok() { 0 } else { 3 },
        // Arm for version - Purpose: Print the version
        Some("--version") => return if writeln!(screen, "search_run_receipt {TOOL_VERSION}").is_ok() { 0 } else { 3 },
        // Arm for work - Purpose: Continue
        _ => {}
    }
    // Load settings and work - Purpose: One error path
    let outcome = configuration_load(arguments, storage).and_then(|settings| command_line_work(&settings, storage, screen));
    // Decide the code and the log members - Purpose: Findings give one
    let (code, ran) = match outcome {
        // Arm for a finished run - Purpose: Zero or one
        Ok(ran) => (i32::from(!ran.finding_codes.is_empty()), Some(ran)),
        // Arm for an error - Purpose: Say what went wrong
        Err(error) => { let _ = writeln!(errors, "search_run_receipt: {}", error.message); (error_model_exit_code(&error), None) }
    };
    // Build the log line - Purpose: Without trial values
    let log = json!({"command": arguments.first().filter(|name| *name == "build" || *name == "check"), "verdict": ran.as_ref().map(|found| &found.verdict), "trial_count": ran.as_ref().and_then(|found| found.trial_count), "finding_codes": ran.as_ref().map(|found| &found.finding_codes), "exit_code": code});
    // Write it - Purpose: One JSON line for each run, after any error message
    let _ = writeln!(errors, "{log}");
    // Return the code - Purpose: For the shell
    code
}
