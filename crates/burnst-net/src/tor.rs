//! Tor control-port client, SOCKS reachability probe and detached launcher.
//!
//! Protocol reference: Tor's control-spec (control commands `PROTOCOLINFO`,
//! `AUTHENTICATE`, `GETINFO`, `SIGNAL NEWNYM`), reply lines `XYZ-` for a
//! continuation and `XYZ ` for the final line.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use burnst_core::settings::TorSettings;

pub const DEFAULT_BOOTSTRAP_TIMEOUT: Duration = Duration::from_secs(30);
const PROBE_TIMEOUT: Duration = Duration::from_millis(600);

fn resolve(host: &str, port: u16) -> Option<SocketAddr> {
    if let Ok(addr) = format!("{host}:{port}").parse::<SocketAddr>() {
        return Some(addr);
    }
    (host, port).to_socket_addrs().ok().and_then(|mut it| it.next())
}

/// Returns `true` when a TCP listener answers at `host:port`.
pub fn is_socks_reachable(host: &str, port: u16, timeout: Duration) -> bool {
    let Some(addr) = resolve(host, port) else { return false };
    TcpStream::connect_timeout(&addr, timeout).is_ok()
}

/// Alias kept short for UI use.
pub fn socks_reachable(host: &str, port: u16) -> bool {
    is_socks_reachable(host, port, PROBE_TIMEOUT)
}

// ───────────────────────────── Control client ─────────────────────────────

/// Blocking client for Tor's control port.
pub struct ControlClient {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl ControlClient {
    pub fn connect(host: &str, port: u16, timeout: Duration) -> Result<Self, String> {
        let addr = resolve(host, port).ok_or_else(|| format!("adresse de contrôle Tor invalide : {host}:{port}"))?;
        let stream = TcpStream::connect_timeout(&addr, timeout)
            .map_err(|e| format!("port de contrôle Tor {host}:{port} injoignable : {e}"))?;
        let _ = stream.set_read_timeout(Some(timeout));
        let _ = stream.set_write_timeout(Some(timeout));
        let writer = stream.try_clone().map_err(|e| e.to_string())?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
        })
    }

    /// Send one command and collect every reply line up to the final one.
    fn command(&mut self, cmd: &str) -> Result<Vec<String>, String> {
        self.writer
            .write_all(cmd.as_bytes())
            .and_then(|_| self.writer.write_all(b"\r\n"))
            .and_then(|_| self.writer.flush())
            .map_err(|e| format!("envoi de commande Tor impossible : {e}"))?;
        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            let n = self.reader.read_line(&mut line).map_err(|e| format!("lecture de la réponse Tor impossible : {e}"))?;
            if n == 0 {
                return Err("Tor a fermé la connexion de contrôle".into());
            }
            let line = line.trim_end_matches(['\r', '\n']).to_string();
            let final_reply = line.len() >= 4 && line.as_bytes()[3] == b' ';
            lines.push(line);
            if final_reply {
                break;
            }
        }
        let last = lines.last().cloned().unwrap_or_default();
        if !last.starts_with("250") {
            return Err(format!("Tor a refusé la commande « {cmd} » : {last}"));
        }
        Ok(lines)
    }

    /// Authenticate using the best method advertised by `PROTOCOLINFO 1`.
    /// `password` is either empty or Tor's `HashedControlPassword` value
    /// (the quoted hex string shown by `tor --hash-password`).
    pub fn authenticate(&mut self, password: &str) -> Result<(), String> {
        let info = self.command("PROTOCOLINFO 1")?;
        let mut methods: Vec<String> = Vec::new();
        let mut cookie_file: Option<String> = None;
        for line in &info {
            if let Some(rest) = line.split("AUTH METHODS=").nth(1) {
                let list = rest.split_whitespace().next().unwrap_or("");
                methods = list.split(',').map(|m| m.to_string()).collect();
                if let Some(cf) = rest.split("COOKIEFILE=").nth(1) {
                    let raw = cf.trim().trim_matches('"');
                    cookie_file = Some(unescape_cookie(raw));
                }
            }
        }
        let password = password.trim().trim_matches('"');
        if !password.is_empty() && methods.iter().any(|m| m == "HASHEDPASSWORD") {
            self.command(&format!("AUTHENTICATE \"{password}\""))?;
            return Ok(());
        }
        if methods.iter().any(|m| m == "COOKIE") {
            if let Some(path) = cookie_file {
                if let Ok(cookie) = std::fs::read(&path) {
                    if cookie.len() == 32 {
                        let hex: String = cookie.iter().map(|b| format!("{b:02x}")).collect();
                        self.command(&format!("AUTHENTICATE 0x{hex}"))?;
                        return Ok(());
                    }
                }
            }
        }
        if methods.iter().any(|m| m == "NULL") {
            self.command("AUTHENTICATE")?;
            return Ok(());
        }
        if !password.is_empty() {
            // The daemon did not advertise HASHEDPASSWORD but a password was given; try it anyway.
            self.command(&format!("AUTHENTICATE \"{password}\""))?;
            return Ok(());
        }
        Err(format!(
            "aucune méthode d'authentification Tor utilisable (méthodes annoncées : {})",
            if methods.is_empty() { "aucune".to_string() } else { methods.join(", ") }
        ))
    }

    /// Request a fresh circuit (`SIGNAL NEWNYM`).
    pub fn new_circuit(&mut self) -> Result<(), String> {
        self.command("SIGNAL NEWNYM").map(|_| ())
    }

    /// Bootstrap progress 0..=100 and its summary line, from
    /// `GETINFO status/bootstrap-phase`.
    pub fn bootstrap(&mut self) -> Result<(u32, String), String> {
        let lines = self.command("GETINFO status/bootstrap-phase")?;
        let joined = lines.join("\n");
        let progress = joined
            .split("PROGRESS=")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|p| p.parse::<u32>().ok())
            .unwrap_or(0);
        let summary = joined
            .split("SUMMARY=")
            .nth(1)
            .map(|s| {
                let s = s.trim_start();
                match s.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next().unwrap_or("").to_string(),
                    None => s.split_whitespace().next().unwrap_or("").to_string(),
                }
            })
            .unwrap_or_default();
        Ok((progress, summary))
    }

    /// Established circuits and their relay fingerprints, from
    /// `GETINFO circuit-status`. Only `BUILT` circuits are returned.
    pub fn circuits(&mut self) -> Result<Vec<String>, String> {
        let lines = self.command("GETINFO circuit-status")?;
        let mut out = Vec::new();
        let mut in_data = false;
        let mut entries: Vec<String> = Vec::new();
        for line in &lines {
            if line.starts_with("250+circuit-status=") {
                in_data = true;
                continue;
            }
            if in_data {
                if line == "." {
                    in_data = false;
                } else {
                    entries.push(line.clone());
                }
                continue;
            }
            if let Some(rest) = line.split("circuit-status=").nth(1) {
                entries.extend(rest.split("\\n").map(|s| s.to_string()));
            }
        }
        for entry in entries {
            let entry = entry.trim();
            let mut parts = entry.split_whitespace();
            let id = parts.next().unwrap_or("");
            let status = parts.next().unwrap_or("");
            if status != "BUILT" {
                continue;
            }
            let hops: Vec<String> = parts
                .find(|p| p.starts_with('$'))
                .map(|p| {
                    p.split(',')
                        .map(|hop| {
                            let nick = hop.split('~').nth(1).unwrap_or("");
                            if nick.is_empty() {
                                hop.to_string()
                            } else {
                                nick.to_string()
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            out.push(format!("circuit {id} : {}", hops.join(" → ")));
        }
        Ok(out)
    }
}

fn unescape_cookie(raw: &str) -> String {
    // Control-spec quoted strings use C-style escapes for backslash and quote.
    raw.replace("\\\\", "\\").replace("\\\"", "\"")
}

/// One-shot: connect, authenticate, request a new circuit.
pub fn new_circuit(host: &str, port: u16, password: &str) -> Result<(), String> {
    let mut client = ControlClient::connect(host, port, Duration::from_secs(3))?;
    client.authenticate(password)?;
    client.new_circuit()
}

// ───────────────────────────── Binary lookup ─────────────────────────────

/// Resolve the configured Tor binary: an explicit existing path, a bare name
/// looked up on `PATH`, or common install locations when the setting is left
/// at the default `tor`.
pub fn find_tor_binary(configured: &str) -> Option<PathBuf> {
    let configured = configured.trim();
    if configured.is_empty() {
        return None;
    }
    let direct = Path::new(configured);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }
    if configured.contains('/') || configured.contains('\\') {
        return None;
    }
    let names: Vec<String> = if cfg!(windows) && !configured.to_ascii_lowercase().ends_with(".exe") {
        vec![format!("{configured}.exe"), configured.to_string()]
    } else {
        vec![configured.to_string()]
    };
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for name in &names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    if configured.eq_ignore_ascii_case("tor") {
        let mut guesses: Vec<PathBuf> = Vec::new();
        if cfg!(windows) {
            if let Some(pf) = std::env::var_os("ProgramFiles") {
                guesses.push(PathBuf::from(&pf).join("Tor Expert Bundle").join("Tor").join("tor.exe"));
                guesses.push(PathBuf::from(&pf).join("Tor Browser").join("Browser").join("TorBrowser").join("Tor").join("tor.exe"));
            }
            if let Some(local) = std::env::var_os("LOCALAPPDATA") {
                guesses.push(PathBuf::from(&local).join("Programs").join("Tor Browser").join("Browser").join("TorBrowser").join("Tor").join("tor.exe"));
            }
            if let Some(home) = std::env::var_os("USERPROFILE") {
                guesses.push(PathBuf::from(&home).join("Desktop").join("Tor Browser").join("Browser").join("TorBrowser").join("Tor").join("tor.exe"));
                guesses.push(PathBuf::from(&home).join("Tor Browser").join("Browser").join("TorBrowser").join("Tor").join("tor.exe"));
            }
        } else {
            guesses.push(PathBuf::from("/usr/bin/tor"));
            guesses.push(PathBuf::from("/usr/local/bin/tor"));
            guesses.push(PathBuf::from("/opt/homebrew/bin/tor"));
        }
        for g in guesses {
            if g.is_file() {
                return Some(g);
            }
        }
    }
    None
}

// ───────────────────────────── Launcher ─────────────────────────────

#[derive(Debug, Clone)]
pub struct TorLauncherConfig {
    pub binary: PathBuf,
    pub host: String,
    pub port: u16,
    pub control_port: u16,
    /// Directory for Tor's DataDirectory (kept inside Burn.st's config dir).
    pub data_dir: PathBuf,
}

/// Spawn a detached Tor daemon configured to expose SOCKS on `host:port` and
/// control on `host:control_port` with cookie authentication enabled.
pub fn launch_tor(config: &TorLauncherConfig) -> Result<u32, String> {
    std::fs::create_dir_all(&config.data_dir)
        .map_err(|e| format!("impossible de créer {} : {e}", config.data_dir.display()))?;
    let mut cmd = std::process::Command::new(&config.binary);
    cmd.arg("--SocksPort")
        .arg(format!("{}:{}", config.host, config.port))
        .arg("--ControlPort")
        .arg(format!("{}:{}", config.host, config.control_port))
        .arg("--CookieAuthentication")
        .arg("1")
        .arg("--DataDirectory")
        .arg(&config.data_dir)
        .arg("--Log")
        .arg("notice file tor.log")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }
    let child = cmd
        .spawn()
        .map_err(|e| format!("impossible de lancer {} : {e}", config.binary.display()))?;
    Ok(child.id())
}

/// Poll the SOCKS port until it answers or `timeout` elapses.
pub fn wait_for_socks(host: &str, port: u16, timeout: Duration) -> bool {
    let started = Instant::now();
    loop {
        if is_socks_reachable(host, port, Duration::from_millis(300)) {
            return true;
        }
        if started.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// Result of the one-click "Se connecter à Tor" action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorConnectResult {
    pub launched_pid: Option<u32>,
    pub bootstrapped: Option<u32>,
    pub summary: String,
    pub notice: String,
}

/// High-level one-click flow:
/// 1. If SOCKS already answers, reuse that daemon.
/// 2. Otherwise, when `launch_tor` is enabled, find `tor` and start it, then
///    wait until SOCKS answers (bounded by 30 s).
/// 3. When a control port is reachable, authenticate, optionally request a new
///    circuit and read bootstrap progress.
pub fn quick_connect(settings: &TorSettings, config_dir: &Path) -> Result<TorConnectResult, String> {
    let host = settings.host.as_str();
    let port = settings.port;
    let mut launched_pid = None;
    let mut notice;
    if is_socks_reachable(host, port, PROBE_TIMEOUT) {
        notice = format!("Démon Tor déjà actif sur {host}:{port}");
    } else if settings.launch_tor {
        let binary = find_tor_binary(&settings.tor_binary).ok_or_else(|| {
            format!(
                "binaire Tor introuvable (« {} »). Installez le Tor Expert Bundle ou indiquez le chemin de tor.exe dans les réglages.",
                settings.tor_binary
            )
        })?;
        let launcher = TorLauncherConfig {
            binary,
            host: host.to_string(),
            port,
            control_port: settings.control_port,
            data_dir: config_dir.join("tor"),
        };
        let pid = launch_tor(&launcher)?;
        launched_pid = Some(pid);
        if !wait_for_socks(host, port, DEFAULT_BOOTSTRAP_TIMEOUT) {
            return Err(format!(
                "Tor a été lancé (PID {pid}) mais le port SOCKS {host}:{port} ne répond pas après {} s. Consultez tor.log dans {}.",
                DEFAULT_BOOTSTRAP_TIMEOUT.as_secs(),
                config_dir.join("tor").display()
            ));
        }
        notice = format!("Démon Tor lancé (PID {pid})");
    } else {
        return Err(format!(
            "Aucun démon Tor n'écoute sur {host}:{port}. Lancez Tor Browser, le service Tor, ou activez « Lancer Tor automatiquement »."
        ));
    }

    // Control port is optional: a reachable SOCKS port already routes traffic.
    let mut bootstrapped = None;
    let mut summary = String::new();
    if let Ok(mut control) = ControlClient::connect(host, settings.control_port, Duration::from_secs(2)) {
        if control.authenticate(&settings.control_password).is_ok() {
            if settings.new_circuit_on_start {
                let _ = control.new_circuit();
            }
            if let Ok((progress, text)) = control.bootstrap() {
                bootstrapped = Some(progress);
                summary = text;
            }
        } else {
            notice.push_str(" · port de contrôle : authentification refusée");
        }
    }
    Ok(TorConnectResult {
        launched_pid,
        bootstrapped,
        summary,
        notice,
    })
}

/// Snapshot for the UI / CLI status command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorInfo {
    pub socks_reachable: bool,
    pub control_reachable: bool,
    pub bootstrapped: Option<u32>,
    pub summary: String,
    pub circuits: Vec<String>,
    pub error: Option<String>,
}

/// Probe a Tor configuration without launching anything.
pub fn probe(settings: &TorSettings) -> TorInfo {
    let socks_reachable = socks_reachable(&settings.host, settings.port);
    let mut info = TorInfo {
        socks_reachable,
        control_reachable: false,
        bootstrapped: None,
        summary: String::new(),
        circuits: Vec::new(),
        error: None,
    };
    match ControlClient::connect(&settings.host, settings.control_port, Duration::from_secs(2)) {
        Ok(mut control) => {
            info.control_reachable = true;
            if let Err(e) = control.authenticate(&settings.control_password) {
                info.error = Some(e);
                return info;
            }
            if let Ok((progress, summary)) = control.bootstrap() {
                info.bootstrapped = Some(progress);
                info.summary = summary;
            }
            if let Ok(circuits) = control.circuits() {
                info.circuits = circuits;
            }
        }
        Err(e) => info.error = Some(e),
    }
    info
}

/// Unused listener helper kept for tests of free ports.
#[doc(hidden)]
pub fn free_local_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").ok().and_then(|l| l.local_addr().ok()).map(|a| a.port()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    /// Minimal Tor control server for tests: responds to the commands the
    /// client uses with configurable auth policy.
    fn spawn_fake_control(auth_ok: bool, expect_password: Option<&'static str>) -> (u16, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut writer = stream.try_clone().unwrap();
            let mut reader = BufReader::new(stream);
            let mut authed = false;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let cmd = line.trim();
                if cmd.starts_with("PROTOCOLINFO") {
                    let methods = match expect_password {
                        Some(_) => "HASHEDPASSWORD",
                        None => "NULL,COOKIE",
                    };
                    let _ = write!(writer, "250-PROTOCOLINFO 1\r\n250-AUTH METHODS={methods}\r\n250 OK\r\n");
                } else if cmd.starts_with("AUTHENTICATE") {
                    let ok = match expect_password {
                        Some(pw) => cmd == format!("AUTHENTICATE \"{pw}\""),
                        None => cmd == "AUTHENTICATE",
                    } && auth_ok;
                    authed = ok;
                    if ok {
                        let _ = write!(writer, "250 OK\r\n");
                    } else {
                        let _ = write!(writer, "515 Authentication failed\r\n");
                    }
                } else if cmd.starts_with("SIGNAL NEWNYM") {
                    if authed {
                        let _ = write!(writer, "250 OK\r\n");
                    } else {
                        let _ = write!(writer, "514 Authentication required\r\n");
                    }
                } else if cmd.starts_with("GETINFO status/bootstrap-phase") {
                    let _ = write!(
                        writer,
                        "250-status/bootstrap-phase=NOTICE BOOTSTRAP PROGRESS=100 TAG=done SUMMARY=\"Done\"\r\n250 OK\r\n"
                    );
                } else if cmd.starts_with("GETINFO circuit-status") {
                    let _ = write!(
                        writer,
                        "250+circuit-status=\r\n1 BUILT $AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA~guard,$BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB~middle,$CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC~exit BUILD_FLAGS=NEED_CAPACITY\r\n.\r\n250 OK\r\n"
                    );
                } else {
                    let _ = write!(writer, "510 Unrecognized command\r\n");
                }
                let _ = writer.flush();
            }
        });
        (port, handle)
    }

    #[test]
    fn control_null_auth_and_newnym() {
        let (port, handle) = spawn_fake_control(true, None);
        let mut client = ControlClient::connect("127.0.0.1", port, Duration::from_secs(2)).unwrap();
        client.authenticate("").unwrap();
        client.new_circuit().unwrap();
        let (progress, summary) = client.bootstrap().unwrap();
        assert_eq!(progress, 100);
        assert_eq!(summary, "Done");
        let circuits = client.circuits().unwrap();
        assert_eq!(circuits.len(), 1, "{circuits:?}");
        assert!(circuits[0].contains("guard") && circuits[0].contains("middle") && circuits[0].contains("exit"), "{circuits:?}");
        drop(client);
        let _ = handle.join();
    }

    #[test]
    fn control_hashed_password_auth() {
        let (port, handle) = spawn_fake_control(true, Some("16:ABCDEF0123456789"));
        let mut client = ControlClient::connect("127.0.0.1", port, Duration::from_secs(2)).unwrap();
        client.authenticate("16:ABCDEF0123456789").unwrap();
        client.new_circuit().unwrap();
        drop(client);
        let _ = handle.join();
    }

    #[test]
    fn control_rejects_bad_password() {
        let (port, handle) = spawn_fake_control(false, Some("16:ABCDEF0123456789"));
        let mut client = ControlClient::connect("127.0.0.1", port, Duration::from_secs(2)).unwrap();
        let err = client.authenticate("16:ABCDEF0123456789").unwrap_err();
        assert!(err.contains("515"), "{err}");
        assert!(client.new_circuit().is_err());
        drop(client);
        let _ = handle.join();
    }

    #[test]
    fn reachability_probe() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_socks_reachable("127.0.0.1", port, Duration::from_millis(300)));
        drop(listener);
        let free = free_local_port();
        assert!(!is_socks_reachable("127.0.0.1", free, Duration::from_millis(200)));
    }

    #[test]
    fn quick_connect_without_daemon_is_an_explicit_error() {
        let free = free_local_port();
        let settings = TorSettings {
            host: "127.0.0.1".into(),
            port: free,
            control_port: free,
            launch_tor: false,
            ..Default::default()
        };
        let err = quick_connect(&settings, &std::env::temp_dir()).unwrap_err();
        assert!(err.contains("Aucun démon Tor"), "{err}");
    }

    #[test]
    fn quick_connect_reuses_existing_daemon() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let socks_port = listener.local_addr().unwrap().port();
        // Accept in background so the probe succeeds.
        let t = thread::spawn(move || {
            let _ = listener.accept();
        });
        let settings = TorSettings {
            host: "127.0.0.1".into(),
            port: socks_port,
            control_port: free_local_port(),
            launch_tor: false,
            ..Default::default()
        };
        let result = quick_connect(&settings, &std::env::temp_dir()).unwrap();
        assert!(result.launched_pid.is_none());
        assert!(result.notice.contains("déjà actif"));
        let _ = t.join();
    }

    #[test]
    fn binary_lookup_resolves_real_executable() {
        // cmd.exe always exists on Windows; /bin/sh on Unix.
        let probe = if cfg!(windows) { "cmd" } else { "sh" };
        let found = find_tor_binary(probe).expect("shell binaire introuvable dans PATH");
        assert!(found.is_file());
        assert!(find_tor_binary("definitely-not-a-real-binary-burnst").is_none());
        assert!(find_tor_binary("").is_none());
    }
}
