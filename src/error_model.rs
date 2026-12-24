// Derive the usual traits - Purpose: Kinds are compared and printed
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration ErrorKind - Purpose: One kind for each error exit code
pub enum ErrorKind {
    // Variant for usage and settings problems - Purpose: Exit code two
    Configuration,
    // Variant for a document of the wrong shape - Purpose: Exit code two
    Schema,
    // Variant for input that cannot be read or output that cannot be written - Purpose: Exit code three
    Unreadable,
    // Variant for a fault in this program - Purpose: Exit code four
    Internal,
}

// Derive the usual traits - Purpose: Errors are printed in tests
#[derive(Debug)]
// Define the structure SearchRunReceiptError - Purpose: A kind and a plain message
pub struct SearchRunReceiptError {
    // Field holding the kind - Purpose: It decides the exit code
    pub kind: ErrorKind,
    // Field holding the message - Purpose: It tells the user what to fix
    pub message: String,
}

// Define the type Outcome - Purpose: The result of every step that can fail
pub type Outcome<T> = Result<T, SearchRunReceiptError>;

// Define the function error_model_configuration - Purpose: Build a usage or settings error
pub fn error_model_configuration(message: impl Into<String>) -> SearchRunReceiptError {
    // Return the error - Purpose: Keep the message
    SearchRunReceiptError { kind: ErrorKind::Configuration, message: message.into() }
}

// Define the function error_model_schema - Purpose: Build a wrong shape error
pub fn error_model_schema(message: impl Into<String>) -> SearchRunReceiptError {
    // Return the error - Purpose: Keep the message
    SearchRunReceiptError { kind: ErrorKind::Schema, message: message.into() }
}

// Define the function error_model_unreadable - Purpose: Build a reading or writing error
pub fn error_model_unreadable(message: impl Into<String>) -> SearchRunReceiptError {
    // Return the error - Purpose: Keep the message
    SearchRunReceiptError { kind: ErrorKind::Unreadable, message: message.into() }
}

// Define the function error_model_internal - Purpose: Build an error for a fault in this program
pub fn error_model_internal(message: impl Into<String>) -> SearchRunReceiptError {
    // Return the error - Purpose: Keep the message
    SearchRunReceiptError { kind: ErrorKind::Internal, message: message.into() }
}

// Define the function error_model_exit_code - Purpose: Map each kind to its exit code
pub fn error_model_exit_code(error: &SearchRunReceiptError) -> i32 {
    // Choose by kind - Purpose: The documented codes
    match error.kind {
        // Arm for configuration and schema - Purpose: Code two
        ErrorKind::Configuration | ErrorKind::Schema => 2,
        // Arm for unreadable - Purpose: Code three
        ErrorKind::Unreadable => 3,
        // Arm for internal - Purpose: Code four
        ErrorKind::Internal => 4,
    }
}
