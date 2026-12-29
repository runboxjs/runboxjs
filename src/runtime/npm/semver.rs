// ── Semver Resolution ────────────────────────────────────────────────────────

/// Parsed semver version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: Option<String>,
}

impl SemVer {
    /// Parse a version string like "1.2.3" or "1.2.3-beta.1".
    pub fn parse(s: &str) -> Option<Self> {
        let clean = s.trim_start_matches(|c: char| !c.is_ascii_digit());
        let (version_part, pre) = if let Some(pos) = clean.find('-') {
            (&clean[..pos], Some(clean[pos + 1..].to_string()))
        } else {
            (clean, None)
        };

        let parts: Vec<&str> = version_part.split('.').collect();
        Some(Self {
            major: parts.first()?.parse().ok()?,
            minor: parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(0),
            patch: parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
            pre,
        })
    }

    /// Check if this version satisfies a constraint like "^1.2.3", "~1.2.3", ">=1.0.0".
    pub fn satisfies(&self, constraint: &str) -> bool {
        let trimmed = constraint.trim();
        if trimmed == "*" || trimmed == "latest" || trimmed.is_empty() {
            return true;
        }

        if let Some(rest) = trimmed.strip_prefix('^')
            && let Some(c) = SemVer::parse(rest)
        {
            // ^1.2.3 means >=1.2.3 <2.0.0 (for major > 0)
            // ^0.2.3 means >=0.2.3 <0.3.0 (for major = 0)
            if c.major > 0 {
                return self.major == c.major
                    && (self.minor > c.minor || (self.minor == c.minor && self.patch >= c.patch));
            } else if c.minor > 0 {
                return self.major == 0 && self.minor == c.minor && self.patch >= c.patch;
            } else {
                return self.major == 0 && self.minor == 0 && self.patch == c.patch;
            }
        }

        if let Some(rest) = trimmed.strip_prefix('~')
            && let Some(c) = SemVer::parse(rest)
        {
            // ~1.2.3 means >=1.2.3 <1.3.0
            return self.major == c.major && self.minor == c.minor && self.patch >= c.patch;
        }

        if let Some(rest) = trimmed.strip_prefix(">=")
            && let Some(c) = SemVer::parse(rest)
        {
            return self.cmp_tuple() >= c.cmp_tuple();
        }

        if let Some(rest) = trimmed.strip_prefix('>')
            && let Some(c) = SemVer::parse(rest)
        {
            return self.cmp_tuple() > c.cmp_tuple();
        }

        if let Some(rest) = trimmed.strip_prefix("<=")
            && let Some(c) = SemVer::parse(rest)
        {
            return self.cmp_tuple() <= c.cmp_tuple();
        }

        if let Some(rest) = trimmed.strip_prefix('<')
            && let Some(c) = SemVer::parse(rest)
        {
            return self.cmp_tuple() < c.cmp_tuple();
        }

        // Exact match
        if let Some(c) = SemVer::parse(trimmed) {
            return self.major == c.major && self.minor == c.minor && self.patch == c.patch;
        }

        true // Unknown format, assume satisfied
    }

    fn cmp_tuple(&self) -> (u32, u32, u32) {
        (self.major, self.minor, self.patch)
    }
}

impl std::fmt::Display for SemVer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.pre {
            Some(pre) => write!(f, "{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

#[test]
fn caret_respects_zero_major() {
    let version = SemVer::parse("0.2.4").unwrap();
    assert!(version.satisfies("^0.2.3"));
    assert!(!version.satisfies("^0.1.0"));
    assert_eq!(version.to_string(), "0.2.4");
}
