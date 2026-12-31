//! Cosmetic filter rules (element hiding).
//!
//! Syntax: `[domains]##selector`, `[domains]#@#selector` (exception).
//! Procedural filters (`#?#`, `#$#`) and scriptlet injections (`##+js(...)`)
//! are intentionally rejected: they require JavaScript-executing filter engines
//! and cannot be safely reduced to plain CSS selectors.

use crate::psl::host_labels;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CosmeticRule {
    /// Domains the rule applies to (empty = every site).
    pub domains_include: Vec<String>,
    /// Domains the rule never applies to.
    pub domains_exclude: Vec<String>,
    pub selector: String,
    /// `#@#` exception rule.
    pub exception: bool,
}

impl CosmeticRule {
    /// Parse one cosmetic filter line. Returns `None` for non-cosmetic lines
    /// and for procedural/scriptlet filters that are not plain CSS.
    pub fn parse(line: &str) -> Option<CosmeticRule> {
        let line = line.trim();
        if line.is_empty() || line.starts_with('!') {
            return None;
        }

        // Find the earliest separator. "#@#" must be tested explicitly since it
        // also appears before any "##" would.
        let mut best: Option<(usize, &str, bool)> = None;
        for (sep, exception) in [("#@#", true), ("##", false), ("#?#", false), ("#$#", false)] {
            if let Some(pos) = line.find(sep) {
                if best.map_or(true, |(p, _, _)| pos < p) {
                    best = Some((pos, sep, exception));
                }
            }
        }
        let (pos, sep, exception) = best?;
        if sep == "#?#" || sep == "#$#" {
            return None;
        }

        let domains_part = &line[..pos];
        let selector = line[pos + sep.len()..].trim();
        if selector.is_empty() {
            return None;
        }
        // Scriptlet injections and inline-emulation rules are not CSS.
        if selector.starts_with("+js(") || selector.starts_with('^') {
            return None;
        }
        // Adblock Plus "snippet" / extended CSS markers we cannot express.
        if selector.contains(":has-text(")
            || selector.contains(":xpath(")
            || selector.contains(":upward(")
            || selector.contains(":remove(")
            || selector.contains(":style(")
        {
            return None;
        }

        let mut domains_include = Vec::new();
        let mut domains_exclude = Vec::new();
        for raw in domains_part.split(',') {
            let d = raw.trim().to_ascii_lowercase();
            if d.is_empty() {
                continue;
            }
            if let Some(neg) = d.strip_prefix('~') {
                if !neg.is_empty() {
                    domains_exclude.push(neg.to_string());
                }
            } else if d != "*" {
                domains_include.push(d);
            }
        }

        Some(CosmeticRule {
            domains_include,
            domains_exclude,
            selector: selector.to_string(),
            exception,
        })
    }

    /// Whether this rule's domain constraints match `host`.
    pub fn applies_to_host(&self, host: &str) -> bool {
        if self.domains_include.is_empty() {
            if self.domains_exclude.iter().any(|d| domain_matches(host, d)) {
                return false;
            }
            return true;
        }
        if !self.domains_include.iter().any(|d| domain_matches(host, d)) {
            return false;
        }
        !self.domains_exclude.iter().any(|d| domain_matches(host, d))
    }
}

/// Domain `d` matches `host` when it is the host itself or a parent domain.
pub fn domain_matches(host: &str, d: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let d = d.trim_start_matches('.').trim_end_matches('.').to_ascii_lowercase();
    if d.is_empty() {
        return false;
    }
    if host == d {
        return true;
    }
    if host.len() > d.len() && host.ends_with(&d) {
        return host.as_bytes()[host.len() - d.len() - 1] == b'.';
    }
    // "example.*" style TLD wildcard used by some lists.
    if let Some(prefix) = d.strip_suffix(".*") {
        return host_labels(&host).first() == Some(&prefix);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic() {
        let r = CosmeticRule::parse("example.com,~sub.example.com##.ad-banner").unwrap();
        assert_eq!(r.selector, ".ad-banner");
        assert!(!r.exception);
        assert!(r.applies_to_host("example.com"));
        assert!(r.applies_to_host("www.example.com"));
        assert!(!r.applies_to_host("sub.example.com"));
        assert!(!r.applies_to_host("other.org"));
    }

    #[test]
    fn parse_exception_and_reject_procedural() {
        let r = CosmeticRule::parse("#@#.ad").unwrap();
        assert!(r.exception);
        assert!(r.domains_include.is_empty());
        assert!(CosmeticRule::parse("example.com#?#div:has-text(Ad)").is_none());
        assert!(CosmeticRule::parse("example.com##+js(set-constant, foo, 1)").is_none());
        assert!(CosmeticRule::parse("||ads.example.com^$script").is_none());
    }

    #[test]
    fn domain_matching() {
        assert!(domain_matches("a.b.example.com", "example.com"));
        assert!(!domain_matches("notexample.com", "example.com"));
        assert!(domain_matches("example.co.uk", "example.*"));
    }
}
