// Publish the canonical form and hashing module - Purpose: One byte form for sealing and writing
pub mod canonical_json;
// Apply the feature gate below - Purpose: The default build holds no cloud code
#[cfg(feature = "cloud_storage")]
// Publish the cloud adapter module - Purpose: Reading and writing cloud locations
pub mod cloud_storage;
// Publish the command line module - Purpose: Arguments in, exit code out
pub mod command_line;
// Publish the configuration module - Purpose: Defaults, the settings file and options
pub mod configuration;
// Publish the table reader module - Purpose: Strict Comma-Separated Values reading
pub mod csv_table;
// Publish the error module - Purpose: Error kinds and their exit codes
pub mod error_model;
// Publish the exact decimal module - Purpose: Comparison without rounding
pub mod exact_decimal;
// Publish the tuning ladder module - Purpose: The gate check, removable as one piece
pub mod ladder;
// Publish the location module - Purpose: Parse local and cloud address forms
pub mod location;
// Apply the feature gate below - Purpose: Only with the Amazon feature
#[cfg(feature = "amazon_web_services")]
// Publish the Amazon platform module - Purpose: The only file naming the Amazon client
pub mod platform_amazon_web_services;
// Apply the feature gate below - Purpose: Only with the Google feature
#[cfg(feature = "google_cloud")]
// Publish the Google platform module - Purpose: The only file naming the Google client
pub mod platform_google_cloud;
// Apply the feature gate below - Purpose: Only with the Azure feature
#[cfg(feature = "microsoft_azure")]
// Publish the Azure platform module - Purpose: The only file naming the Azure client
pub mod platform_microsoft_azure;
// Publish the receipt module - Purpose: Assemble, seal and recheck receipts
pub mod receipt;
// Publish the report writer module - Purpose: Write reports and receipts
pub mod report_writer;
// Publish the rule reader module - Purpose: The rule file format
pub mod rule_reader;
// Publish the search space module - Purpose: Warn about settings outside the stated space
pub mod search_space;
// Publish the selection module - Purpose: Eligibility, comparison and findings
pub mod selection;
// Publish the storage module - Purpose: The only door to stored files
pub mod storage_adapter;
// Publish the strict JSON module - Purpose: Refuse repeated keys
pub mod strict_json;
// Publish the trial reader module - Purpose: Trial exports and column naming
pub mod trial_reader;
