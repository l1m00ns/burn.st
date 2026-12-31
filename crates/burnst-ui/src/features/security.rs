//! Sécurité panel: anti-phishing tester, download analyser, Defender bridge
//! and the timers that drive clipboard clearing and vault auto-lock.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use burnst_guard::{
    analyze_url, defender_available, defender_scan, quarantine_file, scan_file, DefenderReport, PhishReport, RiskLevel,
    ScanReport, Verdict,
};
use egui::{Align2, Color32, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::common::{field_label, hero_card, message_banner, note_block, slider_row};
use crate::chrome::accent_button;
use crate::color::{mix, with_alpha, Palette};
use crate::icons::Icon;
use crate::widgets::{
    card, font, link_button, secondary_button, section_header, segmented, semibold, text_input, toggle_row, truncate,
};
use crate::BurnstUi;

pub struct SecurityPanel {
    pub quarantine_dir: PathBuf,
    pub phish_input: String,
    pub phish_result: Option<PhishReport>,
    pub scan_path: String,
    pub scan_result: Option<Result<ScanReport, String>>,
    pub scan_quarantined: bool,
    pub scan_message: Option<(String, bool)>,
    pub defender_available: bool,
    pub defender_result: Option<Result<DefenderReport, String>>,
    pub defender_target: String,
    defender_rx: Option<Receiver<Result<DefenderReport, String>>>,
}

impl SecurityPanel {
    pub fn new(quarantine_dir: PathBuf) -> Self {
        Self {
            quarantine_dir,
            phish_input: String::new(),
            phish_result: None,
            scan_path: String::new(),
            scan_result: None,
            scan_quarantined: false,
            scan_message: None,
            defender_available: defender_available(),
            defender_result: None,
            defender_target: String::new(),
            defender_rx: None,
        }
    }

    pub fn defender_busy(&self) -> bool {
        self.defender_rx.is_some()
    }

    pub fn poll_worker(&mut self) -> bool {
        let Some(rx) = &self.defender_rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.defender_result = Some(result);
                self.defender_rx = None;
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.defender_result = Some(Err("Le pont Defender s'est interrompu sans réponse.".into()));
                self.defender_rx = None;
                true
            }
        }
    }
}

fn risk_tone(level: RiskLevel, palette: &Palette) -> Color32 {
    match level {
        RiskLevel::Safe => palette.success,
        RiskLevel::Suspicious => palette.warning,
        RiskLevel::Dangerous => palette.danger,
    }
}

fn verdict_tone(verdict: Verdict, palette: &Palette) -> Color32 {
    match verdict {
        Verdict::Clean => palette.success,
        Verdict::Caution => palette.warning,
        Verdict::Dangerous => palette.danger,
        Verdict::Malicious => palette.danger,
    }
}

fn human_size(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    if bytes < 1024 {
        format!("{bytes} o")
    } else if (bytes as f64) < KIB * KIB {
        format!("{:.1} Kio", bytes as f64 / KIB).replace('.', ",")
    } else if (bytes as f64) < KIB * KIB * KIB {
        format!("{:.1} Mio", bytes as f64 / (KIB * KIB)).replace('.', ",")
    } else {
        format!("{:.2} Gio", bytes as f64 / (KIB * KIB * KIB)).replace('.', ",")
    }
}

fn phish_result_card(ui: &mut Ui, palette: &Palette, report: &PhishReport) {
    let tone = risk_tone(report.level, palette);
    let shown: Vec<&burnst_guard::phishing::Finding> = report.reasons.iter().take(5).collect();
    let line_count = shown.len().max(1);
    let height = 66.0 + line_count as f32 * 18.0 + 10.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = palette.radius.clamp(8.0, 18.0) as u8;
    painter.rect_filled(rect, radius, mix(palette.card(), tone, 0.08));
    painter.rect_stroke(rect, radius, Stroke::new(1.0, with_alpha(tone, 120)), StrokeKind::Inside);

    let badge_text = format!("{}/100 · {}", report.score, report.level.label_fr());
    let g = painter.layout_no_wrap(badge_text.clone(), semibold(10.0), tone);
    let pill = Rect::from_min_size(
        Pos2::new(rect.right() - 12.0 - g.size().x - 16.0, rect.top() + 11.0),
        Vec2::new(g.size().x + 16.0, 20.0),
    );
    painter.rect_filled(pill, 10u8, with_alpha(tone, 34));
    painter.text(pill.center(), Align2::CENTER_CENTER, badge_text, semibold(10.0), tone);

    let title = truncate(
        &painter,
        &report.host,
        semibold(13.0),
        (pill.left() - 12.0 - rect.left() - 14.0).max(60.0),
        palette.text,
    );
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 22.0), Align2::LEFT_CENTER, title, semibold(13.0), palette.text);
    let mut subtitle = format!("Domaine : {}", report.domain);
    if let Some(unicode) = &report.unicode_host {
        if unicode != &report.host {
            subtitle.push_str(&format!(" · {unicode}"));
        }
    }
    let subtitle = truncate(&painter, &subtitle, font(11.0), rect.width() - 28.0, palette.text_muted);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 42.0), Align2::LEFT_CENTER, subtitle, font(11.0), palette.text_muted);

    if shown.is_empty() {
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 70.0),
            Align2::LEFT_CENTER,
            "Aucun signal suspect détecté.",
            font(11.5),
            palette.text_muted,
        );
    } else {
        for (index, finding) in shown.iter().enumerate() {
            let line = format!("• +{} {}", finding.weight, finding.message);
            let line = truncate(&painter, &line, font(11.0), rect.width() - 28.0, palette.text);
            painter.text(
                Pos2::new(rect.left() + 14.0, rect.top() + 70.0 + index as f32 * 18.0),
                Align2::LEFT_CENTER,
                line,
                font(11.0),
                palette.text,
            );
        }
    }
}

fn scan_result_card(ui: &mut Ui, palette: &Palette, report: &ScanReport) {
    let tone = verdict_tone(report.verdict, palette);
    let mut lines: Vec<String> = Vec::new();
    for finding in report.findings.iter().take(4) {
        lines.push(format!("• +{} {}", finding.weight, finding.message));
    }
    if report.findings.len() > 4 {
        lines.push(format!("• + {} autre(s) signal(aux)", report.findings.len() - 4));
    }
    if lines.is_empty() {
        lines.push("Aucun signal suspect détecté.".to_string());
    }
    let height = 84.0 + lines.len() as f32 * 17.0 + 8.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = palette.radius.clamp(8.0, 18.0) as u8;
    painter.rect_filled(rect, radius, mix(palette.card(), tone, 0.08));
    painter.rect_stroke(rect, radius, Stroke::new(1.0, with_alpha(tone, 120)), StrokeKind::Inside);

    let badge_text = format!("{} · {}", report.verdict.label_fr(), report.score);
    let g = painter.layout_no_wrap(badge_text.clone(), semibold(10.0), tone);
    let pill = Rect::from_min_size(
        Pos2::new(rect.right() - 12.0 - g.size().x - 16.0, rect.top() + 11.0),
        Vec2::new(g.size().x + 16.0, 20.0),
    );
    painter.rect_filled(pill, 10u8, with_alpha(tone, 34));
    painter.text(pill.center(), Align2::CENTER_CENTER, badge_text, semibold(10.0), tone);

    let title = truncate(
        &painter,
        &report.file_name,
        semibold(13.0),
        (pill.left() - 12.0 - rect.left() - 14.0).max(60.0),
        palette.text,
    );
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 22.0), Align2::LEFT_CENTER, title, semibold(13.0), palette.text);
    let meta = format!("{} · {}", report.kind.label_fr(), human_size(report.size));
    let meta = truncate(&painter, &meta, font(11.0), rect.width() - 28.0, palette.text_muted);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 42.0), Align2::LEFT_CENTER, meta, font(11.0), palette.text_muted);
    let short_hash: String = report.sha256.chars().take(24).collect();
    let hash_line = format!("SHA-256 {short_hash}…");
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 60.0), Align2::LEFT_CENTER, hash_line, font(10.0), with_alpha(palette.text_muted, 210));

    for (index, line) in lines.iter().enumerate() {
        let text = truncate(&painter, line, font(11.0), rect.width() - 28.0, palette.text);
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 84.0 + index as f32 * 17.0),
            Align2::LEFT_CENTER,
            text,
            font(11.0),
            palette.text,
        );
    }
}

/// Paint the whole security side panel.
pub fn show_security_panel(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    hero_card(
        ui,
        palette,
        Icon::Shield,
        palette.accent,
        "Défenses locales",
        "Hameçonnage · téléchargements · clavier",
        Some(("100 % local · aucune donnée envoyée", palette.accent)),
        Some(("EXPÉRIMENTAL", palette.warning)),
    );
    // ── Anti-phishing ──
    section_header(
        ui,
        palette,
        "Anti-hameçonnage",
        Some("Heuristiques locales : marques usurpées, homoglyphes, domaines ressemblants, IP brutes, redirections."),
    );
    card(ui, palette, |ui| {
        toggle_row(
            ui,
            palette,
            "Vérifier les navigations",
            "Analyse chaque adresse avant chargement (avertir ou bloquer)",
            &mut state.settings.security.anti_phishing,
        );
        ui.add_space(2.0);
        let current = state.settings.security.phishing_action.clone();
        let mut action: &str = current.as_str();
        let options = [("warn", "Avertir"), ("block", "Bloquer")];
        if segmented(ui, &options, &mut action, palette) {
            state.settings.security.phishing_action = action.to_string();
        }
    });
    let resp = text_input(ui, "phish-test-url", &mut state.security.phish_input, "https://exemple-suspect.xyz/connexion", palette);
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    let mut analyze = false;
    ui.horizontal(|ui| {
        if accent_button(ui, palette, "Analyser l'adresse", 160.0).clicked() {
            analyze = true;
        }
        if link_button(ui, palette, "Effacer", palette.text_muted).clicked() {
            state.security.phish_input.clear();
            state.security.phish_result = None;
        }
    });
    if analyze || enter {
        let raw = state.security.phish_input.trim().to_string();
        if raw.is_empty() {
            state.security.phish_result = None;
        } else {
            state.security.phish_result = Some(analyze_url(&raw));
        }
    }
    if let Some(report) = &state.security.phish_result {
        phish_result_card(ui, palette, report);
    }

    // ── Downloads ──
    section_header(
        ui,
        palette,
        "Téléchargements",
        Some("Analyse statique avant ouverture : magie binaire, macros, PDF actifs, scripts, leurres d'extension, EICAR."),
    );
    card(ui, palette, |ui| {
        toggle_row(
            ui,
            palette,
            "Analyser chaque téléchargement",
            "Scanne le fichier dès qu'il arrive dans le dossier de téléchargement",
            &mut state.settings.security.scan_downloads,
        );
        let defender_hint = if state.security.defender_available {
            "Pont vers MpCmdRun.exe (Microsoft Defender) — analyse locale"
        } else {
            "MpCmdRun.exe introuvable sur cette machine"
        };
        toggle_row(
            ui,
            palette,
            "Pont Microsoft Defender",
            defender_hint,
            &mut state.settings.security.defender_bridge,
        );
    });
    field_label(ui, palette, "Fichier à analyser");
    text_input(ui, "scan-test-path", &mut state.security.scan_path, r"C:\Users\…\Téléchargements\fichier.exe", palette);
    let defender_busy = state.security.defender_busy();
    let mut run_scan = false;
    let mut run_defender = false;
    ui.horizontal(|ui| {
        if accent_button(ui, palette, "Analyser", 108.0).clicked() {
            run_scan = true;
        }
        let label = if defender_busy { "Defender…" } else { "Pont Defender" };
        if secondary_button(ui, palette, label, 148.0).clicked() && !defender_busy {
            run_defender = true;
        }
    });
    if run_scan {
        let raw = state.security.scan_path.trim().to_string();
        state.security.scan_message = None;
        state.security.defender_result = None;
        state.security.scan_quarantined = false;
        if raw.is_empty() {
            state.security.scan_result = Some(Err("Indiquez le chemin d'un fichier à analyser.".into()));
        } else {
            let path = PathBuf::from(&raw);
            state.security.scan_result = Some(scan_file(&path));
        }
    }
    if run_defender {
        let raw = state.security.scan_path.trim().to_string();
        if raw.is_empty() {
            state.security.scan_message = Some(("Indiquez le chemin d'un fichier à analyser.".into(), true));
        } else if !state.security.defender_available {
            state.security.scan_message = Some(("Microsoft Defender (MpCmdRun.exe) est introuvable sur cette machine.".into(), true));
        } else {
            let path = PathBuf::from(&raw);
            if !path.is_file() {
                state.security.scan_message = Some((format!("Fichier introuvable : {raw}"), true));
            } else {
                let (tx, rx) = mpsc::channel();
                state.security.defender_rx = Some(rx);
                state.security.defender_result = None;
                state.security.defender_target = raw.clone();
                state.security.scan_message = None;
                std::thread::spawn(move || {
                    let _ = tx.send(defender_scan(&path, Duration::from_secs(60)));
                });
            }
        }
    }

    let mut quarantine_request: Option<(PathBuf, ScanReport)> = None;
    let scan_result = state.security.scan_result.clone();
    if let Some(result) = scan_result {
        match result {
            Ok(report) => {
                scan_result_card(ui, palette, &report);
                if report.is_risky() && !state.security.scan_quarantined {
                    if secondary_button(ui, palette, "Mettre en quarantaine", 196.0).clicked() {
                        quarantine_request = Some((PathBuf::from(state.security.scan_path.trim()), report));
                    }
                }
            }
            Err(err) => {
                state.security.scan_message = Some((err, true));
            }
        }
    }
    if let Some((path, report)) = quarantine_request {
        match quarantine_file(&path, &state.security.quarantine_dir, &report) {
            Ok(target) => {
                state.security.scan_quarantined = true;
                state.security.scan_message = Some((
                    format!("Fichier mis en quarantaine : {}", target.display()),
                    false,
                ));
            }
            Err(err) => {
                state.security.scan_message = Some((format!("Quarantaine impossible : {err}"), true));
            }
        }
    }
    message_banner(ui, palette, state.security.scan_message.as_ref());
    if defender_busy {
        let pending = (format!("Analyse Microsoft Defender en cours : {}", state.security.defender_target), false);
        message_banner(ui, palette, Some(&pending));
    }
    if let Some(result) = &state.security.defender_result {
        let banner = match result {
            Ok(report) if report.threat => (
                format!("Defender : menace détectée dans {} (code {:?}).", state.security.defender_target, report.exit_code),
                true,
            ),
            Ok(report) => (
                format!("Defender : aucune menace signalée dans {} (code {:?}).", state.security.defender_target, report.exit_code),
                false,
            ),
            Err(err) => (format!("Defender : {err}"), true),
        };
        message_banner(ui, palette, Some(&banner));
    }

    // ── Keyboard, clipboard, idle lock ──
    section_header(ui, palette, "Clavier & presse-papiers", None);
    card(ui, palette, |ui| {
        toggle_row(
            ui,
            palette,
            "Clavier à l'écran aléatoire",
            "Protège la saisie des secrets contre les keyloggers logiciels et matériels",
            &mut state.settings.security.secure_keyboard,
        );
        let mut clear = state.settings.security.clipboard_clear_seconds as f32;
        let before_clear = clear;
        let clear_label = format!("{:.0} s", before_clear);
        if slider_row(ui, palette, "Effacer le presse-papiers après", &clear_label, &mut clear, 5.0..=120.0) || clear != before_clear {
            state.settings.security.clipboard_clear_seconds = clear.round().clamp(5.0, 120.0) as u32;
        }
        let mut idle = state.settings.security.idle_lock_minutes as f32;
        let before_idle = idle;
        let idle_label = format!("{:.0} min", before_idle);
        if slider_row(ui, palette, "Verrouiller le coffre après", &idle_label, &mut idle, 1.0..=60.0) || idle != before_idle {
            state.settings.security.idle_lock_minutes = idle.round().clamp(1.0, 60.0) as u32;
        }
    });

    note_block(
        ui,
        palette,
        &[
            "EXPÉRIMENTAL — ces protections sont des heuristiques locales, pas un antivirus complet.",
            "Le blocage automatique des navigations et des téléchargements est branché dans le port",
            "Servoshell ; dans burnst-preview, ces contrôles sont des analyseurs manuels.",
            "Un keylogger noyau ou un capteur d'écran peut contourner le clavier à l'écran.",
        ],
    );
}
