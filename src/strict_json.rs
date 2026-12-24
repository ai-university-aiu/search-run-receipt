// Import the error helper - Purpose: Bad documents are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the reading traits - Purpose: Walk a document and inspect every object
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the set type - Purpose: Remember the keys of one object
use std::collections::HashSet;

// Define the structure Walk - Purpose: A value that is checked and thrown away
struct Walk;

// Implement reading for the walk - Purpose: Let the parser drive the walk
impl<'de> Deserialize<'de> for Walk {
    // Define the function - Purpose: Accept whatever comes next
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Walk, D::Error> {
        // Walk the item - Purpose: The same type serves as visitor
        deserializer.deserialize_any(Walk)
    }
}

// Implement the visitor - Purpose: Only objects need checking
impl<'de> Visitor<'de> for Walk {
    // Name the produced type - Purpose: Nothing is kept
    type Value = Walk;

    // Define the description - Purpose: Required for error messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the description - Purpose: Any item is acceptable
        formatter.write_str("any JSON value")
    }

    // Define the boolean case - Purpose: No keys inside
    fn visit_bool<E>(self, _: bool) -> Result<Walk, E> { Ok(Walk) }
    // Define the signed number case - Purpose: No keys inside
    fn visit_i64<E>(self, _: i64) -> Result<Walk, E> { Ok(Walk) }
    // Define the unsigned number case - Purpose: No keys inside
    fn visit_u64<E>(self, _: u64) -> Result<Walk, E> { Ok(Walk) }
    // Define the decimal number case - Purpose: No keys inside
    fn visit_f64<E>(self, _: f64) -> Result<Walk, E> { Ok(Walk) }
    // Define the text case - Purpose: No keys inside
    fn visit_str<E>(self, _: &str) -> Result<Walk, E> { Ok(Walk) }
    // Define the null case - Purpose: No keys inside
    fn visit_unit<E>(self) -> Result<Walk, E> { Ok(Walk) }

    // Define the list case - Purpose: Reach objects inside lists
    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Walk, A::Error> {
        // Walk every item - Purpose: Nothing is skipped
        while items.next_element::<Walk>()?.is_some() {}
        // Return success - Purpose: The list passed
        Ok(Walk)
    }

    // Define the object case - Purpose: A key may appear once
    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Walk, A::Error> {
        // Create the key set - Purpose: Keys are compared as decoded text
        let mut seen = HashSet::new();
        // Read each key - Purpose: Check it and walk its value
        while let Some(key) = entries.next_key::<String>()? {
            // Refuse a repeat - Purpose: Two values for one name is ambiguous
            if !seen.insert(key.clone()) { return Err(A::Error::custom(format!("repeated key {key:?}"))); }
            // Walk the value - Purpose: Nested objects have their own keys
            entries.next_value::<Walk>()?;
        }
        // Return success - Purpose: The object passed
        Ok(Walk)
    }
}

// Define the function strict_json_parse - Purpose: Read one document and refuse repeated keys
pub fn strict_json_parse(bytes: &[u8], what: &str) -> Outcome<serde_json::Value> {
    // Describe a failure - Purpose: The parser adds line and column
    let failed = |error: serde_json::Error| error_model_schema(format!("{what} is not acceptable JSON: {error}"));
    // Check every object - Purpose: The ordinary parser would silently keep the last value
    serde_json::from_slice::<Walk>(bytes).map_err(failed)?;
    // Read the document - Purpose: Hand the value to the caller
    serde_json::from_slice(bytes).map_err(failed)
}
