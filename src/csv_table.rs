// Import the error helper - Purpose: A broken table is a schema error
use crate::error_model::{error_model_schema, Outcome};
// Import the character cursor - Purpose: Look one character ahead
use std::{iter::Peekable, str::Chars};

// Define the function csv_table_quoted - Purpose: Read the rest of a quoted field
fn csv_table_quoted(characters: &mut Peekable<Chars>) -> Outcome<String> {
    // Create the field - Purpose: Collect its text
    let mut field = String::new();
    // Read until the closing quote - Purpose: Commas and line breaks belong to the field
    while let Some(character) = characters.next() {
        // Keep ordinary characters - Purpose: Only the quote is special
        if character != '"' { field.push(character); continue; }
        // Read a doubled quote as one quote - Purpose: The standard escape
        if characters.next_if_eq(&'"').is_some() { field.push('"'); continue; }
        // Refuse text after the closing quote - Purpose: No guessing
        if characters.peek().is_some_and(|next| !matches!(next, ',' | '\r' | '\n')) { return Err(error_model_schema("the table has text after a closing quote")); }
        // Return the field - Purpose: It is complete
        return Ok(field);
    }
    // Refuse an unfinished field - Purpose: The table is broken
    Err(error_model_schema("the table has a quote that is never closed"))
}

// Define the function csv_table_parse - Purpose: Split comma separated text into rows of fields
pub fn csv_table_parse(text: &str) -> Outcome<Vec<Vec<String>>> {
    // Create the collections - Purpose: Rows, the current row and the current field
    let (mut rows, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    // Skip a byte order mark - Purpose: Spreadsheet programs add one
    let mut characters = text.strip_prefix('\u{feff}').unwrap_or(text).chars().peekable();
    // Remember whether the line has content - Purpose: A final newline adds no row
    let mut pending = false;
    // Read each character - Purpose: One pass
    while let Some(character) = characters.next() {
        // Choose by character - Purpose: Commas, quotes and line ends are special
        match character {
            // Arm for a separator - Purpose: End the field
            ',' => { row.push(std::mem::take(&mut field)); pending = true; }
            // Arm for a line end - Purpose: End the row
            '\n' => { row.push(std::mem::take(&mut field)); rows.push(std::mem::take(&mut row)); pending = false; }
            // Arm for the carriage return of a two character line end - Purpose: Ignore it
            '\r' if characters.peek() == Some(&'\n') => {}
            // Arm for an opening quote - Purpose: Read the quoted field
            '"' if field.is_empty() => { field = csv_table_quoted(&mut characters)?; pending = true; }
            // Arm for a stray quote - Purpose: Refuse it
            '"' => return Err(error_model_schema("the table has a quote inside an unquoted field")),
            // Arm for ordinary text - Purpose: Keep it
            other => { field.push(other); pending = true; }
        }
    }
    // Keep a last line without a newline - Purpose: Nothing is lost
    if pending { row.push(field); rows.push(row); }
    // Return the rows - Purpose: Hand them to the trial reader
    Ok(rows)
}
