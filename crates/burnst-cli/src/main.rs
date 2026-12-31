//! `burnst` — command-line toolbox for Burn.st.

mod extra;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use burnst_core::{Settings, ACTIONS};
use burnst_ext::ConversionReport;
use burnst_shield::{
    strip_tracking_params, ListStats, Request, ResourceType, Shield, Verdict, DEFAULT_BLOCKLIST,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
burnst — boîte à outils en ligne de commande de Burn.st

USAGE :
    burnst <commande> [options]

COMMANDES :
    info                                Informations sur les modules Burn.st
    settings init [--path <fichier>]    Écrit les réglages par défaut (--print pour la sortie standard)
    settings check <fichier>            Valide un fichier de réglages
    shield check <url> [options]        Teste une URL contre des listes de filtres
        --source <url>                  Page d'origine (détermine tiers / première partie)
        --type <type>                   document|subdocument|script|image|stylesheet|font|media|
                                        xmlhttprequest|websocket|ping|object|other (défaut: document)
        --list <fichier>                Liste EasyList/ABP (répétable)
        --hosts <fichier>               Fichier hosts (répétable)
        --no-builtin                    Ne pas charger la liste de base intégrée
        --stats                         Afficher les statistiques de chargement
    shield stats <fichier>... [--hosts] Statistiques d'une ou plusieurs listes
    shield clean-url <url>              Supprime les paramètres de suivi (utm_*, fbclid, ...)
    ext inspect <manifest.json>         Normalise et affiche un manifeste d'extension
    ext convert <source> <dest> [--strict]
                                        Convertit une extension Chrome/Firefox en paquet Burn.st
    phish <url> [--json] [--strict]     Analyse anti-hameçonnage locale d'une URL
    scan <fichier> [--json] [--strict] [--quarantine <dossier>] [--defender]
                                        Analyse un téléchargement (statique, locale, hors ligne)
    vault init <fichier> [--no-dpapi] [--force]
                                        Crée un coffre de mots de passe chiffré
        (mot de passe maître via --master <mdp>, --master-env <VAR> ou BURNST_MASTER)
    vault add <fichier> --title T [--username U] [--password P | --generate N]
                        [--url URL] [--notes N] [--favorite]
    vault list <fichier> [recherche]    Liste les entrées (mot de passe maître requis)
    vault show <fichier> <id> [--reveal] Affiche une entrée (mot de passe masqué par défaut)
    vault remove <fichier> <id>         Supprime une entrée
    vault passwd <fichier> <nouveau>    Change le mot de passe maître (ancien via BURNST_MASTER)
    vault info <fichier>                Métadonnées du coffre sans le déverrouiller
    vault gen [--length N]              Génère un mot de passe aléatoire (CSPRNG)
    vault strength <mdp>                Estime la force d'un mot de passe
    tor status|connect|new-circuit [options]
        --settings <fichier>            Réglages Burn.st (section tor)
        --host H --port P --control P --password MDP --launch --binary CHEMIN
    help                                Affiche cette aide
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("erreur : {message}");
            eprintln!("Utilisez « burnst help » pour l'aide.");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(command) = args.first().map(String::as_str) else {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    };
    let rest = &args[1..];
    match command {
        "help" | "-h" | "--help" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" | "version" => {
            println!("burnst {VERSION}");
            Ok(ExitCode::SUCCESS)
        }
        "info" => cmd_info(),
        "settings" => cmd_settings(rest),
        "shield" => cmd_shield(rest),
        "ext" => cmd_ext(rest),
        "phish" => extra::cmd_phish(rest),
        "scan" => extra::cmd_scan(rest),
        "vault" => extra::cmd_vault(rest),
        "tor" => extra::cmd_tor(rest),
        other => Err(format!("commande inconnue : {other}")),
    }
}

fn cmd_info() -> Result<ExitCode, String> {
    println!("Burn.st {VERSION} — boîte à outils");
    println!("  burnst-core   {} : réglages, thèmes, moteurs de recherche", env!("CARGO_PKG_VERSION"));
    println!("  burnst-shield {} : bloqueur de publicités/traqueurs (listes ABP/uBO, hosts, cosmétique)", env!("CARGO_PKG_VERSION"));
    println!("  burnst-ext    {} : convertisseur d'extensions Chrome/Firefox", env!("CARGO_PKG_VERSION"));
    println!("  burnst-vault  {} : coffre de mots de passe (Argon2id + XChaCha20-Poly1305, DPAPI)", env!("CARGO_PKG_VERSION"));
    println!("  burnst-guard  {} : anti-hameçonnage local, analyse de téléchargements, pont Defender", env!("CARGO_PKG_VERSION"));
    println!("  burnst-net    {} : client de contrôle Tor, sonde SOCKS, lancement du démon", env!("CARGO_PKG_VERSION"));
    println!("  actions clavier connues : {}", ACTIONS.len());
    println!("  types de ressources      : {}", ResourceType::ALL.len());
    let mut shield = Shield::new();
    shield.add_filter_list(DEFAULT_BLOCKLIST);
    let s = shield.stats();
    println!(
        "  liste intégrée           : {} règles réseau, {} règles cosmétiques",
        s.network_rules, s.cosmetic_rules
    );
    Ok(ExitCode::SUCCESS)
}

fn cmd_settings(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("sous-commande attendue : init | check".into());
    };
    let rest = &args[1..];
    match sub {
        "init" => {
            let mut path: Option<PathBuf> = None;
            let mut print_only = false;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--path" => {
                        path = Some(PathBuf::from(rest.get(i + 1).ok_or("--path attend un fichier")?));
                        i += 2;
                    }
                    "--print" => {
                        print_only = true;
                        i += 1;
                    }
                    other => return Err(format!("option inconnue : {other}")),
                }
            }
            let settings = Settings::default();
            if print_only || path.is_none() {
                println!("{}", serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?);
                if print_only {
                    return Ok(ExitCode::SUCCESS);
                }
            }
            let path = path.unwrap_or_else(default_settings_path);
            settings.save(&path)?;
            println!("Réglages par défaut écrits dans {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        "check" => {
            let file = rest.first().ok_or("fichier de réglages attendu")?;
            let mut settings = Settings::load(Path::new(file))?;
            settings.normalize();
            settings.save(Path::new(file))?;
            let warnings = settings.validate();
            println!("Thème            : {} (accent {})", settings.appearance.theme, settings.appearance.accent_color);
            println!("Moteur par défaut: {}", settings.default_search_engine);
            println!("Protection       : {}", settings.shield.level.as_str());
            println!("Listes de filtres: {}", settings.shield.lists.iter().filter(|l| l.enabled).count());
            println!("Exceptions       : {}", settings.site_exceptions.len());
            if warnings.is_empty() {
                println!("Aucun avertissement : réglages valides.");
                Ok(ExitCode::SUCCESS)
            } else {
                for w in &warnings {
                    println!("- avertissement : {w}");
                }
                Ok(ExitCode::from(1))
            }
        }
        other => Err(format!("sous-commande settings inconnue : {other}")),
    }
}

fn default_settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("burnst").join("settings.json")
}

fn parse_resource_type(s: &str) -> Result<ResourceType, String> {
    match s.to_ascii_lowercase().as_str() {
        "document" | "doc" => Ok(ResourceType::Document),
        "subdocument" | "frame" => Ok(ResourceType::Subdocument),
        "script" => Ok(ResourceType::Script),
        "image" => Ok(ResourceType::Image),
        "stylesheet" | "css" => Ok(ResourceType::Stylesheet),
        "font" => Ok(ResourceType::Font),
        "media" => Ok(ResourceType::Media),
        "xmlhttprequest" | "xhr" => Ok(ResourceType::XmlHttpRequest),
        "websocket" => Ok(ResourceType::Websocket),
        "ping" | "beacon" => Ok(ResourceType::Ping),
        "object" => Ok(ResourceType::Object),
        "other" => Ok(ResourceType::Other),
        other => Err(format!("type de ressource inconnu : {other}")),
    }
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn cmd_shield(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("sous-commande attendue : check | stats | clean-url".into());
    };
    let rest = &args[1..];
    match sub {
        "check" => {
            let mut url: Option<String> = None;
            let mut source = String::new();
            let mut resource_type = ResourceType::Document;
            let mut lists: Vec<PathBuf> = Vec::new();
            let mut hosts: Vec<PathBuf> = Vec::new();
            let mut builtin = true;
            let mut show_stats = false;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--source" => {
                        source = rest.get(i + 1).ok_or("--source attend une URL")?.clone();
                        i += 2;
                    }
                    "--type" => {
                        resource_type = parse_resource_type(rest.get(i + 1).ok_or("--type attend une valeur")?)?;
                        i += 2;
                    }
                    "--list" => {
                        lists.push(PathBuf::from(rest.get(i + 1).ok_or("--list attend un fichier")?));
                        i += 2;
                    }
                    "--hosts" => {
                        hosts.push(PathBuf::from(rest.get(i + 1).ok_or("--hosts attend un fichier")?));
                        i += 2;
                    }
                    "--no-builtin" => {
                        builtin = false;
                        i += 1;
                    }
                    "--stats" => {
                        show_stats = true;
                        i += 1;
                    }
                    value if url.is_none() && !value.starts_with("--") => {
                        url = Some(value.to_string());
                        i += 1;
                    }
                    other => return Err(format!("argument inconnu : {other}")),
                }
            }
            let url = url.ok_or("URL attendue")?;
            let mut shield = Shield::new();
            if builtin {
                shield.add_filter_list(DEFAULT_BLOCKLIST);
            }
            for path in &lists {
                shield.add_filter_list(&read_text(path)?);
            }
            for path in &hosts {
                shield.add_hosts(&read_text(path)?);
            }
            let verdict = shield.check(&Request::new(&url, &source, resource_type));
            match &verdict {
                Verdict::Block { rule } => {
                    println!("BLOQUÉ   {url}");
                    println!("  règle  : {rule}");
                }
                Verdict::Allow { exception } => {
                    println!("AUTORISÉ {url}");
                    println!("  exception : {exception}");
                }
                Verdict::NoMatch => println!("AUCUNE RÈGLE {url}"),
            }
            if show_stats {
                print_shield_stats(shield.stats());
            }
            if !matches!(verdict, Verdict::NoMatch) {
                println!("  type   : {} | source : {}", resource_type.as_str(), if source.is_empty() { "(aucune)" } else { &source });
            }
            Ok(ExitCode::SUCCESS)
        }
        "stats" => {
            let mut hosts_mode = false;
            let mut paths: Vec<PathBuf> = Vec::new();
            for arg in rest {
                if arg == "--hosts" {
                    hosts_mode = true;
                } else {
                    paths.push(PathBuf::from(arg));
                }
            }
            if paths.is_empty() {
                return Err("au moins un fichier de liste est attendu".into());
            }
            for path in &paths {
                let text = read_text(path)?;
                let stats = if hosts_mode {
                    let mut sh = Shield::new();
                    sh.add_hosts(&text)
                } else {
                    let mut sh = Shield::new();
                    sh.add_filter_list(&text)
                };
                print_stats(&stats);
            }
            Ok(ExitCode::SUCCESS)
        }
        "clean-url" => {
            let url = rest.first().ok_or("URL attendue")?;
            println!("{}", strip_tracking_params(url));
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("sous-commande shield inconnue : {other}")),
    }
}

fn print_stats(s: &ListStats) {
    println!(
        "  listes : réseau={} exceptions={} cosmétique={} non supportées={} badfilter={}",
        s.network_rules, s.exception_rules, s.cosmetic_rules, s.unsupported, s.badfiltered
    );
}

fn print_shield_stats(s: &burnst_shield::ShieldStats) {
    println!(
        "  listes chargées : {} | réseau={} exceptions={} cosmétique={} non supportées={} badfilter={}",
        s.lists, s.network_rules, s.exception_rules, s.cosmetic_rules, s.unsupported, s.badfiltered
    );
}

fn cmd_ext(args: &[String]) -> Result<ExitCode, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("sous-commande attendue : inspect | convert".into());
    };
    let rest = &args[1..];
    match sub {
        "inspect" => {
            let file = rest.first().ok_or("chemin du manifest.json attendu")?;
            let text = read_text(Path::new(file))?;
            let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let manifest = burnst_ext::normalize_manifest(&value).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?);
            Ok(ExitCode::SUCCESS)
        }
        "convert" => {
            let mut strict = false;
            let mut positional: Vec<&String> = Vec::new();
            for a in rest {
                if a == "--strict" {
                    strict = true;
                } else {
                    positional.push(a);
                }
            }
            if positional.len() != 2 {
                return Err("usage : burnst ext convert <source> <destination> [--strict]".into());
            }
            let report = burnst_ext::convert_extension(Path::new(positional[0]), Path::new(positional[1]))
                .map_err(|e| e.to_string())?;
            print_report(&report);
            if strict && !report.fully_supported {
                Ok(ExitCode::from(1))
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        other => Err(format!("sous-commande ext inconnue : {other}")),
    }
}

fn print_report(r: &ConversionReport) {
    println!("Conversion terminée : {} {}", r.name, r.version);
    println!("  source                : {} (manifest v{})", r.source_browser, r.source_manifest_version);
    println!("  destination           : {}", r.destination_path);
    println!("  fichiers copiés       : {} ({:.1} Kio)", r.files_copied, r.bytes_copied as f64 / 1024.0);
    println!("  compatibilité estimée : {:.0} %", r.completeness * 100.0);
    println!("  prise en charge complète : {}", if r.fully_supported { "oui" } else { "non" });
    if !r.capabilities.is_empty() {
        println!("  capacités             : {}", r.capabilities.join(", "));
    }
    if !r.partial_capabilities.is_empty() {
        println!("  partielles            : {}", r.partial_capabilities.join(", "));
    }
    if !r.unsupported_permissions.is_empty() {
        println!("  non prises en charge  : {}", r.unsupported_permissions.join(", "));
    }
    if !r.unconverted_keys.is_empty() {
        println!("  clés non converties   : {}", r.unconverted_keys.join(", "));
    }
    if !r.shield_rule_files.is_empty() {
        println!("  règles de blocage     : {}", r.shield_rule_files.join(", "));
    }
    println!("  avertissements        : {}", r.warnings.len());
    println!(
        "  rapport               : {}",
        Path::new(&r.destination_path).join(burnst_ext::REPORT_MD_FILE_NAME).display()
    );
}
