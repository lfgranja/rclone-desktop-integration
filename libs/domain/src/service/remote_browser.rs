#![allow(clippy::module_name_repetitions)]
//! Pure guards for the remote browser (spec 020).
//!
//! The service never performs IO: it normalizes a path relative to a remote
//! root and rejects anything that could escape it.

/// Normalizes a path relative to a remote root (spec 020).
///
/// `None` when the path is absolute or contains a `..` segment: the browser
/// never lets a path escape the remote. Empty and `.` normalize to `""` (the
/// root), and repeated slashes collapse.
#[must_use]
pub fn normalize_relative_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('/') {
        return None;
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in trimmed.split('/') {
        // Trim every segment so a second pass cannot shorten the result
        // (unicode whitespace inside a segment would be cut at the ends).
        match segment.trim() {
            "" | "." => {}
            ".." => return None,
            other => segments.push(other),
        }
    }
    Some(segments.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_to_a_clean_relative_path() {
        assert_eq!(normalize_relative_path(""), Some(String::new()));
        assert_eq!(normalize_relative_path("."), Some(String::new()));
        assert_eq!(
            normalize_relative_path("a//b/./c"),
            Some("a/b/c".to_owned())
        );
        assert_eq!(normalize_relative_path(" a/b "), Some("a/b".to_owned()));
    }

    #[test]
    fn rejects_absolute_and_escaping_paths() {
        assert_eq!(normalize_relative_path("/etc"), None);
        assert_eq!(normalize_relative_path("../x"), None);
        assert_eq!(normalize_relative_path("a/../../x"), None);
        assert_eq!(normalize_relative_path("a/.."), None);
    }
}
