//! Search engines and URL-bar query expansion.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchEngine {
    pub id: String,
    pub name: String,
    /// Short keyword typed in the address bar to force this engine (e.g. `g`).
    pub keyword: String,
    /// Template with `{query}` placeholder.
    pub url_template: String,
    /// Optional suggestions endpoint with `{query}` placeholder.
    #[serde(default)]
    pub suggest_url: Option<String>,
}

impl SearchEngine {
    pub fn search_url(&self, query: &str) -> String {
        self.url_template.replace("{query}", &encode_query(query))
    }
}

pub fn encode_query(query: &str) -> String {
    let mut out = String::with_capacity(query.len() * 3);
    for b in query.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn default_search_engines() -> Vec<SearchEngine> {
    let e = |id: &str, name: &str, keyword: &str, url: &str, suggest: Option<&str>| SearchEngine {
        id: id.into(),
        name: name.into(),
        keyword: keyword.into(),
        url_template: url.into(),
        suggest_url: suggest.map(str::to_string),
    };
    vec![
        e(
            "duckduckgo",
            "DuckDuckGo",
            "ddg",
            "https://duckduckgo.com/?q={query}",
            Some("https://duckduckgo.com/ac/?q={query}&type=list"),
        ),
        e("startpage", "Startpage", "sp", "https://www.startpage.com/sp/search?query={query}", None),
        e("brave", "Brave Search", "br", "https://search.brave.com/search?q={query}", None),
        e("qwant", "Qwant", "qw", "https://www.qwant.com/?q={query}", None),
        e("google", "Google", "g", "https://www.google.com/search?q={query}", None),
        e("bing", "Bing", "b", "https://www.bing.com/search?q={query}", None),
        e("wikipedia", "Wikipédia", "w", "https://fr.wikipedia.org/w/index.php?search={query}", None),
        e("youtube", "YouTube", "yt", "https://www.youtube.com/results?search_query={query}", None),
    ]
}

/// Turn address-bar text into a URL: explicit schemes and dotted hosts are
/// navigated to directly, `keyword query` uses that engine, everything else
/// is searched with the default engine.
pub fn resolve_address_bar(input: &str, default_engine: &SearchEngine, engines: &[SearchEngine]) -> String {
    let input = input.trim();
    if input.is_empty() {
        return String::new();
    }
    // 1. Explicit keyword search: "g rust browser"
    if let Some((first, rest)) = input.split_once(' ') {
        let rest = rest.trim();
        if !rest.is_empty() {
            if let Some(engine) = engines.iter().find(|e| e.keyword.eq_ignore_ascii_case(first)) {
                return engine.search_url(rest);
            }
        }
    }
    // 2. Already a URL with a scheme.
    if let Some(scheme_end) = input.find("://") {
        let scheme = &input[..scheme_end];
        if !scheme.is_empty()
            && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        {
            return input.to_string();
        }
    }
    // 3. browser-internal pages.
    if input.starts_with("burnst://") || input.starts_with("about:") {
        return input.to_string();
    }
    // 4. Looks like a host (no spaces, contains a dot, or localhost[:port]).
    if !input.contains(char::is_whitespace) {
        let host_part = input.split(['/', '?', '#']).next().unwrap_or(input);
        let host_only = host_part.split(':').next().unwrap_or(host_part);
        let looks_like_host = host_only == "localhost"
            || (input.contains('.') && !input.starts_with('.') && !input.ends_with('.')
                && host_only.rsplit('.').next().map_or(false, |tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())));
        if looks_like_host {
            return format!("https://{input}");
        }
    }
    default_engine.search_url(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engines() -> (SearchEngine, Vec<SearchEngine>) {
        let all = default_search_engines();
        let default = all.iter().find(|e| e.id == "duckduckgo").unwrap().clone();
        (default, all)
    }

    #[test]
    fn query_encoding() {
        assert_eq!(encode_query("rust browser"), "rust+browser");
        assert_eq!(encode_query("é&?"), "%C3%A9%26%3F");
    }

    #[test]
    fn address_bar_resolution() {
        let (default, all) = engines();
        assert_eq!(resolve_address_bar("rust servoshell", &default, &all), "https://duckduckgo.com/?q=rust+servoshell");
        assert_eq!(resolve_address_bar("g servo rust", &default, &all), "https://www.google.com/search?q=servo+rust");
        assert_eq!(resolve_address_bar("example.com", &default, &all), "https://example.com");
        assert_eq!(resolve_address_bar("https://example.com/a b", &default, &all), "https://example.com/a b");
        assert_eq!(resolve_address_bar("localhost:8080/x", &default, &all), "https://localhost:8080/x");
        assert_eq!(resolve_address_bar("burnst://settings", &default, &all), "burnst://settings");
        assert_eq!(resolve_address_bar("what is 2+2", &default, &all), "https://duckduckgo.com/?q=what+is+2%2B2");
    }
}
