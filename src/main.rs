// Import the entry point - Purpose: The program only wires the library to the process
use search_run_receipt::command_line::command_line_execute;

// Apply the feature gate below - Purpose: Cloud builds use the cloud adapter
#[cfg(feature = "cloud_storage")]
// Define the function main_run - Purpose: Serve every location form
fn main_run(argv: &[String]) -> i32 {
    // Create the adapter - Purpose: Each platform uses its standard credential search
    match search_run_receipt::cloud_storage::CloudStorage::cloud_storage_new(Box::new(search_run_receipt::cloud_storage::EnvironmentStoreFactory)) {
        // Arm for success - Purpose: Run the command
        Ok(storage) => command_line_execute(argv, &storage, &mut std::io::stdout(), &mut std::io::stderr()),
        // Arm for failure - Purpose: Unreadable input
        Err(error) => { eprintln!("search_run_receipt: {}", error.message); 3 }
    }
}

// Apply the feature gate below - Purpose: The default build is local only
#[cfg(not(feature = "cloud_storage"))]
// Define the function main_run - Purpose: Serve local paths
fn main_run(argv: &[String]) -> i32 {
    // Run with the local adapter - Purpose: No network code
    command_line_execute(argv, &search_run_receipt::storage_adapter::LocalStorage, &mut std::io::stdout(), &mut std::io::stderr())
}

// Define the main function - Purpose: Turn a crash into exit code four
fn main() {
    // Collect the arguments - Purpose: Arguments that are not UTF-8 are replaced and then refused by name
    let argv: Vec<String> = std::env::args_os().map(|text| text.to_string_lossy().into_owned()).collect();
    // Silence the default crash message - Purpose: A short message is printed instead
    std::panic::set_hook(Box::new(|_| {}));
    // Run and catch a crash - Purpose: The documented internal error code
    let code = std::panic::catch_unwind(|| main_run(&argv)).unwrap_or_else(|_| { eprintln!("search_run_receipt: internal error: the program stopped unexpectedly"); 4 });
    // Exit with the code - Purpose: Report to the shell
    std::process::exit(code);
}
