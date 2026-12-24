// Import the value type - Purpose: Work on documents of any shape
use serde_json::Value;
// Import the hash function - Purpose: Content hashes
use sha2::{Digest, Sha256};

// Define the function canonical_json_text - Purpose: Escape a string one way everywhere
fn canonical_json_text(text: &str) -> String {
    // Return the quoted text - Purpose: Serializing a string cannot fail
    serde_json::to_string(text).unwrap_or_default()
}

// Define the function canonical_json_keys - Purpose: Fix the member order as RFC 8785 does
fn canonical_json_keys(map: &serde_json::Map<String, Value>) -> Vec<&String> {
    // Collect the keys - Purpose: Sort a copy
    let mut keys: Vec<&String> = map.keys().collect();
    // Sort by sixteen bit code units - Purpose: The order the standard names
    keys.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    // Return the keys - Purpose: Both writers use them
    keys
}

// Define the function canonical_json_compact - Purpose: The exact bytes that are hashed
pub fn canonical_json_compact(value: &Value) -> String {
    // Choose by kind - Purpose: Containers recurse and scalars print
    match value {
        // Arm for lists - Purpose: Given order
        Value::Array(items) => format!("[{}]", items.iter().map(canonical_json_compact).collect::<Vec<_>>().join(",")),
        // Arm for objects - Purpose: Sorted keys and no spaces
        Value::Object(map) => format!("{{{}}}", canonical_json_keys(map).iter().map(|key| format!("{}:{}", canonical_json_text(key), canonical_json_compact(&map[*key]))).collect::<Vec<_>>().join(",")),
        // Arm for strings - Purpose: Shared escaping
        Value::String(text) => canonical_json_text(text),
        // Arm for other scalars - Purpose: Standard spelling
        other => other.to_string(),
    }
}

// Define the function canonical_json_indented - Purpose: The readable form with the same order
fn canonical_json_indented(value: &Value, depth: usize, output: &mut String) {
    // Prepare the padding of the closing line - Purpose: Two spaces per level
    let pad = "  ".repeat(depth);
    // Collect the members of a container - Purpose: One layout for lists and objects
    let (open, close, members): (char, char, Vec<(String, &Value)>) = match value {
        // Arm for filled lists - Purpose: No labels
        Value::Array(items) if !items.is_empty() => ('[', ']', items.iter().map(|item| (String::new(), item)).collect()),
        // Arm for filled objects - Purpose: Key labels
        Value::Object(map) if !map.is_empty() => ('{', '}', canonical_json_keys(map).into_iter().map(|key| (format!("{}: ", canonical_json_text(key)), &map[key])).collect()),
        // Arm for scalars and empty containers - Purpose: Written on the spot
        other => return output.push_str(&canonical_json_compact(other)),
    };
    // Open the container - Purpose: Start the block
    output.push(open);
    // Write each member - Purpose: One per line
    for (position, (label, item)) in members.iter().enumerate() {
        // Separate from the previous member - Purpose: A comma after all but the last
        output.push_str(&format!("{}\n{pad}  {label}", if position == 0 { "" } else { "," }));
        // Write the member value - Purpose: Recurse one level
        canonical_json_indented(item, depth + 1, output);
    }
    // Close the container - Purpose: End the block
    output.push_str(&format!("\n{pad}{close}"));
}

// Define the function canonical_json_pretty - Purpose: The exact bytes written to files and screens
pub fn canonical_json_pretty(value: &Value) -> String {
    // Create the output - Purpose: Collect the text
    let mut output = String::new();
    // Write the document - Purpose: From the top level
    canonical_json_indented(value, 0, &mut output);
    // End with a newline - Purpose: The usual text file ending
    output.push('\n');
    // Return the text - Purpose: Hand it to the writer
    output
}

// Define the function canonical_json_hash_bytes - Purpose: The content hash of some bytes
pub fn canonical_json_hash_bytes(bytes: &[u8]) -> String {
    // Return the prefixed hexadecimal digest - Purpose: The documented form
    format!("sha256:{}", Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>())
}

// Define the function canonical_json_hash - Purpose: The content hash of a document
pub fn canonical_json_hash(value: &Value) -> String {
    // Hash the canonical bytes - Purpose: Spacing and key order do not matter
    canonical_json_hash_bytes(canonical_json_compact(value).as_bytes())
}
