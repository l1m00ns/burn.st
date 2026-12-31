//! Tor panel: one-click daemon connect, status, new circuit and proxy settings.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use burnst_core::{Settings, TorSettings};
use burnst_net::tor::{self, TorConnectResult, TorInfo};
use egui::Ui;

use super::common::{field_label, hero_card, message_banner, note_block};
use crate::chrome::accent_button;
use crate::color::Palette;
use crate::icons::Icon;
use crate::widgets::{
    card, link_button, password_input, secondary_button, section_header, text_input, toggle_row,
};
use crate::BurnstUi;

pub struct TorPanel {
    config_dir: PathBuf,
    pub host: String,
    pub port: String,
    pub control_port: String,
    pub control_password: String,
    pub binary: String,
    pub info: Option<TorInfo>,
    pub message: Option<(String, bool)>,
    pub last_probe: Option<Instant>,
    probe_rx: Option<Receiver<TorInfo>>,
    connect_rx: Option<Receiver<Result<TorConnectResult, String>>>,
    circuit_rx: Option<Receiver<Result<(), String>>>,
}

impl TorPanel {
    pub fn new(config_dir: PathBuf, settings: &TorSettings) -> Self {
        Self {
            config_dir,
            host: settings.host.clone(),
            port: settings.port.to_string(),
            control_port: settings.control_port.to_string(),
            control_password: settings.control_password.clone(),
            binary: settings.tor_binary.clone(),
            info: None,
            message: None,
            last_probe: None,
            probe_rx: None,
            connect_rx: None,
            circuit_rx: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.probe_rx.is_some() || self.connect_rx.is_some() || self.circuit_rx.is_some()
    }

    pub fn is_connecting(&self) -> bool {
        self.connect_rx.is_some()
    }

    /// Poll the three Tor worker channels. Returns true when visible state
    /// changed; `settings.tor.enabled` may be switched on after a successful
    /// one-click connection.
    pub fn poll_worker(&mut self, settings: &mut Settings) -> bool {
        let mut changed = false;

        if let Some(rx) = &self.probe_rx {
            match rx.try_recv() {
                Ok(info) => {
                    self.info = Some(info);
                    self.last_probe = Some(Instant::now());
                    self.probe_rx = None;
                    changed = true;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.last_probe = Some(Instant::now());
                    self.probe_rx = None;
                    self.message = Some(("La sonde Tor s'est arrêtée sans réponse.".into(), true));
                    changed = true;
                }
            }
        }

        if let Some(rx) = &self.connect_rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.connect_rx = None;
                    match result {
                        Ok(connected) => {
                            settings.tor.enabled = true;
                            let text = match (connected.notice.trim().is_empty(), connected.summary.trim().is_empty()) {
                                (false, false) => format!("{} — {}", connected.notice, connected.summary),
                                (false, true) => connected.notice,
                                (true, false) => connected.summary,
                                (true, true) => "Connexion Tor établie.".to_string(),
                            };
                            self.message = Some((text, false));
                            self.last_probe = None;
                        }
                        Err(err) => self.message = Some((err, true)),
                    }
                    changed = true;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.connect_rx = None;
                    self.message = Some(("La connexion Tor s'est interrompue sans réponse.".into(), true));
                    changed = true;
                }
            }
        }

        if let Some(rx) = &self.circuit_rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.circuit_rx = None;
                    match result {
                        Ok(()) => {
                            self.message = Some(("Nouveau circuit demandé (SIGNAL NEWNYM).".into(), false));
                            self.last_probe = None;
                        }
                        Err(err) => self.message = Some((err, true)),
                    }
                    changed = true;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.circuit_rx = None;
                    self.message = Some(("La demande de nouveau circuit s'est interrompue.".into(), true));
                    changed = true;
                }
            }
        }

        changed
    }

    pub(crate) fn start_probe(&mut self, settings: &TorSettings) {
        if self.busy() {
            return;
        }
        let snapshot = settings.clone();
        self.last_probe = Some(Instant::now());
        let (tx, rx) = mpsc::channel();
        self.probe_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(tor::probe(&snapshot));
        });
    }

    /// One click: reuse a running daemon, or launch `tor` when allowed, then
    /// read the bootstrap status through the control port.
    fn start_connect(&mut self, settings: &TorSettings) {
        if self.busy() {
            return;
        }
        let snapshot = settings.clone();
        let config_dir = self.config_dir.clone();
        self.message = None;
        let (tx, rx) = mpsc::channel();
        self.connect_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(tor::quick_connect(&snapshot, &config_dir));
        });
    }

    fn start_circuit(&mut self, settings: &TorSettings) {
        if self.busy() {
            return;
        }
        let host = settings.host.clone();
        let port = settings.control_port;
        let password = settings.control_password.clone();
        self.message = None;
        let (tx, rx) = mpsc::channel();
        self.circuit_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(tor::new_circuit(&host, port, &password));
        });
    }
}

/// Paint the whole Tor side panel.
pub fn show_tor_panel(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    let stale = state
        .tor
        .last_probe
        .map(|at| at.elapsed() > Duration::from_secs(4))
        .unwrap_or(true);
    if stale && !state.tor.busy() {
        let snapshot = state.settings.tor.clone();
        state.tor.start_probe(&snapshot);
    }

    let info = state.tor.info.clone();
    let connecting = state.tor.is_connecting();
    let busy = state.tor.busy();
    let socks = info.as_ref().map(|i| i.socks_reachable).unwrap_or(false);
    let control = info.as_ref().map(|i| i.control_reachable).unwrap_or(false);
    let bootstrap = info.as_ref().and_then(|i| i.bootstrapped);
    let summary = info.as_ref().map(|i| i.summary.clone()).unwrap_or_default();
    let error = info.as_ref().and_then(|i| i.error.clone());
    let settings_snapshot = state.settings.tor.clone();

    let title = if connecting {
        "Connexion à Tor…".to_string()
    } else if socks {
        "Tor opérationnel".to_string()
    } else if busy {
        "Vérification de Tor…".to_string()
    } else {
        "Tor non détecté".to_string()
    };
    let detail = format!(
        "SOCKS {}:{} · {}",
        state.settings.tor.host,
        state.settings.tor.port,
        if socks { "démon joignable" } else { "aucun démon" }
    );
    let status_text = if connecting {
        "Négociation avec le démon Tor…".to_string()
    } else if socks {
        match bootstrap {
            Some(percent) if !summary.is_empty() => format!("Bootstrap {percent} % · {summary}"),
            Some(percent) => format!("Bootstrap {percent} %"),
            None if control => "Démon joignable · contrôle actif".to_string(),
            None => "Démon joignable · contrôle inactif".to_string(),
        }
    } else if busy {
        "Sonde du démon Tor en cours…".to_string()
    } else {
        "Cliquez sur « Se connecter à Tor »".to_string()
    };
    let tone = if socks { palette.success } else { palette.accent };
    hero_card(
        ui,
        palette,
        Icon::Globe,
        tone,
        &title,
        &detail,
        Some((&status_text, if socks { palette.success } else { palette.text_muted })),
        Some(("EXPÉRIMENTAL", palette.warning)),
    );

    if control {
        if let Some(err) = &error {
            message_banner(ui, palette, Some(&(format!("Port de contrôle : {err}"), true)));
        }
    } else if socks {
        note_block(
            ui,
            palette,
            &["Port de contrôle indisponible : bootstrap et nouveau circuit sont désactivés."],
        );
    }

    let mut connect = false;
    let mut circuit = false;
    let mut verify = false;
    ui.horizontal(|ui| {
        let label = if connecting {
            "Connexion…"
        } else if socks {
            "Se reconnecter"
        } else {
            "Se connecter à Tor"
        };
        if accent_button(ui, palette, label, 158.0).clicked() && !busy {
            connect = true;
        }
        if secondary_button(ui, palette, "Nouveau circuit", 142.0).clicked() && !busy {
            circuit = true;
        }
    });
    ui.horizontal(|ui| {
        if link_button(ui, palette, "Vérifier l'état", palette.accent).clicked() && !busy {
            verify = true;
        }
        if state.tor.message.is_some() && link_button(ui, palette, "Effacer le message", palette.text_muted).clicked() {
            state.tor.message = None;
        }
    });
    message_banner(ui, palette, state.tor.message.as_ref());

    if verify {
        state.tor.start_probe(&settings_snapshot);
    }
    if connect {
        state.tor.start_connect(&settings_snapshot);
    }
    if circuit {
        state.tor.start_circuit(&settings_snapshot);
    }

    section_header(ui, palette, "Routage", None);
    let tor = &mut state.settings.tor;
    let proxy_hint = format!("Proxy SOCKS5h {} — utilisé par le moteur pour le trafic", tor.socks_url());
    card(ui, palette, |ui| {
        toggle_row(
            ui,
            palette,
            "Router le navigateur via Tor",
            &proxy_hint,
            &mut tor.enabled,
        );
        toggle_row(
            ui,
            palette,
            "Lancer Tor automatiquement",
            "Démarre le binaire tor si aucun démon ne répond (dossier de données dédié)",
            &mut tor.launch_tor,
        );
        toggle_row(
            ui,
            palette,
            "Nouveau circuit à la connexion",
            "Demande un SIGNAL NEWNYM après l'authentification au port de contrôle",
            &mut tor.new_circuit_on_start,
        );
    });
    note_block(
        ui,
        palette,
        &[
            "Burn.st n'embarque pas Tor : il pilote un démon Tor local (Tor Browser, Expert Bundle",
            "ou service système) via SOCKS5h et son port de contrôle.",
        ],
    );

    section_header(ui, palette, "Connexion", Some("Les modifications sont enregistrées automatiquement."));
    card(ui, palette, |ui| {
        let tor = &mut state.settings.tor;

        field_label(ui, palette, "Hôte Tor");
        let host_resp = text_input(ui, "tor-host", &mut state.tor.host, "127.0.0.1", palette);
        if host_resp.changed() {
            let host = state.tor.host.trim();
            if !host.is_empty() {
                tor.host = host.to_string();
            }
        }

        field_label(ui, palette, "Port SOCKS");
        let port_resp = text_input(ui, "tor-port", &mut state.tor.port, "9050", palette);
        if port_resp.changed() {
            if let Ok(port) = state.tor.port.trim().parse::<u16>() {
                if port > 0 {
                    tor.port = port;
                }
            }
        }

        field_label(ui, palette, "Port de contrôle");
        let control_resp = text_input(ui, "tor-control-port", &mut state.tor.control_port, "9051", palette);
        if control_resp.changed() {
            if let Ok(port) = state.tor.control_port.trim().parse::<u16>() {
                if port > 0 {
                    tor.control_port = port;
                }
            }
        }

        field_label(ui, palette, "Mot de passe de contrôle (HashedControlPassword)");
        let password_resp = password_input(
            ui,
            "tor-control-password",
            &mut state.tor.control_password,
            "Vide → authentification cookie ou nulle",
            palette,
        );
        if password_resp.changed() {
            tor.control_password = state.tor.control_password.clone();
        }

        field_label(ui, palette, "Binaire Tor (lancement automatique)");
        let binary_resp = text_input(ui, "tor-binary", &mut state.tor.binary, "tor ou C:\\…\\tor.exe", palette);
        if binary_resp.changed() {
            let binary = state.tor.binary.trim();
            if !binary.is_empty() {
                tor.tor_binary = binary.to_string();
            }
        }
    });

    if let Some(info) = &info {
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!(
            "Contrôle : {}",
            if info.control_reachable { "joignable" } else { "indisponible" }
        ));
        if let Some(percent) = info.bootstrapped {
            lines.push(format!("Bootstrap : {percent} %"));
        }
        if !info.circuits.is_empty() {
            lines.push(format!("Circuits actifs : {}", info.circuits.len()));
        }
        if info.control_reachable {
            if let Some(err) = &info.error {
                lines.push(format!("Erreur : {err}"));
            }
        }
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let max_lines = refs.len().min(4);
        note_block(ui, palette, &refs[..max_lines]);
    }
}
