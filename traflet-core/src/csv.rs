//! One cell of a CSV file.

use std::borrow::Cow;

/// Quoted when needed. A leading `'` keeps a spreadsheet from running a name
/// as a formula.
pub fn cell(text: &str) -> Cow<'_, str> {
    let formula = text.starts_with(['=', '+', '-', '@']);
    let quote = text.contains([',', '"', '\n', '\r']);
    if !formula && !quote {
        return Cow::Borrowed(text);
    }
    let guarded = format!("{}{text}", if formula { "'" } else { "" });
    Cow::Owned(if quote { format!("\"{}\"", guarded.replace('"', "\"\"")) } else { guarded })
}
