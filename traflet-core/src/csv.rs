//! One cell of a CSV file.

use std::borrow::Cow;

const FORMULA: [char; 4] = ['=', '+', '-', '@'];

/// Quoted when needed. A leading `'` keeps a spreadsheet from running a name
/// as a formula, also after a ";", which some spreadsheets split cells at.
pub fn cell(text: &str) -> Cow<'_, str> {
    let mut guarded = String::with_capacity(text.len() + 1);
    // Whether a cell could begin here.
    let mut start = true;
    for c in text.chars() {
        // A tab or other control character could hide a formula behind it.
        let c = if c.is_control() && c != '\n' && c != '\r' { ' ' } else { c };
        if start && FORMULA.contains(&c) {
            guarded.push('\'');
        }
        start = matches!(c, ';' | '\n' | '\r') || (start && (c.is_whitespace() || c == '"'));
        guarded.push(c);
    }
    if text.contains([',', ';', '"', '\n', '\r']) {
        Cow::Owned(format!("\"{}\"", guarded.replace('"', "\"\"")))
    } else if guarded != text {
        Cow::Owned(guarded)
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_formula_is_guarded_wherever_a_cell_could_start() {
        assert_eq!(cell("=1+1"), "'=1+1");
        assert_eq!(cell("\t=1+1"), " '=1+1");
        assert_eq!(cell(";=1+1;"), "\";'=1+1;\"");
        assert_eq!(cell("a; @b"), "\"a; '@b\"");
        assert_eq!(cell("google-chrome"), "google-chrome");
    }
}
