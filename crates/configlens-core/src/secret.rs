/// Key substrings (case-insensitive) that mark a value as sensitive by default.
/// A matching value is never shown in plain text anywhere (tree view, diff view,
/// exported reports) — only whether it changed is reported.
pub const DEFAULT_SECRET_PATTERNS: &[&str] = &[
    "password",
    "secret",
    "token",
    "apikey",
    "privatekey",
    "certificate",
];

/// Returns true if `key` (a single path segment, e.g. the last component of a
/// dot-path) should be treated as secret, given the built-in patterns plus any
/// extra patterns contributed by `.configlens.yml`'s `hidden` list.
pub fn is_secret_key(key: &str, extra_patterns: &[String]) -> bool {
    let key_lower = key.to_lowercase();
    DEFAULT_SECRET_PATTERNS
        .iter()
        .any(|p| key_lower.contains(p))
        || extra_patterns
            .iter()
            .any(|p| key_lower.contains(&p.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_default_patterns_case_insensitively() {
        assert!(is_secret_key("Password", &[]));
        assert!(is_secret_key("DB_PASSWORD", &[]));
        assert!(is_secret_key("apiKey", &[]));
        assert!(is_secret_key("privateKey", &[]));
        assert!(is_secret_key("clientCertificate", &[]));
        assert!(!is_secret_key("host", &[]));
    }

    #[test]
    fn matches_extra_patterns_from_rules() {
        assert!(is_secret_key("ssn", &["ssn".to_string()]));
        assert!(!is_secret_key("host", &["ssn".to_string()]));
    }
}
