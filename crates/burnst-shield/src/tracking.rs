//! URL query-parameter hygiene: removes well-known click and analytics
//! identifiers without touching any other parameter (order and encoding are
//! preserved byte-for-byte).

/// Parameters removed wherever they appear.
pub const TRACKING_PARAMS: &[&str] = &[
    "fbclid", "gclid", "gclsrc", "dclid", "gbraid", "wbraid", "msclkid", "twclid", "ttclid", "yclid",
    "igshid", "mc_eid", "mc_cid", "mkt_tok", "vero_id", "vero_conv", "wickedid", "oly_anon_id",
    "oly_enc_id", "rb_clickid", "s_cid", "_hsenc", "_hsmi", "__hssc", "__hstc", "__hsfp", "hsCtaTracking",
    "li_fat_id", "srsltid", "trk", "trkCampaign", "sc_campaign", "sc_channel", "sc_content",
    "sc_medium", "sc_outcome", "sc_geo", "sc_country", "imm_mid", "cmpid", "ncid", "sr_share",
];

/// Parameter prefixes removed wherever they appear (`utm_source`, ...).
pub const TRACKING_PREFIXES: &[&str] = &["utm_", "pk_", "mtm_", "hsa_"];

pub fn is_tracking_param(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    TRACKING_PARAMS.iter().any(|p| p.eq_ignore_ascii_case(&lower))
        || TRACKING_PREFIXES.iter().any(|p| lower.starts_with(p))
}

/// Remove tracking parameters from an absolute URL. The fragment and every
/// other query parameter are preserved exactly. Returns a new string only
/// when something was removed; otherwise returns the input unchanged.
pub fn strip_tracking_params(url: &str) -> String {
    let Some(hash_pos) = url.find('#') else {
        return strip_in(url);
    };
    let (before, fragment) = url.split_at(hash_pos);
    let cleaned = strip_in(before);
    if cleaned == before {
        return url.to_string();
    }
    format!("{cleaned}{fragment}")
}

fn strip_in(url: &str) -> String {
    let Some(q_pos) = url.find('?') else {
        return url.to_string();
    };
    let (base, query) = url.split_at(q_pos);
    let query = &query[1..];
    let mut kept: Vec<&str> = Vec::new();
    let mut removed = false;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let name = pair.split('=').next().unwrap_or(pair);
        // Percent-encoded names (rare) are decoded for the comparison.
        let decoded = percent_decode(name);
        if is_tracking_param(&decoded) {
            removed = true;
            continue;
        }
        kept.push(pair);
    }
    if !removed {
        return url.to_string();
    }
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                out.push((hi * 16 + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_known_params_and_keeps_others() {
        assert_eq!(
            strip_tracking_params("https://news.test/article?id=42&utm_source=newsletter&fbclid=abc&page=2#comments"),
            "https://news.test/article?id=42&page=2#comments"
        );
    }

    #[test]
    fn removes_everything_when_only_trackers() {
        assert_eq!(
            strip_tracking_params("https://news.test/article?utm_medium=email&gclid=xyz"),
            "https://news.test/article"
        );
    }

    #[test]
    fn untouched_urls_are_returned_as_is() {
        let url = "https://news.test/article?b=2&a=1#top";
        assert_eq!(strip_tracking_params(url), url);
        assert_eq!(strip_tracking_params("https://news.test/"), "https://news.test/");
    }

    #[test]
    fn prefix_and_case_insensitive_matching() {
        assert!(is_tracking_param("UTM_Campaign"));
        assert!(is_tracking_param("mtm_campaign"));
        assert!(is_tracking_param("pk_campaign"));
        assert!(!is_tracking_param("utm"));
        assert!(!is_tracking_param("ref"));
        assert_eq!(
            strip_tracking_params("https://shop.test/p?ref=home&mtm_source=mail&x=1"),
            "https://shop.test/p?ref=home&x=1"
        );
    }

    #[test]
    fn encoded_names() {
        assert!(is_tracking_param(&percent_decode("utm%5Fsource")));
        assert_eq!(
            strip_tracking_params("https://a.test/?utm%5Fsource=mail&keep=1"),
            "https://a.test/?keep=1"
        );
    }
}
