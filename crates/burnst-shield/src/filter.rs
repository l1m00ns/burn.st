//! Network filter rules: parsing and compilation to regular expressions.
//!
//! The parser understands the stable, widely used part of the Adblock Plus /
//! uBlock Origin network filter syntax. Anything it cannot honour safely is
//! reported as `ParsedLine::Unsupported` instead of being silently
//! misinterpreted.

use regex::Regex;

use crate::cosmetic::CosmeticRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    Document,
    Subdocument,
    Script,
    Image,
    Stylesheet,
    Font,
    Media,
    XmlHttpRequest,
    Websocket,
    Ping,
    Object,
    Other,
}

impl ResourceType {
    pub const ALL: [ResourceType; 12] = [
        ResourceType::Document,
        ResourceType::Subdocument,
        ResourceType::Script,
        ResourceType::Image,
        ResourceType::Stylesheet,
        ResourceType::Font,
        ResourceType::Media,
        ResourceType::XmlHttpRequest,
        ResourceType::Websocket,
        ResourceType::Ping,
        ResourceType::Object,
        ResourceType::Other,
    ];

    /// Map an option name (without `~`) to a resource type.
    pub fn from_option(name: &str) -> Option<ResourceType> {
        Some(match name {
            "document" | "doc" | "popup" => ResourceType::Document,
            "subdocument" | "frame" => ResourceType::Subdocument,
            "script" => ResourceType::Script,
            "image" => ResourceType::Image,
            "stylesheet" | "css" => ResourceType::Stylesheet,
            "font" => ResourceType::Font,
            "media" => ResourceType::Media,
            "xmlhttprequest" | "xhr" => ResourceType::XmlHttpRequest,
            "websocket" => ResourceType::Websocket,
            "ping" | "beacon" => ResourceType::Ping,
            "object" | "object-subrequest" => ResourceType::Object,
            "other" => ResourceType::Other,
            _ => return None,
        })
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ResourceType::Document => "document",
            ResourceType::Subdocument => "subdocument",
            ResourceType::Script => "script",
            ResourceType::Image => "image",
            ResourceType::Stylesheet => "stylesheet",
            ResourceType::Font => "font",
            ResourceType::Media => "media",
            ResourceType::XmlHttpRequest => "xmlhttprequest",
            ResourceType::Websocket => "websocket",
            ResourceType::Ping => "ping",
            ResourceType::Object => "object",
            ResourceType::Other => "other",
        }
    }
}

/// Parsed `$options` of a network filter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterOptions {
    pub types_include: Vec<ResourceType>,
    pub types_exclude: Vec<ResourceType>,
    /// `Some(true)` = third-party only, `Some(false)` = first-party only.
    pub third_party: Option<bool>,
    pub domains_include: Vec<String>,
    pub domains_exclude: Vec<String>,
    pub match_case: bool,
    pub important: bool,
    pub badfilter: bool,
}

impl FilterOptions {
    pub fn matches_type(&self, resource_type: ResourceType) -> bool {
        if self.types_exclude.contains(&resource_type) {
            return false;
        }
        self.types_include.is_empty() || self.types_include.contains(&resource_type)
    }
}

/// A compiled network rule.
#[derive(Debug, Clone)]
pub struct NetworkRule {
    pub raw: String,
    pub exception: bool,
    pub pattern: String,
    pub regex: Regex,
    /// Lowercased alphanumeric token used for bucket indexing.
    pub token: Option<String>,
    pub options: FilterOptions,
    /// Canonical identity used by `$badfilter`.
    pub key: String,
}

/// Result of parsing one filter-list line.
#[derive(Debug, Clone)]
pub enum ParsedLine {
    Network(NetworkRule),
    Cosmetic(CosmeticRule),
    /// Recognised as a filter but not supported (procedural cosmetic, exotic
    /// option, invalid regex, ...). The payload is a short reason.
    Unsupported(String),
}

/// Parse one line of an EasyList-style filter list.
/// Returns `None` for blank lines, comments and list headers.
pub fn parse_line(line: &str) -> Option<ParsedLine> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('!') || (line.starts_with('[') && line.ends_with(']')) {
        return None;
    }

    // Cosmetic filters must be checked before '#' comments because generic
    // cosmetic rules start with "##".
    if line.contains("##") || line.contains("#@#") || line.contains("#?#") || line.contains("#$#") {
        return match CosmeticRule::parse(line) {
            Some(rule) => Some(ParsedLine::Cosmetic(rule)),
            None => Some(ParsedLine::Unsupported("procedural/scriptlet cosmetic filter".into())),
        };
    }
    if line.starts_with('#') {
        return None;
    }

    let (exception, rest) = match line.strip_prefix("@@") {
        Some(r) => (true, r),
        None => (false, line),
    };

    // Split options at the last '$' when the tail looks like an option list.
    let (pattern, options_part) = match rest.rfind('$') {
        Some(idx) => {
            let tail = &rest[idx + 1..];
            let looks_like_options = !tail.is_empty()
                && tail.chars().all(|c| c.is_ascii_alphanumeric() || "~=|,._-/*:+".contains(c))
                && tail
                    .split(',')
                    .next()
                    .and_then(|first| first.trim_start_matches('~').split('=').next())
                    .map(|name| {
                        matches!(
                            name,
                            "domain" | "from" | "third-party" | "3p" | "first-party" | "1p" | "match-case"
                                | "important" | "badfilter" | "all"
                        ) || ResourceType::from_option(name).is_some()
                            // Unsupported-but-known options still make the tail "options".
                            || matches!(
                                name,
                                "csp" | "redirect" | "redirect-rule" | "removeparam" | "rewrite" | "header"
                                    | "permissions" | "sitekey" | "denyallow" | "method" | "to" | "elemhide"
                                    | "generichide" | "ghide" | "specifichide" | "shide" | "genericblock"
                                    | "document" | "inline-script" | "inline-font" | "webrtc" | "cname"
                                    | "uritransform" | "replace" | "empty" | "mp4" | "queryprune"
                            )
                    })
                    .unwrap_or(false);
            if looks_like_options {
                (&rest[..idx], &rest[idx + 1..])
            } else {
                (rest, "")
            }
        }
        None => (rest, ""),
    };

    match parse_network_rule(exception, pattern, options_part, line) {
        Ok(rule) => Some(ParsedLine::Network(rule)),
        Err(reason) => Some(ParsedLine::Unsupported(reason)),
    }
}

fn parse_network_rule(
    exception: bool,
    pattern: &str,
    options_part: &str,
    raw: &str,
) -> Result<NetworkRule, String> {
    let options = parse_options(options_part).map_err(|opt| format!("unsupported option: {opt}"))?;
    let pattern = pattern.trim();
    let (regex, token) = compile_pattern(pattern, options.match_case).map_err(|e| format!("invalid filter: {e}"))?;
    let key = canonical_key(exception, pattern, &options);
    Ok(NetworkRule {
        raw: raw.to_string(),
        exception,
        pattern: pattern.to_string(),
        regex,
        token,
        options,
        key,
    })
}

fn parse_options(options_part: &str) -> Result<FilterOptions, String> {
    let mut opts = FilterOptions::default();
    if options_part.trim().is_empty() {
        return Ok(opts);
    }
    for raw_opt in options_part.split(',') {
        let raw_opt = raw_opt.trim();
        if raw_opt.is_empty() {
            continue;
        }
        let (negated, name_val) = match raw_opt.strip_prefix('~') {
            Some(rest) => (true, rest),
            None => (false, raw_opt),
        };
        let (name, value) = match name_val.split_once('=') {
            Some((n, v)) => (n, Some(v)),
            None => (name_val, None),
        };
        let name_lc = name.to_ascii_lowercase();
        match name_lc.as_str() {
            "domain" | "from" => {
                let value = value.ok_or_else(|| raw_opt.to_string())?;
                if negated {
                    return Err(raw_opt.to_string());
                }
                for d in value.split('|') {
                    let d = d.trim().to_ascii_lowercase();
                    if d.is_empty() {
                        continue;
                    }
                    if let Some(neg) = d.strip_prefix('~') {
                        opts.domains_exclude.push(neg.to_string());
                    } else {
                        opts.domains_include.push(d);
                    }
                }
            }
            "third-party" | "3p" if value.is_none() => {
                opts.third_party = Some(!negated);
            }
            "first-party" | "1p" if value.is_none() => {
                opts.third_party = Some(negated);
            }
            "match-case" if value.is_none() => opts.match_case = !negated,
            "important" if value.is_none() => opts.important = !negated,
            "badfilter" if value.is_none() => opts.badfilter = !negated,
            "all" if value.is_none() && !negated => opts.types_include.clear(),
            _ => {
                if let Some(rt) = ResourceType::from_option(name_lc.as_str()) {
                    if value.is_some() {
                        return Err(raw_opt.to_string());
                    }
                    if negated {
                        opts.types_exclude.push(rt);
                    } else if !opts.types_include.contains(&rt) {
                        opts.types_include.push(rt);
                    }
                } else {
                    return Err(raw_opt.to_string());
                }
            }
        }
    }
    Ok(opts)
}

/// Canonical rule identity (ignores `$badfilter`, which is how ABP semantics define it).
fn canonical_key(exception: bool, pattern: &str, opts: &FilterOptions) -> String {
    let mut inc: Vec<&str> = opts.types_include.iter().map(|t| t.as_str()).collect();
    let mut exc: Vec<&str> = opts.types_exclude.iter().map(|t| t.as_str()).collect();
    let mut dom_inc = opts.domains_include.clone();
    let mut dom_exc = opts.domains_exclude.clone();
    inc.sort_unstable();
    exc.sort_unstable();
    dom_inc.sort();
    dom_exc.sort();
    format!(
        "{}|{}|{:?}|{}|{}|{}|{}|{}|{}",
        exception,
        pattern,
        opts.third_party,
        inc.join("+"),
        exc.join("+"),
        dom_inc.join("+"),
        dom_exc.join("+"),
        opts.match_case,
        opts.important
    )
}

fn longest_alnum_token(s: &str) -> Option<String> {
    let mut best = "";
    let mut start: Option<usize> = None;
    for (i, ch) in s.char_indices() {
        if ch.is_ascii_alphanumeric() {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(st) = start.take() {
            let run = &s[st..i];
            if run.len() > best.len() {
                best = run;
            }
        }
    }
    if let Some(st) = start {
        let run = &s[st..];
        if run.len() > best.len() {
            best = run;
        }
    }
    if best.len() >= 3 {
        Some(best.to_ascii_lowercase())
    } else {
        None
    }
}

fn convert_body(body: &str) -> String {
    let mut out = String::with_capacity(body.len() * 2);
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(&next) = chars.peek() {
                    if matches!(next, '*' | '^' | '|' | '\\') {
                        out.push_str(&regex::escape(&next.to_string()));
                        chars.next();
                        continue;
                    }
                }
                out.push_str(&regex::escape("\\"));
            }
            '*' => out.push_str(".*"),
            '^' => out.push_str("(?:[^A-Za-z0-9_\\-.%]|$)"),
            _ => out.push_str(&regex::escape(&c.to_string())),
        }
    }
    out
}

/// Compile an ABP/uBO pattern to a regex plus its index token.
fn compile_pattern(pattern: &str, match_case: bool) -> Result<(Regex, Option<String>), String> {
    let trimmed = if pattern.trim().is_empty() { "*" } else { pattern.trim() };

    // Explicit regex filter: /.../
    if trimmed.len() > 2 && trimmed.starts_with('/') && trimmed.ends_with('/') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let src = if match_case { inner.to_string() } else { format!("(?i){inner}") };
        let re = Regex::new(&src).map_err(|e| e.to_string())?;
        return Ok((re, longest_alnum_token(inner)));
    }

    let mut body = trimmed;
    let mut prefix = String::new();
    let mut suffix = "";

    let domain_anchor = body.starts_with("||");
    if domain_anchor {
        body = &body[2..];
        prefix.push_str(r"^[A-Za-z][A-Za-z0-9+.\-]*://(?:[^/?#]*\.)?");
    } else if let Some(rest) = body.strip_prefix('|') {
        body = rest;
        prefix.push('^');
    }
    if body.len() >= 2 && body.ends_with('|') && !body.ends_with("\\|") {
        body = &body[..body.len() - 1];
        suffix = "$";
    }

    let src = if domain_anchor {
        let idx = body.find(['*', '^', '|', '/']).unwrap_or(body.len());
        let (domain_part, rest) = body.split_at(idx);
        format!(
            "{prefix}{}{}{suffix}",
            regex::escape(domain_part),
            convert_body(rest)
        )
    } else {
        format!("{prefix}{}{suffix}", convert_body(body))
    };
    let full = if match_case { src } else { format!("(?i){src}") };
    let re = Regex::new(&full).map_err(|e| e.to_string())?;
    Ok((re, longest_alnum_token(body)))
}

/// Tokenise a lowercased URL for bucket lookup.
pub fn url_tokens(url_lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in url_lower.chars() {
        if ch.is_ascii_alphanumeric() {
            cur.push(ch);
        } else if !cur.is_empty() {
            if cur.len() >= 3 {
                out.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 3 {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(line: &str) -> NetworkRule {
        match parse_line(line).expect("line should parse") {
            ParsedLine::Network(r) => r,
            other => panic!("expected network rule for {line}, got {other:?}"),
        }
    }

    #[test]
    fn domain_anchor() {
        let r = net("||ads.example.com^");
        assert!(r.regex.is_match("https://ads.example.com/banner.js"));
        assert!(r.regex.is_match("https://sub.ads.example.com/x"));
        assert!(!r.regex.is_match("https://example.com/ads.example.com"));
        assert!(!r.regex.is_match("https://notads.example.com/"));
        assert_eq!(r.token.as_deref(), Some("example"));
        assert!(!r.exception);
    }

    #[test]
    fn wildcard_and_anchors() {
        let r = net("/ad-banner-*.gif|");
        assert!(r.regex.is_match("https://cdn.test/ad-banner-300.gif"));
        assert!(!r.regex.is_match("https://cdn.test/ad-banner-300.gif?x=1"));
        let r2 = net("|https://tracker.test/pixel");
        assert!(r2.regex.is_match("https://tracker.test/pixel?id=1"));
        assert!(!r2.regex.is_match("http://other.test/?u=https://tracker.test/pixel"));
    }

    #[test]
    fn options() {
        let r = net("||tracker.test^$third-party,script,domain=news.test|~vip.news.test");
        assert_eq!(r.options.third_party, Some(true));
        assert!(r.options.matches_type(ResourceType::Script));
        assert!(!r.options.matches_type(ResourceType::Image));
        assert_eq!(r.options.domains_include, vec!["news.test"]);
        assert_eq!(r.options.domains_exclude, vec!["vip.news.test"]);

        let exc = net("@@||cdn.test/ads.js$script");
        assert!(exc.exception);
    }

    #[test]
    fn regex_filter() {
        let r = net(r"/banner\d+\.gif/$image");
        assert!(r.regex.is_match("https://x.test/banner42.gif"));
        assert!(!r.regex.is_match("https://x.test/banner.gif"));
    }

    #[test]
    fn unsupported_options_are_reported() {
        assert!(matches!(
            parse_line("||example.com^$redirect=noopjs"),
            Some(ParsedLine::Unsupported(_))
        ));
        assert!(matches!(
            parse_line("||example.com^$removeparam=utm_source"),
            Some(ParsedLine::Unsupported(_))
        ));
    }

    #[test]
    fn comments_and_cosmetic() {
        assert!(parse_line("! comment").is_none());
        assert!(parse_line("[Adblock Plus 2.0]").is_none());
        assert!(matches!(parse_line("example.com##.ad"), Some(ParsedLine::Cosmetic(_))));
    }

    #[test]
    fn badfilter_canonical_key_ignores_badfilter_flag() {
        let a = net("||x.test^$script");
        let mut b = net("||x.test^$script,badfilter").options.clone();
        b.badfilter = false;
        assert_eq!(a.key, canonical_key(false, "||x.test^", &b));
    }
}
