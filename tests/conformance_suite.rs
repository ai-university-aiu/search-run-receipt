// Import the command line - Purpose: Run each case
use search_run_receipt::command_line::command_line_execute;
// Import the local adapter - Purpose: Cases use real files
use search_run_receipt::storage_adapter::LocalStorage;

// Mark the test - Purpose: The shared example suite
#[test]
// Define the test - Purpose: Every case gives its exact bytes and exit code
fn conformance_cases_match_byte_for_byte() {
    // Name the folder - Purpose: Paths in cases are relative to it
    let root = format!("{}/conformance", env!("CARGO_MANIFEST_DIR"));
    // Move there - Purpose: This is the only test in this file
    std::env::set_current_dir(&root).unwrap();
    // Collect the cases - Purpose: Sorted for a stable report
    let mut cases: Vec<_> = std::fs::read_dir("cases").unwrap().map(|entry| entry.unwrap().path()).collect();
    // Sort them - Purpose: Stable order
    cases.sort();
    // Expect the full set - Purpose: A missing folder must not pass
    assert!(cases.len() >= 12);
    // Loop block: for each case, run and compare - Purpose: Bytes and code
    for case in cases {
        // Read the arguments - Purpose: One per line
        let mut argv = vec!["search_run_receipt".to_string()];
        // Add them - Purpose: As a shell would
        argv.extend(std::fs::read_to_string(case.join("arguments.txt")).unwrap().lines().map(str::to_string));
        // Create the buffers - Purpose: Capture the output
        let (mut output, mut errors) = (Vec::new(), Vec::new());
        // Run the case - Purpose: The real entry point
        let code = command_line_execute(&argv, &LocalStorage, &mut output, &mut errors);
        // Compare the code - Purpose: Name the case on failure
        assert_eq!(code.to_string(), std::fs::read_to_string(case.join("expected_exit_code.txt")).unwrap().trim(), "{case:?}");
        // Compare the bytes - Purpose: Identical everywhere
        assert_eq!(String::from_utf8(output).unwrap(), std::fs::read_to_string(case.join("expected_output.txt")).unwrap(), "{case:?}");
    }
}
