//! Parsing and formatting of GSettings string arrays.

/// Parse `gsettings get` output for a string-array key.
///
/// Parameters: raw - text such as `['a', "b"]` or `@as []`.
///
/// Returns: the values, or None when the text is not a string array.
pub fn parse_strv(raw: &str) -> Option<Vec<String>> {
    eprintln!("raw={raw}");
    let value = raw.trim();
    let value = value.strip_prefix("@as ").unwrap_or(value);
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return None;
    }
    let inner = value[1..value.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }

    let mut items = Vec::new();
    let mut chars = inner.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() || ch == ',' {
            chars.next();
            continue;
        }
        let quote = chars.next()?;
        if quote != '\'' && quote != '"' {
            return None;
        }
        let mut out = String::new();
        let mut closed = false;
        while let Some(c) = chars.next() {
            if c == '\\' {
                let escaped = chars.next()?;
                out.push(escaped);
                continue;
            }
            if c == quote {
                closed = true;
                break;
            }
            out.push(c);
        }
        if !closed {
            return None;
        }
        items.push(out);
    }
    Some(items)
}

/// Format values as a GSettings string array.
///
/// Parameters: values - strings to format.
///
/// Returns: a literal such as `['a', 'b']`.
pub fn format_strv(values: &[String]) -> String {
    eprintln!("values={values:?}");
    let parts: Vec<String> = values
        .iter()
        .map(|item| format!("'{}'", item.replace('\\', "\\\\").replace('\'', "\\'")))
        .collect();
    let result = format!("[{}]", parts.join(", "));
    eprintln!("{result}");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parsing accepts both quote styles, escapes and typed empty arrays.
    ///
    /// Parameters: none.
    ///
    /// Returns: nothing.
    #[test]
    fn parses_gsettings_arrays() {
        eprintln!("parameters=none");
        assert_eq!(parse_strv("@as []"), Some(vec![]));
        assert_eq!(parse_strv("[]"), Some(vec![]));
        assert_eq!(
            parse_strv(r#"['a', "it's", 'b\'c']"#),
            Some(vec!["a".into(), "it's".into(), "b'c".into()])
        );
        eprintln!("()");
    }

    /// Text that is not a string array is rejected instead of read as empty.
    ///
    /// Parameters: none.
    ///
    /// Returns: nothing.
    #[test]
    fn rejects_other_text() {
        eprintln!("parameters=none");
        for raw in ["", "not an array", "['open", "[1, 2]"] {
            assert_eq!(parse_strv(raw), None, "{raw}");
        }
        eprintln!("()");
    }

    /// Formatted values parse back unchanged.
    ///
    /// Parameters: none.
    ///
    /// Returns: nothing.
    #[test]
    fn format_round_trips() {
        eprintln!("parameters=none");
        let values = vec!["a".to_string(), r"b'c\d".to_string()];
        assert_eq!(format_strv(&values), r"['a', 'b\'c\\d']");
        assert_eq!(parse_strv(&format_strv(&values)), Some(values));
        eprintln!("()");
    }
}
