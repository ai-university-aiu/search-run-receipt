// Import the error helpers - Purpose: Refuse unusable addresses
use crate::error_model::{error_model_unreadable, Outcome};

// Derive the usual traits - Purpose: Platforms are compared
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration LocationPlatform - Purpose: Every place a file can live
pub enum LocationPlatform {
    // Variant for local paths - Purpose: The open source path
    Local,
    // Variant for gs addresses - Purpose: Google Cloud Storage
    GoogleCloud,
    // Variant for s3 addresses - Purpose: Amazon Simple Storage Service
    AmazonWebServices,
    // Variant for abfss addresses - Purpose: Azure Blob Storage
    MicrosoftAzure,
}

// Derive the usual traits - Purpose: Parsed addresses are compared in tests
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure ParsedLocation - Purpose: The parts of one address
pub struct ParsedLocation {
    // Field holding the platform - Purpose: Choose the adapter
    pub platform: LocationPlatform,
    // Field holding the container - Purpose: The bucket or blob container, empty for local paths
    pub container: String,
    // Field holding the account - Purpose: The Azure account when the address names it
    pub account: String,
    // Field holding the path - Purpose: The object path, or the whole local path
    pub path: String,
}

// Define the function location_authority - Purpose: Split the part before the first slash into container and account
fn location_authority(authority: &str, platform: LocationPlatform, whole: &str) -> Outcome<(String, String)> {
    // Split an Azure authority at the at sign - Purpose: The documented form is container at account host
    let split = authority.split_once('@').filter(|_| platform == LocationPlatform::MicrosoftAzure);
    // Choose container and account - Purpose: Only the standard Azure host is accepted
    let (container, account) = match split {
        // Arm for the long Azure form - Purpose: Take the account from the host
        Some((name, host)) => (name, host.strip_suffix(".dfs.core.windows.net").filter(|found| !found.is_empty() && !found.contains('.')).ok_or_else(|| error_model_unreadable(format!("the location {whole} must name its account as account.dfs.core.windows.net")))?),
        // Arm for every other form - Purpose: The authority is the container
        None => (authority, ""),
    };
    // Refuse a missing or odd container - Purpose: Never guess, never accept user names or ports
    if container.is_empty() || container.contains(['@', ':', '\\']) { return Err(error_model_unreadable(format!("the location {whole} has no valid container name"))); }
    // Return both - Purpose: Owned text for the result
    Ok((container.to_string(), account.to_string()))
}

// Define the function location_parse - Purpose: Decide which platform an address names
pub fn location_parse(text: &str) -> Outcome<ParsedLocation> {
    // Refuse empty text - Purpose: An empty address names nothing
    if text.trim().is_empty() { return Err(error_model_unreadable("a location must not be empty")); }
    // List the cloud schemes - Purpose: The three cloud forms
    let schemes = [("gs://", LocationPlatform::GoogleCloud), ("s3://", LocationPlatform::AmazonWebServices), ("abfss://", LocationPlatform::MicrosoftAzure)];
    // Find a matching scheme - Purpose: Anything else is a local path
    let Some((rest, platform)) = schemes.iter().find_map(|(scheme, platform)| text.strip_prefix(scheme).map(|rest| (rest, *platform))) else {
        // Return a local location - Purpose: The path is used as written
        return Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() });
    };
    // Split authority and path - Purpose: The first slash separates them
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Read container and account - Purpose: Check the authority
    let (container, account) = location_authority(authority, platform, text)?;
    // Refuse an empty or climbing path - Purpose: An object must be named and dot segments are never followed
    if path.split('/').any(|part| part.is_empty() || matches!(part.to_ascii_lowercase().as_str(), "." | ".." | "%2e" | "%2e%2e" | ".%2e" | "%2e.")) { return Err(error_model_unreadable(format!("the location {text} has an empty or dotted path segment, or names no object"))); }
    // Return the parts - Purpose: Hand them to the adapter
    Ok(ParsedLocation { platform, container, account, path: path.to_string() })
}
