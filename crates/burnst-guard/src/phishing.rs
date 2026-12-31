//! Local anti-phishing heuristics.
//!
//! Every check is deterministic and offline. The heuristics target the
//! techniques used by the overwhelming majority of credential-phishing kits:
//! look-alike and combosquatted domains, IDN homographs, brand names placed in
//! subdomains or paths, deceptive `user@host` URLs, raw IPs, risky TLDs and
//! redirect wrappers. Scores add up; see [`RiskLevel`].

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RiskLevel {
    Safe,
    Suspicious,
    Dangerous,
}

impl RiskLevel {
    pub fn label_fr(self) -> &'static str {
        match self {
            RiskLevel::Safe => "Sûr",
            RiskLevel::Suspicious => "Suspect",
            RiskLevel::Dangerous => "Dangereux",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub code: String,
    pub message: String,
    pub weight: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhishReport {
    pub url: String,
    /// Hostname as written (punycode preserved).
    pub host: String,
    /// Unicode hostname when it differs from `host`.
    pub unicode_host: Option<String>,
    /// Registrable domain (eTLD+1 as far as the embedded list knows).
    pub domain: String,
    /// 0..=100 risk score.
    pub score: u32,
    pub level: RiskLevel,
    pub reasons: Vec<Finding>,
}

impl PhishReport {
    pub fn is_risky(&self) -> bool {
        self.level != RiskLevel::Safe
    }
}

const SUSPICIOUS_THRESHOLD: u32 = 25;
const DANGEROUS_THRESHOLD: u32 = 60;

struct Brand {
    name: &'static str,
    /// Exact domains operated by the brand (registered or subdomains of them).
    official: &'static [&'static str],
    /// Main registrable label used for edit-distance checks.
    primary: &'static str,
}

const BRANDS: &[Brand] = &[
    Brand { name: "PayPal", official: &["paypal.com", "paypal.fr", "paypal.co.uk", "paypal.de"], primary: "paypal" },
    Brand { name: "Apple", official: &["apple.com", "icloud.com", "apple.co"], primary: "apple" },
    Brand {
        name: "Microsoft",
        official: &[
            "microsoft.com",
            "live.com",
            "outlook.com",
            "office.com",
            "microsoftonline.com",
            "microsoft365.com",
            "msn.com",
            "xbox.com",
            "sharepoint.com",
            "onedrive.com",
            "azure.com",
        ],
        primary: "microsoft",
    },
    Brand {
        name: "Google",
        official: &["google.com", "google.fr", "gmail.com", "youtube.com", "google.co.uk", "google.de"],
        primary: "google",
    },
    Brand {
        name: "Amazon",
        official: &["amazon.com", "amazon.fr", "amazon.co.uk", "amazon.de", "amazon.es", "amazon.it", "amazon.ca", "amazon.nl", "amazon.pl", "amazon.se", "amazon.com.be"],
        primary: "amazon",
    },
    Brand { name: "Netflix", official: &["netflix.com"], primary: "netflix" },
    Brand { name: "Meta", official: &["facebook.com", "fb.com", "instagram.com", "whatsapp.com", "meta.com", "messenger.com"], primary: "facebook" },
    Brand { name: "GitHub", official: &["github.com"], primary: "github" },
    Brand { name: "Steam", official: &["steampowered.com", "steamcommunity.com", "steamgames.com", "valvesoftware.com"], primary: "steampowered" },
    Brand { name: "Discord", official: &["discord.com", "discord.gg", "discordapp.com"], primary: "discord" },
    Brand { name: "Dropbox", official: &["dropbox.com"], primary: "dropbox" },
    Brand { name: "LinkedIn", official: &["linkedin.com"], primary: "linkedin" },
    Brand { name: "X", official: &["x.com", "twitter.com"], primary: "twitter" },
    Brand { name: "TikTok", official: &["tiktok.com"], primary: "tiktok" },
    Brand { name: "Telegram", official: &["telegram.org", "t.me"], primary: "telegram" },
    Brand { name: "Binance", official: &["binance.com"], primary: "binance" },
    Brand { name: "Coinbase", official: &["coinbase.com"], primary: "coinbase" },
    Brand { name: "Ledger", official: &["ledger.com"], primary: "ledger" },
    Brand { name: "MetaMask", official: &["metamask.io"], primary: "metamask" },
    Brand { name: "Airbnb", official: &["airbnb.com", "airbnb.fr", "airbnb.co.uk"], primary: "airbnb" },
    Brand { name: "Booking", official: &["booking.com"], primary: "booking" },
    Brand { name: "DHL", official: &["dhl.com", "dhl.fr", "dhl.de"], primary: "dhl" },
    Brand { name: "Chronopost", official: &["chronopost.fr"], primary: "chronopost" },
    Brand { name: "La Poste", official: &["laposte.fr", "laposte.net"], primary: "laposte" },
    Brand { name: "Colissimo", official: &["colissimo.fr"], primary: "colissimo" },
    Brand { name: "Mondial Relay", official: &["mondialrelay.fr"], primary: "mondialrelay" },
    Brand { name: "Ameli", official: &["ameli.fr"], primary: "ameli" },
    Brand { name: "Impots.gouv", official: &["impots.gouv.fr"], primary: "impots" },
    Brand { name: "CAF", official: &["caf.fr"], primary: "caf" },
    Brand { name: "La Banque Postale", official: &["labanquepostale.fr", "banquepostale.fr"], primary: "labanquepostale" },
    Brand { name: "Credit Agricole", official: &["credit-agricole.fr", "credit-agricole.com"], primary: "credit-agricole" },
    Brand { name: "Societe Generale", official: &["societegenerale.fr", "societegenerale.com"], primary: "societegenerale" },
    Brand { name: "BNP Paribas", official: &["bnpparibas.fr", "bnpparibas.com", "mabanque.bnpparibas"], primary: "bnpparibas" },
    Brand { name: "Credit Mutuel", official: &["creditmutuel.fr"], primary: "creditmutuel" },
    Brand { name: "Caisse d'Epargne", official: &["caisse-epargne.fr"], primary: "caisse-epargne" },
    Brand { name: "Banque Populaire", official: &["banquepopulaire.fr"], primary: "banquepopulaire" },
    Brand { name: "LCL", official: &["lcl.fr"], primary: "lcl" },
    Brand { name: "Fortuneo", official: &["fortuneo.fr"], primary: "fortuneo" },
    Brand { name: "BoursoBank", official: &["boursobank.fr", "boursorama.com"], primary: "boursorama" },
    Brand { name: "Revolut", official: &["revolut.com"], primary: "revolut" },
    Brand { name: "N26", official: &["n26.com"], primary: "n26" },
    Brand { name: "Orange", official: &["orange.fr"], primary: "orange" },
    Brand { name: "Free", official: &["free.fr"], primary: "free" },
    Brand { name: "SFR", official: &["sfr.fr"], primary: "sfr" },
    Brand { name: "Bouygues Telecom", official: &["bouyguestelecom.fr"], primary: "bouyguestelecom" },
    Brand { name: "EDF", official: &["edf.fr"], primary: "edf" },
    Brand { name: "Engie", official: &["engie.fr"], primary: "engie" },
    Brand { name: "SNCF", official: &["sncf.com", "sncf-connect.com", "oui.sncf"], primary: "sncf" },
];

const SUSPICIOUS_HOST_TOKENS: &[&str] = &[
    "login", "signin", "sign-in", "verify", "verification", "secure", "security", "account", "update", "password",
    "wallet", "recover", "unlock", "confirm", "support", "billing", "invoice", "auth", "session", "validate",
];
const SUSPICIOUS_PATH_TOKENS: &[&str] = &[
    "login", "signin", "verify", "account", "password", "wallet", "recover", "unlock", "billing", "payment",
    "identifiez", "connexion", "verification", "motdepasse", "remboursement",
];
const RISKY_TLDS: &[&str] = &[
    ".zip", ".mov", ".top", ".xyz", ".click", ".link", ".gq", ".tk", ".ml", ".cf", ".work", ".rest", ".cam",
    ".buzz", ".icu", ".sbs", ".cfd", ".monster", ".quest", ".lol", ".autos", ".bond", ".cyou", ".shop", ".store",
];
const REDIRECT_PARAMS: &[&str] = &["url=", "redirect=", "next=", "continue=", "return=", "returnurl=", "goto=", "target=", "dest="];

/// Analyse a URL and return a scored report. Non-HTTP(S) URLs are reported safe.
pub fn analyze_url(raw: &str) -> PhishReport {
    let trimmed = raw.trim();
    let mut report = PhishReport {
        url: trimmed.to_string(),
        host: String::new(),
        unicode_host: None,
        domain: String::new(),
        score: 0,
        level: RiskLevel::Safe,
        reasons: Vec::new(),
    };
    let parsed = match url::Url::parse(trimmed) {
        Ok(u) => u,
        Err(_) => {
            if trimmed.contains("://") || trimmed.to_lowercase().starts_with("http") {
                push(&mut report, "url-illegible", "URL illisible ou mal formée", 20);
            }
            finalize(&mut report);
            return report;
        }
    };
    let scheme = parsed.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return report;
    }
    let Some(host_raw) = parsed.host_str() else {
        finalize(&mut report);
        return report;
    };
    let host = host_raw.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        finalize(&mut report);
        return report;
    }
    report.host = host.clone();

    // Unicode form of the host (punycode decoded), used for IDN checks and display.
    let (decoded, idna_res) = idna::domain_to_unicode(&host);
    let has_non_ascii = decoded.chars().any(|c| !c.is_ascii());
    if has_non_ascii && decoded.to_lowercase() != host {
        report.unicode_host = Some(decoded.clone());
    }

    let is_ip = host.parse::<IpAddr>().is_ok() || burnst_shield::registrable_domain(&host) == host && host.chars().all(|c| c.is_ascii_digit() || c == '.');
    if is_ip {
        push(&mut report, "ip-litterale", "Adresse IP brute au lieu d'un nom de domaine", 30);
    }
    let domain = burnst_shield::registrable_domain(&host);
    report.domain = domain.clone();

    // Transport.
    if scheme == "http" {
        push(&mut report, "http-clair", "Connexion non chiffrée (HTTP)", 12);
    }
    if let Some(port) = parsed.port() {
        if port != 80 && port != 443 {
            push(&mut report, "port-inhabituel", &format!("Port non standard ({port})"), 8);
        }
    }

    // Deceptive userinfo: https://paypal.com@evil.example/...
    if !parsed.username().is_empty() || parsed.password().is_some() {
        push(
            &mut report,
            "userinfo-trompeur",
            "Identifiants placés avant le @ : le vrai site est celui qui suit le @",
            55,
        );
    }

    let path = parsed.path().to_lowercase();
    let query = parsed.query().unwrap_or("").to_lowercase();
    let host_no_ip_brand_scan = !is_ip;

    // IDN / homographs.
    if has_non_ascii || idna_res.is_err() {
        let labels: Vec<&str> = decoded.split('.').collect();
        for label in &labels {
            let has_latin = label.chars().any(|c| matches!(c, 'a'..='z' | 'A'..='Z'));
            let has_cyrillic = label.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
            let has_greek = label.chars().any(|c| ('\u{0370}'..='\u{03FF}').contains(&c));
            if has_latin && (has_cyrillic || has_greek) {
                push(
                    &mut report,
                    "scripts-mixtes",
                    &format!("Mélange de scripts dans « {label} » (attaque par homoglyphes)"),
                    55,
                );
                break;
            }
        }
        if report.unicode_host.is_some() && !report.unicode_host.as_deref().unwrap_or("").is_ascii() {
            push(&mut report, "idn", "Nom de domaine internationalisé (punycode) à vérifier", 10);
        }
    }

    // Brand checks.
    if host_no_ip_brand_scan {
        check_brands(&mut report, &host, &domain, &path, &decoded);
    }

    // Host structure.
    if !is_ip {
        let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
        if labels.len() >= 5 {
            push(&mut report, "sous-domaines", "Nombre inhabituel de sous-domaines", 8);
        }
        let reg_label = domain.split('.').next().unwrap_or("");
        let hyphens = reg_label.matches('-').count();
        if hyphens >= 2 {
            push(&mut report, "tirets", "Nom de domaine composé de nombreux tirets", 6);
        }
        if host.len() > 45 {
            push(&mut report, "host-long", "Nom d'hôte anormalement long", 6);
        }
        let digit_count = reg_label.chars().filter(|c| c.is_ascii_digit()).count();
        if digit_count >= 4 && digit_count * 3 >= reg_label.len() {
            push(&mut report, "domaine-numerique", "Domaine essentiellement numérique", 8);
        }
        let mut token_hits: Vec<&str> = Vec::new();
        for token in SUSPICIOUS_HOST_TOKENS {
            let in_host = labels.iter().any(|l| l.split('-').any(|part| part == *token));
            let in_path = path.split(['/', '-', '_', '.']).any(|part| part == *token);
            if in_host || (in_path && *token != "auth" && *token != "session") {
                if !token_hits.contains(token) {
                    token_hits.push(token);
                }
            }
        }
        if !token_hits.is_empty() {
            let weight = (token_hits.len() as i32 * 8).min(16);
            push(
                &mut report,
                "mots-cles",
                &format!("Mots-clés de connexion dans l'URL : {}", token_hits.join(", ")),
                weight,
            );
        }
        if scheme == "http" && token_hits.iter().any(|t| SUSPICIOUS_PATH_TOKENS.contains(t)) {
            push(&mut report, "http-login", "Page de connexion servie en clair (HTTP)", 10);
        }
        // Risky TLD.
        for tld in RISKY_TLDS {
            if domain.ends_with(tld) && !is_official_domain(&domain) {
                push(&mut report, "tld-risque", &format!("Extension de domaine à fort taux d'abus ({tld})"), 12);
                break;
            }
        }
        // Redirect wrappers.
        let lower_url = trimmed.to_lowercase();
        let redirect_hit = REDIRECT_PARAMS.iter().any(|p| {
            lower_url.contains(p) && (query.contains("http") || query.contains("%3a%2f%2f") || lower_url.contains("=//"))
        });
        if redirect_hit && report.reasons.iter().any(|r| r.code == "mots-cles" || r.weight > 0 && r.code != "http-clair") {
            push(&mut report, "redirection", "Redirection vers une autre destination encodée dans l'URL", 12);
        }
        if trimmed.len() > 140 {
            push(&mut report, "url-longue", "URL très longue (obfuscation possible)", 5);
        }
    }

    // Lower reasonable doubts when the domain really belongs to a known brand.
    if is_official_domain(&domain) || is_official_host(&host) {
        // Official domains never get structural penalties beyond transport.
        report.reasons.retain(|r| {
            matches!(r.code.as_str(), "http-clair" | "port-inhabituel" | "ip-litterale")
        });
    }

    finalize(&mut report);
    report
}

/// Score the single strongest brand-related signal. Only one is reported so a
/// URL cannot pile up brand points from several unrelated brands.
fn check_brands(report: &mut PhishReport, host: &str, domain: &str, path: &str, decoded: &str) {
    if is_official_host(host) {
        return;
    }
    let reg_label = domain.split('.').next().unwrap_or("");
    let reg_skeleton = skeleton(reg_label);
    let decoded_skeleton = skeleton(&decoded.to_lowercase());
    let host_skeleton = skeleton(host);
    let idn_differs = decoded_skeleton != host_skeleton;
    // Subdomain part only: labels left of the registrable domain.
    let subdomain = host.strip_suffix(domain).unwrap_or("").trim_end_matches('.');
    let sub_tokens: Vec<String> = subdomain
        .split(['.', '-', '_'])
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    let path_tokens: Vec<&str> = path.split(['/', '-', '_', '.']).filter(|s| !s.is_empty()).collect();
    let reg_tokens: Vec<&str> = reg_label.split(['-', '_']).filter(|s| !s.is_empty()).collect();

    let mut best: Option<(i32, &'static str, String)> = None;
    let mut consider = |weight: i32, code: &'static str, detail: String| {
        if best.as_ref().map(|b| weight > b.0).unwrap_or(true) {
            best = Some((weight, code, detail));
        }
    };

    for brand in BRANDS {
        let primary_skel = skeleton(brand.primary);
        let name_skel = skeleton(&brand.name.to_lowercase().replace(' ', ""));
        let brand_lower = brand.name.to_lowercase().replace(' ', "");

        // 1. Exact look-alike of the registrable label or one of its
        //    hyphen-separated tokens (paypa1.com, g00gle-verify.com, apple.xyz).
        //    Short brand names (< 5 letters once folded) are skipped here
        //    because they collide with ordinary dictionary words.
        for skel in [primary_skel.as_str(), name_skel.as_str()] {
            if skel.len() >= 5 {
                let matches_label = reg_skeleton == skel || reg_tokens.iter().any(|t| skeleton(t) == skel);
                let idn_lookalike = idn_differs && decoded_skeleton.split(['.', '-', '_']).any(|t| t == skel);
                if matches_label || idn_lookalike {
                    consider(
                        62,
                        "marque-usurpee",
                        format!("Utilise l'apparence de la marque {} sur un domaine qui n'est pas le sien", brand.name),
                    );
                    break;
                }
            }
        }

        // 2. Full brand token placed in a subdomain or in the path of an
        //    unrelated domain (paypal.evil.example, evil.example/apple/...).
        let sub_match = sub_tokens
            .iter()
            .any(|t| (brand.primary.len() >= 3 && t == brand.primary) || (brand_lower.len() >= 3 && t == &brand_lower));
        if sub_match {
            consider(
                48,
                "marque-sous-domaine",
                format!("Place la marque {} dans un sous-domaine d'un autre domaine", brand.name),
            );
        }
        let path_match = path_tokens
            .iter()
            .any(|t| (brand.primary.len() >= 4 && *t == brand.primary) || (brand_lower.len() >= 4 && *t == brand_lower));
        if path_match {
            consider(
                34,
                "marque-chemin",
                format!("Place la marque {} dans le chemin d'un site qui n'est pas le sien", brand.name),
            );
        }

        // 3. One or two edits away from the official primary label
        //    (paypall.com, amazom.com, faceb00k.net handled above).
        if reg_label.len() >= 4 && !is_official_domain(domain) {
            let primary = brand.primary;
            let max_dist = if primary.len() >= 10 {
                2
            } else if primary.len() >= 5 {
                1
            } else {
                0
            };
            if max_dist > 0 && reg_label != primary {
                let dist = levenshtein(reg_label, primary);
                if dist > 0 && dist <= max_dist && (reg_label.len() as i32 - primary.len() as i32).abs() <= max_dist as i32 {
                    consider(
                        58,
                        "domaine-ressemblant",
                        format!("Domaine très proche de {} (écart de {dist} caractère(s))", primary),
                    );
                }
            }
        }
    }
    if let Some((weight, code, detail)) = best {
        push(report, code, &detail, weight);
    }
}

fn is_official_domain(domain: &str) -> bool {
    let domain = domain.trim_start_matches("www.");
    BRANDS.iter().any(|b| {
        b.official.iter().any(|official| {
            let off = official.trim_start_matches("www.");
            domain == off || domain.ends_with(&format!(".{off}"))
        })
    })
}

fn is_official_host(host: &str) -> bool {
    BRANDS.iter().any(|b| {
        b.official.iter().any(|official| {
            let off = official.trim_start_matches("www.");
            host == off || host.ends_with(&format!(".{off}"))
        })
    })
}

fn push(report: &mut PhishReport, code: &str, message: &str, weight: i32) {
    if report.reasons.iter().any(|r| r.code == code) {
        return;
    }
    report.reasons.push(Finding {
        code: code.to_string(),
        message: message.to_string(),
        weight,
    });
}

fn finalize(report: &mut PhishReport) {
    let total: i32 = report.reasons.iter().map(|r| r.weight).sum();
    report.score = total.clamp(0, 100) as u32;
    report.level = if report.score >= DANGEROUS_THRESHOLD {
        RiskLevel::Dangerous
    } else if report.score >= SUSPICIOUS_THRESHOLD {
        RiskLevel::Suspicious
    } else {
        RiskLevel::Safe
    };
}

/// Map common Cyrillic/Greek look-alikes and leet substitutions to a Latin
/// skeleton used only for brand comparisons.
fn skeleton(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            // Cyrillic
            'а' => 'a', 'в' => 'b', 'е' => 'e', 'ё' => 'e', 'к' => 'k', 'м' => 'm', 'н' => 'h', 'о' => 'o',
            'р' => 'p', 'с' => 'c', 'т' => 't', 'у' => 'y', 'х' => 'x', 'ѕ' => 's', 'і' => 'i', 'ї' => 'i',
            'ј' => 'j', 'ԁ' => 'd', 'һ' => 'h', 'ӏ' => 'l', 'ԛ' => 'q', 'ԝ' => 'w', 'г' => 'r', 'п' => 'n',
            'и' => 'u', 'ц' => 'u', 'ш' => 'w', 'щ' => 'w', 'ь' => 'b', 'ъ' => 'b', 'я' => 'r', 'ф' => 'f',
            'з' => '3', 'ч' => '4', 'б' => '6', 'д' => 'd', 'ж' => 'x', 'л' => 'n', 'э' => 'e', 'ю' => 'u',
            // Greek
            'α' => 'a', 'β' => 'b', 'γ' => 'y', 'δ' => 'd', 'ε' => 'e', 'ζ' => 'z', 'η' => 'n', 'θ' => 'o',
            'ι' => 'i', 'κ' => 'k', 'λ' => 'l', 'μ' => 'u', 'ν' => 'v', 'ξ' => 'x', 'ο' => 'o', 'π' => 'n',
            'ρ' => 'p', 'σ' => 'o', 'ς' => 'c', 'τ' => 't', 'υ' => 'u', 'φ' => 'f', 'χ' => 'x', 'ψ' => 'w', 'ω' => 'w',
            // Leet digits
            '0' => 'o', '1' => 'l', '3' => 'e', '4' => 'a', '5' => 's', '7' => 't', '8' => 'b', '9' => 'g',
            other => other,
        };
        out.push(mapped);
    }
    // Multi-character look-alikes.
    out = out.replace("rn", "m").replace("vv", "w").replace("cl", "d");
    // "1" was mapped to "l"; brands containing "i" (like paypal? no; icloud?) tolerate both.
    out
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_domains_are_safe() {
        for url in [
            "https://www.paypal.com/signin",
            "https://accounts.google.com/ServiceLogin",
            "https://github.com/login",
            "https://www.amazon.fr/ap/signin",
            "https://impots.gouv.fr/",
            "https://www.impots.gouv.fr/particular/",
            "https://www.labanquepostale.fr/",
            "https://login.live.com/",
        ] {
            let r = analyze_url(url);
            assert_eq!(r.level, RiskLevel::Safe, "{url} -> {r:?}");
        }
    }

    #[test]
    fn obvious_lookalikes_are_dangerous() {
        for url in [
            "https://paypa1-secure-login.xyz/verify",
            "http://paypal-secure-account.top/login",
            "https://g00gle-verify.com/account",
            "https://apple-support-verify.top/",
            "https://paypal.com@evil.example/login",
            "https://xn--80ak6aa92e.com/",
            "https://paypall.com/signin",
            "https://rnicrosoft-login.xyz/",
        ] {
            let r = analyze_url(url);
            assert_eq!(r.level, RiskLevel::Dangerous, "{url} -> {r:?}");
        }
    }

    #[test]
    fn brand_in_subdomain_or_path_is_flagged() {
        let r = analyze_url("https://google.com.evil.co/login");
        assert!(r.is_risky(), "{r:?}");
        let r = analyze_url("https://secure.example.org/paypal/login");
        assert!(r.is_risky(), "{r:?}");
    }

    #[test]
    fn raw_ip_and_http_login_flagged() {
        let r = analyze_url("http://192.168.1.20/login");
        assert!(r.is_risky(), "{r:?}");
        assert!(r.reasons.iter().any(|f| f.code == "ip-litterale"));
        let r = analyze_url("http://example.com/");
        assert_eq!(r.level, RiskLevel::Safe);
    }

    #[test]
    fn non_web_schemes_ignored() {
        for url in ["about:blank", "burnst://start", "file:///C:/x", "javascript:alert(1)", "data:text/html,x"] {
            let r = analyze_url(url);
            assert_eq!(r.level, RiskLevel::Safe, "{url}");
            assert_eq!(r.score, 0);
        }
    }

    #[test]
    fn score_is_capped() {
        let r = analyze_url("http://paypa1-secure-login.xyz/verify?redirect=https://paypal.com");
        assert!(r.score <= 100);
        assert!(r.score >= 60);
    }
}
