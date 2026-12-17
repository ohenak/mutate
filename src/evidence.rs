//! Portable evidence with bounded disclosure.
use crate::EngineError;
use serde_json::Value;
use std::path::Path;
pub fn sanitize(text: &str) -> String {
    text.lines()
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            if [
                "authorization:",
                "password=",
                "password:",
                "token=",
                "secret=",
            ]
            .iter()
            .any(|key| lower.contains(key))
            {
                return "<redacted-sensitive-line>".to_string();
            }
            let mut out = String::new();
            let mut chars = line.chars().peekable();
            let mut previous = ' ';
            while let Some(c) = chars.next() {
                if c == '/'
                    && (previous.is_whitespace()
                        || matches!(previous, '(' | '[' | '=' | '"' | '\''))
                {
                    out.push_str("<host-path>");
                    while chars
                        .peek()
                        .is_some_and(|c| !c.is_whitespace() && !matches!(c, ')' | ']' | '"' | '\''))
                    {
                        chars.next();
                    }
                    previous = ' ';
                } else {
                    out.push(c);
                    previous = c;
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn sanitize_value(value: &mut Value) {
    match value {
        Value::String(s) => *s = sanitize(s),
        Value::Array(a) => a.iter_mut().for_each(sanitize_value),
        Value::Object(o) => o.values_mut().for_each(sanitize_value),
        _ => {}
    }
}
pub fn write_json(path: &Path, value: &Value) -> Result<(), EngineError> {
    let error = |e: std::io::Error| EngineError::new("EVIDENCE_ERROR", e.to_string(), 3);
    let parent = path
        .parent()
        .ok_or_else(|| EngineError::new("EVIDENCE_ERROR", "Missing evidence parent", 3))?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(error)?;
    use std::io::Write;
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|e| EngineError::new("EVIDENCE_ERROR", e.to_string(), 3))?;
    temp.write_all(&bytes).map_err(error)?;
    temp.flush().map_err(error)?;
    temp.persist(path).map_err(|e| error(e.error))?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evidence_removes_host_paths_and_obvious_credentials() {
        assert_eq!(
            sanitize("at (/Users/alice/project/test.ts:3)"),
            "at (<host-path>)"
        );
        assert_eq!(sanitize("token=private"), "<redacted-sensitive-line>");
        assert_eq!(sanitize("logs/1.txt"), "logs/1.txt");
    }
}

/// Keep a valid UTF-8 suffix within the persisted log budget.
pub fn bounded_tail(text: &str) -> String {
    let mut start = text.len().saturating_sub(16384);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    text[start..].to_owned()
}
