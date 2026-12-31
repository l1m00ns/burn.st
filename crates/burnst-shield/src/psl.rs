//! Small, dependency-free approximation of the Public Suffix List.
//!
//! The real PSL has ~10k entries; Burn.st ships the most common multi-label
//! suffixes and falls back to "last two labels" for everything else. This is
//! enough to decide first-party vs third-party for the vast majority of the
//! web and is documented as an approximation rather than a complete PSL.

/// Multi-label public suffixes (eTLD+1 needs three labels instead of two).
const MULTI_LABEL_SUFFIXES: &[&str] = &[
    // United Kingdom
    "co.uk", "org.uk", "ac.uk", "gov.uk", "me.uk", "net.uk", "ltd.uk", "plc.uk", "sch.uk",
    // Australia / New Zealand
    "com.au", "net.au", "org.au", "edu.au", "gov.au", "id.au", "co.nz", "net.nz", "org.nz",
    "govt.nz", "ac.nz",
    // Brazil / Portugal
    "com.br", "net.br", "org.br", "gov.br", "edu.br", "com.pt", "org.pt",
    // Asia
    "com.cn", "net.cn", "org.cn", "gov.cn", "edu.cn", "co.jp", "ne.jp", "or.jp", "ac.jp",
    "go.jp", "ed.jp", "co.kr", "or.kr", "go.kr", "ac.kr", "com.tw", "org.tw", "net.tw",
    "edu.tw", "gov.tw", "com.hk", "org.hk", "net.hk", "edu.hk", "gov.hk", "com.sg", "org.sg",
    "net.sg", "edu.sg", "gov.sg", "com.my", "org.my", "net.my", "com.ph", "org.ph", "net.ph",
    "co.in", "net.in", "org.in", "gen.in", "firm.in", "ind.in", "ac.in", "edu.in", "gov.in",
    "co.th", "or.th", "ac.th", "go.th", "com.vn", "org.vn", "net.vn", "edu.vn", "gov.vn",
    "com.pk", "org.pk", "net.pk", "com.bd", "org.bd", "com.kh", "com.mm", "com.np",
    // Middle East / Africa
    "co.il", "org.il", "ac.il", "gov.il", "com.tr", "org.tr", "net.tr", "gov.tr", "edu.tr",
    "com.sa", "org.sa", "net.sa", "gov.sa", "com.eg", "org.eg", "com.ng", "org.ng", "co.za",
    "org.za", "gov.za", "ac.za", "co.ke", "com.ma", "co.ae", "com.qa", "com.kw",
    // Americas
    "com.mx", "org.mx", "gob.mx", "com.ar", "org.ar", "com.co", "com.pe", "com.ve", "com.ec",
    "com.uy", "com.bo", "com.py", "com.do", "com.gt", "com.cr", "com.pa", "com.sv",
    // Europe
    "com.ua", "org.ua", "net.ua", "gov.ua", "com.pl", "net.pl", "org.pl", "com.ru", "org.ru",
    "com.es", "org.es", "com.fr", "asso.fr", "com.de", "com.it", "com.gr", "com.ro",
    "com.hu", "com.cz", "com.sk", "com.hr", "com.ba", "com.rs", "com.mk", "com.al",
    "co.at", "or.at", "com.be", "com.nl", "com.se", "com.dk", "com.no", "com.fi", "com.is",
    "com.ee", "com.lv", "com.lt", "com.by", "com.kz", "com.az", "com.ge", "com.am",
    // Popular private suffixes / hosting platforms
    "github.io", "gitlab.io", "netlify.app", "vercel.app", "pages.dev", "workers.dev",
    "blogspot.com", "appspot.com", "herokuapp.com", "firebaseapp.com", "web.app",
    "azurewebsites.net", "cloudfront.net", "s3.amazonaws.com", "fly.dev", "onrender.com",
    "railway.app", "glitch.me", "repl.co", "now.sh", "surge.sh", "readthedocs.io",
];

/// Extract the lowercase hostname from an absolute URL (`scheme://host/...`).
pub fn host_from_url(url: &str) -> Option<String> {
    let lower = url.trim();
    let scheme_end = lower.find("://")?;
    let scheme = &lower[..scheme_end];
    if scheme.is_empty() || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)) {
        return None;
    }
    let rest = &lower[scheme_end + 3..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    // strip userinfo
    let hostport = match authority.rfind('@') {
        Some(i) => &authority[i + 1..],
        None => authority,
    };
    let host = if hostport.starts_with('[') {
        // IPv6 literal
        let end = hostport.find(']')?;
        &hostport[..=end]
    } else {
        match hostport.rfind(':') {
            Some(i) if hostport[i + 1..].chars().all(|c| c.is_ascii_digit()) => &hostport[..i],
            _ => hostport,
        }
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    Some(host)
}

fn is_ip_literal(host: &str) -> bool {
    if host.starts_with('[') {
        return true;
    }
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }
    host.contains(':')
}

/// Return the registrable domain (eTLD+1 approximation) of a hostname.
pub fn registrable_domain(host: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || is_ip_literal(&host) {
        return host;
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() <= 2 {
        return host;
    }
    let last_two = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    let label_count = if MULTI_LABEL_SUFFIXES.contains(&last_two.as_str()) {
        3
    } else {
        2
    };
    if labels.len() <= label_count {
        return host;
    }
    labels[labels.len() - label_count..].join(".")
}

/// True when the request URL is third-party relative to the source (page) URL.
/// If either URL has no host, the request is treated as first-party.
pub fn is_third_party(request_url: &str, source_url: &str) -> bool {
    match (host_from_url(request_url), host_from_url(source_url)) {
        (Some(req), Some(src)) => registrable_domain(&req) != registrable_domain(&src),
        _ => false,
    }
}

/// Split a hostname into its labels, lowercased.
pub fn host_labels(host: &str) -> Vec<&str> {
    host.trim_end_matches('.').split('.').filter(|s| !s.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert_eq!(host_from_url("https://Sub.Example.COM:8443/a?b").as_deref(), Some("sub.example.com"));
        assert_eq!(host_from_url("https://user:pw@example.com/x").as_deref(), Some("example.com"));
        assert_eq!(host_from_url("http://[::1]:8080/").as_deref(), Some("[::1]"));
        assert_eq!(host_from_url("about:blank"), None);
    }

    #[test]
    fn etld_plus_one() {
        assert_eq!(registrable_domain("static.ads.example.co.uk"), "example.co.uk");
        assert_eq!(registrable_domain("a.b.example.com"), "example.com");
        assert_eq!(registrable_domain("example.com"), "example.com");
        assert_eq!(registrable_domain("user.github.io"), "user.github.io");
        assert_eq!(registrable_domain("a.user.github.io"), "user.github.io");
    }

    #[test]
    fn parties() {
        assert!(!is_third_party("https://cdn.example.com/a.js", "https://www.example.com/"));
        assert!(is_third_party("https://tracker.example.net/a.js", "https://www.example.com/"));
        assert!(is_third_party("https://ads.other.co.uk/a", "https://shop.co.uk/"));
    }
}
