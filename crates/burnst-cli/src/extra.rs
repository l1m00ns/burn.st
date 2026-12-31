//! Security & network subcommands: `phish`, `scan`, `vault`, `tor`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use burnst_core::settings::Settings;
use burnst_guard::{analyze_url, defender_scan, quarantine_file, scan_file, RiskLevel, Verdict};
use burnst_net::tor;
use burnst_vault::{generate_password, inspect, password_strength, NewEntry, UnlockedVault, VaultError, VaultOptions};
use zeroize::Zeroizing;

// ─────────────────────────────── phish ───────────────────────────────

pub fn cmd_phish(args: &[String]) -> Result<ExitCode, String> {
    let mut url: Option<&str> = None;
    let mut json = false;
    let mut strict = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "--strict" => strict = true,
            other if other.starts_with('-') => return Err(format!("option inconnue : {other}")),
            other if url.is_none() => url = Some(other),
            other => return Err(format!("argument en trop : {other}")),
        }
    }
    let url = url.ok_or("URL attendue : burnst phish <url>")?;
    let report = analyze_url(url);
    if json {
        println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
    } else {
        println!("URL     : {}", report.url);
        match &report.unicode_host {
            Some(u) => println!("Hôte    : {} (affiché : {})", report.host, u),
            None => println!("Hôte    : {}", report.host),
        }
        println!("Domaine : {}", report.domain);
        println!("Verdict : {} ({}/100) — {}", report.level.label_fr(), report.score, if report.reasons.is_empty() { "aucun signal" } else { "signaux détectés" });
        for r in &report.reasons {
            println!("  - [{}] {} (+{})", r.code, r.message, r.weight);
        }
        println!("Analyse locale et hors ligne : aucun serveur n'a été contacté.");
    }
    if strict && report.level != RiskLevel::Safe {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

// ─────────────────────────────── scan ───────────────────────────────

pub fn cmd_scan(args: &[String]) -> Result<ExitCode, String> {
    let mut file: Option<PathBuf> = None;
    let mut json = false;
    let mut strict = false;
    let mut quarantine: Option<PathBuf> = None;
    let mut defender = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                json = true;
                i += 1;
            }
            "--strict" => {
                strict = true;
                i += 1;
            }
            "--defender" => {
                defender = true;
                i += 1;
            }
            "--quarantine" => {
                let dir = args.get(i + 1).ok_or("--quarantine attend un dossier")?;
                quarantine = Some(PathBuf::from(dir));
                i += 2;
            }
            other if other.starts_with("--") => return Err(format!("option inconnue : {other}")),
            other => {
                if file.is_some() {
                    return Err(format!("argument en trop : {other}"));
                }
                file = Some(PathBuf::from(other));
                i += 1;
            }
        }
    }
    let file = file.ok_or("fichier attendu : burnst scan <fichier>")?;
    let mut report = scan_file(&file)?;
    let mut defender_report = None;
    if defender {
        let d = defender_scan(&file, Duration::from_secs(120))?;
        if d.threat {
            report.findings.push(burnst_guard::Finding {
                code: "defender".into(),
                message: "Microsoft Defender a signalé une menace".into(),
                weight: 200,
            });
            // Re-derive verdict from the added finding.
            report.score = 100;
            report.verdict = Verdict::Malicious;
        }
        defender_report = Some(d);
    }
    let mut quarantined_to: Option<PathBuf> = None;
    if let Some(dir) = &quarantine {
        if report.is_risky() {
            quarantined_to = Some(quarantine_file(&file, dir, &report)?);
        }
    }
    if json {
        let mut value = serde_json::to_value(&report).map_err(|e| e.to_string())?;
        if let Some(q) = &quarantined_to {
            value["quarantined_to"] = serde_json::Value::String(q.display().to_string());
        }
        if let Some(d) = &defender_report {
            value["defender"] = serde_json::to_value(d).map_err(|e| e.to_string())?;
        }
        println!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
    } else {
        println!("Fichier : {}", report.file_name);
        println!("Taille  : {} octet(s)", report.size);
        println!("Type    : {} ({})", report.kind.label_fr(), report.magic);
        println!("SHA-256 : {}", report.sha256);
        println!("Verdict : {} — score {}/100", report.verdict.label_fr(), report.score);
        for f in &report.findings {
            println!("  - [{}] {} (+{})", f.code, f.message, f.weight);
        }
        if !report.embedded_urls.is_empty() {
            println!("URL intégrées :");
            for u in &report.embedded_urls {
                println!("  - {u}");
            }
        }
        if let Some(d) = &defender_report {
            println!("Defender : {} ({})", if d.threat { "MENACE" } else { "aucune menace" }, d.scanner);
        }
        if let Some(q) = &quarantined_to {
            println!("Mis en quarantaine : {}", q.display());
        }
        println!("Analyse statique locale — ne remplace pas un antivirus complet.");
    }
    if strict && matches!(report.verdict, Verdict::Dangerous | Verdict::Malicious) {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

// ─────────────────────────────── vault ───────────────────────────────

fn master_from(args: &[String], env_name: &str) -> Result<Zeroizing<String>, String> {
    if let Some(pos) = args.iter().position(|a| a == "--master") {
        let pw = args.get(pos + 1).ok_or("--master attend un mot de passe")?;
        return Ok(Zeroizing::new(pw.clone()));
    }
    if let Some(pos) = args.iter().position(|a| a == "--master-env") {
        let var = args.get(pos + 1).ok_or("--master-env attend un nom de variable")?;
        let pw = std::env::var(var).map_err(|_| format!("variable d'environnement {var} absente ou non Unicode"))?;
        return Ok(Zeroizing::new(pw));
    }
    std::env::var(env_name)
        .map(Zeroizing::new)
        .map_err(|_| format!("mot de passe maître attendu via --master <mdp>, --master-env <VAR> ou la variable {env_name}"))
}

fn positionals(args: &[String], valued: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if valued.contains(&a.as_str()) {
            i += 2;
            continue;
        }
        if a.starts_with("--") {
            i += 1;
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    out
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|p| args.get(p + 1).cloned())
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn save_vault(vault: &UnlockedVault, path: &Path) -> Result<(), String> {
    vault.save(path).map_err(|e| e.to_string())
}

fn find_entry<'a>(vault: &'a UnlockedVault, needle: &str) -> Result<&'a burnst_vault::PasswordEntry, String> {
    if let Some(e) = vault.entry(needle) {
        return Ok(e);
    }
    let matches: Vec<_> = vault.entries().iter().filter(|e| e.id.starts_with(needle)).collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => Err(format!("aucune entrée avec l'identifiant « {needle} »")),
        _ => Err(format!("« {needle} » correspond à plusieurs entrées ; précisez l'identifiant")),
    }
}

pub fn cmd_vault(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("sous-commande attendue : init | add | list | show | remove | passwd | info | gen | strength".into());
    };
    let rest = &args[1..];
    match sub {
        "gen" => {
            let length = flag_value(rest, "--length")
                .map(|v| v.parse::<usize>().map_err(|_| "--length doit être un entier".to_string()))
                .transpose()?
                .unwrap_or(20);
            println!("{}", generate_password(length));
            Ok(ExitCode::SUCCESS)
        }
        "strength" => {
            let pw = rest.first().ok_or("mot de passe attendu")?;
            let s = password_strength(pw);
            println!("{} ({:.0} bits, score {}/4)", s.label, s.bits, s.score);
            for tip in &s.suggestions {
                println!("  - {tip}");
            }
            Ok(ExitCode::SUCCESS)
        }
        "info" => {
            let path = PathBuf::from(rest.first().ok_or("chemin du coffre attendu")?);
            let info = inspect(&path).map_err(|e| e.to_string())?;
            println!("Coffre   : {}", path.display());
            println!("Format   : {} v{} ({})", burnst_vault::FORMAT_NAME, burnst_vault::FORMAT_VERSION, if info.dpapi { "enveloppe DPAPI" } else { "sans DPAPI" });
            println!("Argon2id : {} Kio, {} passes, {} voie(s)", info.kdf.m_cost_kib, info.kdf.t_cost, info.kdf.p_cost);
            println!("Taille   : {} octet(s)", info.file_size);
            println!("Modifié  : {}", info.updated_at);
            Ok(ExitCode::SUCCESS)
        }
        "init" => {
            let pos = positionals(rest, &["--master", "--master-env"]);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu : burnst vault init <fichier.bvs>")?);
            if path.exists() && !has_flag(rest, "--force") {
                return Err(format!("{} existe déjà (utilisez --force pour l'écraser)", path.display()));
            }
            let master = master_from(rest, "BURNST_MASTER")?;
            let mut options = VaultOptions::default();
            if has_flag(rest, "--no-dpapi") {
                options.dpapi = false;
            }
            let vault = UnlockedVault::create(&path, &master, options).map_err(|e| e.to_string())?;
            println!("Coffre créé : {}", path.display());
            println!(
                "Chiffrement : Argon2id + XChaCha20-Poly1305, enveloppe DPAPI : {}",
                if vault.dpapi_enabled() { "oui" } else { "non" }
            );
            println!("EXPÉRIMENTAL — non audité : conservez une sauvegarde de secours et un mot de passe maître solide.");
            Ok(ExitCode::SUCCESS)
        }
        "add" => {
            let valued = ["--master", "--master-env", "--title", "--username", "--password", "--url", "--notes", "--generate"];
            let pos = positionals(rest, &valued);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu")?);
            let master = master_from(rest, "BURNST_MASTER")?;
            let mut vault = UnlockedVault::unlock(&path, &master).map_err(|e| e.to_string())?;
            let generated = match flag_value(rest, "--generate") {
                Some(v) => {
                    let n = v.parse::<usize>().map_err(|_| "--generate doit être un entier".to_string())?;
                    Some(generate_password(n))
                }
                None => None,
            };
            let password = generated
                .clone()
                .or_else(|| flag_value(rest, "--password"))
                .or_else(|| std::env::var("BURNST_ENTRY_PASSWORD").ok())
                .unwrap_or_default();
            let title = flag_value(rest, "--title").unwrap_or_default();
            let username = flag_value(rest, "--username").unwrap_or_default();
            let url = flag_value(rest, "--url").unwrap_or_default();
            let notes = flag_value(rest, "--notes").unwrap_or_default();
            let favorite = has_flag(rest, "--favorite");
            let id = vault
                .add_entry(NewEntry {
                    title: &title,
                    username: &username,
                    password: &password,
                    url: &url,
                    notes: &notes,
                    favorite,
                })
                .map_err(|e| e.to_string())?;
            save_vault(&vault, &path)?;
            println!("Entrée ajoutée : {id} — {}", if title.trim().is_empty() { "Sans titre" } else { title.trim() });
            if let Some(pw) = generated {
                println!("Mot de passe généré : {pw}");
                println!("Copiez-le maintenant : il n'est plus affiché ensuite.");
            }
            Ok(ExitCode::SUCCESS)
        }
        "list" => {
            let valued = ["--master", "--master-env"];
            let pos = positionals(rest, &valued);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu")?);
            let query = pos.get(1).cloned().unwrap_or_default();
            let master = master_from(rest, "BURNST_MASTER")?;
            let vault = UnlockedVault::unlock(&path, &master).map_err(|e| e.to_string())?;
            let entries = vault.search(&query);
            if entries.is_empty() {
                println!("Aucune entrée.");
            }
            for e in entries {
                println!(
                    "{} {}  {}  {}  {}",
                    &e.id[..8],
                    if e.favorite { "*" } else { " " },
                    e.title,
                    if e.username.is_empty() { "-" } else { &e.username },
                    e.url
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        "show" => {
            let valued = ["--master", "--master-env"];
            let pos = positionals(rest, &valued);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu")?);
            let id = pos.get(1).ok_or("identifiant de l'entrée attendu")?;
            let master = master_from(rest, "BURNST_MASTER")?;
            let vault = UnlockedVault::unlock(&path, &master).map_err(|e| e.to_string())?;
            let e = find_entry(&vault, id)?;
            println!("Identifiant : {}", e.id);
            println!("Titre       : {}", e.title);
            println!("Nom d'utilisateur : {}", e.username);
            println!("URL         : {}", e.url);
            println!("Notes       : {}", e.notes);
            if has_flag(rest, "--reveal") {
                println!("Mot de passe : {}", e.password);
            } else {
                println!("Mot de passe : {} (masqué — --reveal pour l'afficher)", "•".repeat(e.password.chars().count().min(16).max(1)));
            }
            Ok(ExitCode::SUCCESS)
        }
        "remove" => {
            let valued = ["--master", "--master-env"];
            let pos = positionals(rest, &valued);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu")?);
            let id = pos.get(1).ok_or("identifiant de l'entrée attendu")?;
            let master = master_from(rest, "BURNST_MASTER")?;
            let mut vault = UnlockedVault::unlock(&path, &master).map_err(|e| e.to_string())?;
            let full = find_entry(&vault, id)?.id.clone();
            vault.remove_entry(&full);
            save_vault(&vault, &path)?;
            println!("Entrée supprimée : {full}");
            Ok(ExitCode::SUCCESS)
        }
        "passwd" => {
            // Change the master password: burnst vault passwd <fichier> <nouveau> (ancien via master_from).
            let valued = ["--master", "--master-env"];
            let pos = positionals(rest, &valued);
            let path = PathBuf::from(pos.first().ok_or("chemin du coffre attendu")?);
            let new_master = match pos.get(1) {
                Some(v) => Zeroizing::new(v.clone()),
                None => std::env::var("BURNST_NEW_MASTER")
                    .map(Zeroizing::new)
                    .map_err(|_| "nouveau mot de passe maître attendu en argument ou via BURNST_NEW_MASTER".to_string())?,
            };
            let old_master = master_from(rest, "BURNST_MASTER")?;
            match UnlockedVault::change_master_password(&path, &old_master, &new_master) {
                Ok(vault) => {
                    drop(vault);
                    println!("Mot de passe maître changé, nouveau sel et nouvelle clé dérivée.");
                    Ok(ExitCode::SUCCESS)
                }
                Err(VaultError::WrongPassword) => Err("ancien mot de passe maître incorrect ou coffre altéré".into()),
                Err(e) => Err(e.to_string()),
            }
        }
        other => Err(format!("sous-commande vault inconnue : {other}")),
    }
}

// ─────────────────────────────── tor ───────────────────────────────

fn tor_settings_from_args(args: &[String]) -> Result<(burnst_core::settings::TorSettings, PathBuf), String> {
    let mut settings = Settings::default();
    let mut config_dir = default_config_dir();
    if let Some(p) = flag_value(args, "--settings") {
        let path = PathBuf::from(p);
        settings = Settings::load(&path)?;
        if let Some(parent) = path.parent() {
            config_dir = parent.to_path_buf();
        }
    }
    if let Some(host) = flag_value(args, "--host") {
        settings.tor.host = host;
    }
    if let Some(port) = flag_value(args, "--port") {
        settings.tor.port = port.parse().map_err(|_| "--port invalide".to_string())?;
    }
    if let Some(port) = flag_value(args, "--control") {
        settings.tor.control_port = port.parse().map_err(|_| "--control invalide".to_string())?;
    }
    if let Some(pw) = flag_value(args, "--password") {
        settings.tor.control_password = pw;
    }
    if let Some(bin) = flag_value(args, "--binary") {
        settings.tor.tor_binary = bin;
    }
    if has_flag(args, "--launch") {
        settings.tor.launch_tor = true;
    }
    Ok((settings.tor, config_dir))
}

fn default_config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("burnst")
}

pub fn cmd_tor(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("sous-commande attendue : status | connect | new-circuit".into());
    };
    let rest = &args[1..];
    match sub {
        "status" => {
            let (settings, _) = tor_settings_from_args(rest)?;
            let info = tor::probe(&settings);
            println!("SOCKS   : {}:{} — {}", settings.host, settings.port, if info.socks_reachable { "joignable" } else { "injoignable" });
            println!("Contrôle: {}:{} — {}", settings.host, settings.control_port, if info.control_reachable { "joignable" } else { "injoignable" });
            if let Some(p) = info.bootstrapped {
                println!("Bootstrap : {p}% {}", info.summary);
            }
            if !info.circuits.is_empty() {
                println!("Circuits :");
                for c in &info.circuits {
                    println!("  - {c}");
                }
            }
            if let Some(e) = &info.error {
                println!("Note : {e}");
            }
            if !info.socks_reachable {
                println!("Aucun proxy Tor actif. « burnst tor connect --launch » peut démarrer un binaire tor local.");
            }
            Ok(ExitCode::SUCCESS)
        }
        "connect" => {
            let (settings, dir) = tor_settings_from_args(rest)?;
            let result = tor::quick_connect(&settings, &dir)?;
            println!("{}", result.notice);
            if let Some(p) = result.bootstrapped {
                println!("Bootstrap : {p}% {}", result.summary);
            }
            println!("Proxy SOCKS : {}", settings.socks_url());
            Ok(ExitCode::SUCCESS)
        }
        "new-circuit" => {
            let (settings, _) = tor_settings_from_args(rest)?;
            tor::new_circuit(&settings.host, settings.control_port, &settings.control_password)?;
            println!("Nouveau circuit Tor demandé (SIGNAL NEWNYM).");
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("sous-commande tor inconnue : {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positionals_skip_valued_options() {
        let args = vec!["vault.bvs".to_string(), "--title".into(), "Banque".into(), "--favorite".into(), "extra".into()];
        let pos = positionals(&args, &["--title"]);
        assert_eq!(pos, vec!["vault.bvs".to_string(), "extra".to_string()]);
    }

    #[test]
    fn flag_value_and_has_flag() {
        let args = vec!["--length".to_string(), "24".into(), "--json".into()];
        assert_eq!(flag_value(&args, "--length").as_deref(), Some("24"));
        assert!(has_flag(&args, "--json"));
        assert!(!has_flag(&args, "--strict"));
    }
}
