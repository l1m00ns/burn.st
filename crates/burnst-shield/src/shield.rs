//! The Shield engine: filter-list storage, indexed request matching and
//! cosmetic-filter lookup.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::cosmetic::{domain_matches, CosmeticRule};
use crate::filter::{parse_line, url_tokens, NetworkRule, ParsedLine, ResourceType};
use crate::psl::{host_from_url, is_third_party};

/// A network request to classify.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    pub url: &'a str,
    /// The page (or worker) that initiated the request. May be empty.
    pub source_url: &'a str,
    pub resource_type: ResourceType,
}

impl<'a> Request<'a> {
    pub fn new(url: &'a str, source_url: &'a str, resource_type: ResourceType) -> Self {
        Self { url, source_url, resource_type }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// No filter matched.
    NoMatch,
    /// An exception (`@@`) rule matched (or overrode a blocking rule).
    Allow { exception: String },
    /// A blocking rule matched and was not excepted.
    Block { rule: String },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShieldStats {
    pub lists: usize,
    pub network_rules: usize,
    pub exception_rules: usize,
    pub cosmetic_rules: usize,
    pub unsupported: usize,
    pub badfiltered: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListStats {
    pub network_rules: usize,
    pub exception_rules: usize,
    pub cosmetic_rules: usize,
    pub unsupported: usize,
    pub badfiltered: usize,
}

#[derive(Debug)]
struct StoredRule {
    id: usize,
    rule: NetworkRule,
}

#[derive(Debug, Default)]
pub struct Shield {
    bucket: HashMap<String, Vec<Arc<StoredRule>>>,
    wildcard: Vec<Arc<StoredRule>>,
    cosmetic: Vec<CosmeticRule>,
    badfilter_keys: HashSet<String>,
    next_id: usize,
    stats: ShieldStats,
}

impl Shield {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stats(&self) -> &ShieldStats {
        &self.stats
    }

    pub fn is_empty(&self) -> bool {
        self.next_id == 0 && self.cosmetic.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    fn insert_rule(&mut self, rule: NetworkRule) {
        let id = self.next_id;
        self.next_id += 1;
        let token = rule.token.clone();
        let stored = Arc::new(StoredRule { id, rule });
        match token {
            Some(t) => self.bucket.entry(t).or_default().push(stored),
            None => self.wildcard.push(stored),
        }
    }

    fn remove_rules_with_keys(&mut self, keys: &HashSet<String>) {
        let before_net = self.bucket.values().map(|v| v.len()).sum::<usize>() + self.wildcard.len();
        self.wildcard.retain(|r| !keys.contains(&r.rule.key));
        for v in self.bucket.values_mut() {
            v.retain(|r| !keys.contains(&r.rule.key));
        }
        self.bucket.retain(|_, v| !v.is_empty());
        let after_net = self.bucket.values().map(|v| v.len()).sum::<usize>() + self.wildcard.len();
        let removed = before_net.saturating_sub(after_net);
        // Rules removed retroactively by a $badfilter are accounted to the
        // badfiltered counter; the arithmetic clamp keeps stats coherent.
        self.stats.badfiltered += removed;
        self.stats.network_rules = self.stats.network_rules.saturating_sub(removed);
    }

    /// Add an EasyList/uBlock-Origin compatible filter list.
    pub fn add_filter_list(&mut self, text: &str) -> ListStats {
        let mut stats = ListStats::default();
        let mut parsed: Vec<ParsedLine> = Vec::new();
        let mut bad_keys: HashSet<String> = HashSet::new();

        for line in text.lines() {
            match parse_line(line) {
                Some(ParsedLine::Network(rule)) if rule.options.badfilter => {
                    bad_keys.insert(rule.key.clone());
                }
                Some(other) => parsed.push(other),
                None => {}
            }
        }
        // A $badfilter line disables matching rules anywhere in the shield.
        if !bad_keys.is_empty() {
            self.remove_rules_with_keys(&bad_keys);
            self.badfilter_keys.extend(bad_keys.iter().cloned());
        }

        for p in parsed {
            match p {
                ParsedLine::Network(rule) => {
                    if bad_keys.contains(&rule.key) || self.badfilter_keys.contains(&rule.key) {
                        stats.badfiltered += 1;
                        continue;
                    }
                    if rule.exception {
                        stats.exception_rules += 1;
                    } else {
                        stats.network_rules += 1;
                    }
                    self.insert_rule(rule);
                }
                ParsedLine::Cosmetic(c) => {
                    stats.cosmetic_rules += 1;
                    self.cosmetic.push(c);
                }
                ParsedLine::Unsupported(_) => stats.unsupported += 1,
            }
        }

        self.stats.lists += 1;
        self.stats.network_rules += stats.network_rules;
        self.stats.exception_rules += stats.exception_rules;
        self.stats.cosmetic_rules += stats.cosmetic_rules;
        self.stats.unsupported += stats.unsupported;
        self.stats.badfiltered += stats.badfiltered;
        stats
    }

    /// Add a hosts file (`0.0.0.0 ads.example.com` / `127.0.0.1 tracker.test`).
    /// Every sink-holed domain becomes an equivalent `||domain^` blocking rule.
    pub fn add_hosts(&mut self, text: &str) -> ListStats {
        let mut stats = ListStats::default();
        let mut domains: Vec<String> = Vec::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(first) = parts.next() else { continue };
            let is_sink = matches!(first, "0.0.0.0" | "127.0.0.1" | "::" | "::1");
            if !is_sink {
                continue;
            }
            for d in parts {
                let d = d.trim().trim_end_matches('.').to_ascii_lowercase();
                if d.is_empty()
                    || !d.contains('.')
                    || matches!(
                        d.as_str(),
                        "localhost" | "localhost.localdomain" | "broadcasthost" | "local"
                            | "ip6-localhost" | "ip6-loopback" | "0.0.0.0"
                    )
                {
                    continue;
                }
                domains.push(d);
            }
        }
        let total = domains.len();
        for d in domains {
            let rule_text = format!("||{d}^");
            if let Some(ParsedLine::Network(rule)) = parse_line(&rule_text) {
                stats.network_rules += 1;
                self.insert_rule(rule);
            }
        }
        self.stats.lists += 1;
        self.stats.network_rules += stats.network_rules;
        debug_assert_eq!(stats.network_rules, total);
        stats
    }

    /// Classify a request. Blocking rules win unless an exception matches;
    /// `$important` blocking rules cannot be excepted.
    pub fn check(&self, req: &Request) -> Verdict {
        if self.next_id == 0 {
            return Verdict::NoMatch;
        }
        let url_lower = req.url.to_ascii_lowercase();
        let tokens = url_tokens(&url_lower);
        let third_party = is_third_party(req.url, req.source_url);
        let source_host = host_from_url(req.source_url);

        let mut visited: HashSet<usize> = HashSet::new();
        let mut candidates: Vec<&StoredRule> = Vec::new();
        for t in &tokens {
            if let Some(bucket) = self.bucket.get(t) {
                for s in bucket {
                    if visited.insert(s.id) {
                        candidates.push(s);
                    }
                }
            }
        }
        for s in &self.wildcard {
            if visited.insert(s.id) {
                candidates.push(s);
            }
        }

        let mut block: Option<&str> = None;
        let mut exception: Option<&str> = None;
        for s in candidates {
            let rule = &s.rule;
            if !rule_matches(rule, req, third_party, source_host.as_deref()) {
                continue;
            }
            if rule.exception {
                if exception.is_none() {
                    exception = Some(rule.raw.as_str());
                }
            } else if rule.options.important {
                return Verdict::Block { rule: rule.raw.clone() };
            } else if block.is_none() {
                block = Some(rule.raw.as_str());
            }
        }

        match (block, exception) {
            (Some(_), Some(exc)) => Verdict::Allow { exception: exc.to_string() },
            (Some(rule), None) => Verdict::Block { rule: rule.to_string() },
            (None, Some(exc)) => Verdict::Allow { exception: exc.to_string() },
            (None, None) => Verdict::NoMatch,
        }
    }

    /// Convenience wrapper around [`Shield::check`].
    pub fn is_blocked(&self, url: &str, source_url: &str, resource_type: ResourceType) -> bool {
        matches!(
            self.check(&Request::new(url, source_url, resource_type)),
            Verdict::Block { .. }
        )
    }

    /// CSS selectors to hide on `host` according to the cosmetic rules.
    pub fn cosmetic_for(&self, host: &str) -> Vec<String> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let mut selectors: Vec<String> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        let mut excepted: HashSet<&str> = HashSet::new();
        for rule in &self.cosmetic {
            if !rule.applies_to_host(&host) {
                continue;
            }
            if rule.exception {
                excepted.insert(rule.selector.as_str());
            } else if seen.insert(rule.selector.as_str()) {
                selectors.push(rule.selector.clone());
            }
        }
        selectors.retain(|s| !excepted.contains(s.as_str()));
        selectors
    }
}

fn rule_matches(rule: &NetworkRule, req: &Request, third_party: bool, source_host: Option<&str>) -> bool {
    let opts = &rule.options;
    if !opts.matches_type(req.resource_type) {
        return false;
    }
    if let Some(tp) = opts.third_party {
        if tp != third_party {
            return false;
        }
    }
    if !opts.domains_include.is_empty() || !opts.domains_exclude.is_empty() {
        let Some(host) = source_host else { return false };
        if !opts.domains_include.is_empty()
            && !opts.domains_include.iter().any(|d| domain_matches(host, d))
        {
            return false;
        }
        if opts.domains_exclude.iter().any(|d| domain_matches(host, d)) {
            return false;
        }
    }
    rule.regex.is_match(req.url)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"
! Title: test list
[Adblock Plus 2.0]
||ads.example.com^
||tracker.test^$third-party,script
@@||ads.example.com/allowed/*
||metrics.test^$domain=news.test
||strict.test^$important
@@||strict.test^
/banner-*.gif$image
example.com##.ad-banner
example.com,~vip.example.com#@#.ad-banner
##.generic-ad
||bad.test^
||bad.test^$badfilter
||weird.test^$removeparam=utm_source
"#;

    fn shield() -> Shield {
        let mut s = Shield::new();
        s.add_filter_list(LIST);
        s
    }

    #[test]
    fn blocks_plain_domain() {
        let s = shield();
        let v = s.check(&Request::new("https://ads.example.com/x.js", "https://news.test/", ResourceType::Script));
        assert!(matches!(v, Verdict::Block { .. }), "{v:?}");
    }

    #[test]
    fn exception_allows() {
        let s = shield();
        let v = s.check(&Request::new(
            "https://ads.example.com/allowed/pixel.png",
            "https://news.test/",
            ResourceType::Image,
        ));
        assert!(matches!(v, Verdict::Allow { .. }), "{v:?}");
    }

    #[test]
    fn third_party_and_type_options() {
        let s = shield();
        // first-party script: not third-party -> no match
        assert_eq!(
            s.check(&Request::new("https://tracker.test/a.js", "https://tracker.test/", ResourceType::Script)),
            Verdict::NoMatch
        );
        // third-party but image: script option excludes it
        assert_eq!(
            s.check(&Request::new("https://tracker.test/a.png", "https://news.test/", ResourceType::Image)),
            Verdict::NoMatch
        );
        // third-party script: blocked
        assert!(matches!(
            s.check(&Request::new("https://tracker.test/a.js", "https://news.test/", ResourceType::Script)),
            Verdict::Block { .. }
        ));
    }

    #[test]
    fn domain_option() {
        let s = shield();
        assert!(s.is_blocked("https://metrics.test/m.js", "https://news.test/", ResourceType::Script));
        assert!(!s.is_blocked("https://metrics.test/m.js", "https://other.test/", ResourceType::Script));
    }

    #[test]
    fn important_bypasses_exception() {
        let s = shield();
        assert!(matches!(
            s.check(&Request::new("https://strict.test/a", "https://news.test/", ResourceType::Document)),
            Verdict::Block { .. }
        ));
    }

    #[test]
    fn badfilter_removes_rule_and_unsupported_is_counted() {
        let s = shield();
        assert!(!s.is_blocked("https://bad.test/x", "https://news.test/", ResourceType::Script));
        assert_eq!(s.stats().badfiltered, 1); // the rule disabled by its $badfilter twin
        assert_eq!(s.stats().unsupported, 1);
    }

    #[test]
    fn cosmetic_rules_with_exceptions() {
        let s = shield();
        // `example.com,~vip.example.com#@#.ad-banner` exempts .ad-banner on
        // example.com (but not on vip.example.com, which is excluded from the
        // exemption and therefore hides it again).
        assert_eq!(s.cosmetic_for("example.com"), vec![".generic-ad"]);
        assert_eq!(s.cosmetic_for("vip.example.com"), vec![".ad-banner", ".generic-ad"]);
        assert_eq!(s.cosmetic_for("other.test"), vec![".generic-ad"]);
    }

    #[test]
    fn hosts_file() {
        let mut s = Shield::new();
        let stats = s.add_hosts(
            "# comment\n0.0.0.0 ads.tracker.test\n127.0.0.1 localhost\n0.0.0.0 a.test b.test # trailing\n",
        );
        assert_eq!(stats.network_rules, 3);
        assert!(s.is_blocked("https://sub.ads.tracker.test/x", "https://site.test/", ResourceType::Script));
        assert!(s.is_blocked("https://a.test/x", "https://site.test/", ResourceType::Script));
        assert!(!s.is_blocked("https://localhost/x", "https://site.test/", ResourceType::Script));
    }
}
