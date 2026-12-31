//! Coffre panel: create, unlock, search, edit and auto-lock the encrypted vault.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use burnst_core::burnst_host;
use burnst_vault::{generate_password, password_strength, vault_exists, NewEntry, PasswordEntry, UnlockedVault, VaultOptions};
use egui::{Align2, Color32, CursorIcon, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use rand::seq::SliceRandom;

use super::common::{field_label, hero_card, message_banner, note_block};
use crate::chrome::accent_button;
use crate::color::{with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::widgets::{
    font, link_button, password_input, secondary_button, semibold, text_input, toggle_row, truncate,
};
use crate::BurnstUi;

const KEYBOARD_CHARS: &str = "abcdefghijklmnopqrstuvwxyz23456789!@#$%^&*-_=+?";

/// State of the vault side panel. Secrets in `unlocked` are zeroised on drop.
pub struct VaultPanel {
    pub path: PathBuf,
    pub unlocked: Option<UnlockedVault>,
    pub master_input: String,
    pub confirm_input: String,
    pub keyboard_open: bool,
    pub keyboard_shift: bool,
    pub keys: Vec<char>,
    pub search: String,
    pub selected: Option<String>,
    pub reveal_password: bool,
    pub adding: bool,
    pub new_title: String,
    pub new_username: String,
    pub new_password: String,
    pub new_url: String,
    pub new_notes: String,
    pub new_favorite: bool,
    pub changing_master: bool,
    pub current_master: String,
    pub new_master: String,
    pub confirm_new_master: String,
    pub confirm_delete: Option<String>,
    pub message: Option<(String, bool)>,
    pub clipboard_clear_at: Option<Instant>,
    pub last_activity: Instant,
}

impl VaultPanel {
    pub fn new(path: PathBuf) -> Self {
        let mut keys: Vec<char> = KEYBOARD_CHARS.chars().collect();
        keys.shuffle(&mut rand::thread_rng());
        Self {
            path,
            unlocked: None,
            master_input: String::new(),
            confirm_input: String::new(),
            keyboard_open: false,
            keyboard_shift: false,
            keys,
            search: String::new(),
            selected: None,
            reveal_password: false,
            adding: false,
            new_title: String::new(),
            new_username: String::new(),
            new_password: String::new(),
            new_url: String::new(),
            new_notes: String::new(),
            new_favorite: false,
            changing_master: false,
            current_master: String::new(),
            new_master: String::new(),
            confirm_new_master: String::new(),
            confirm_delete: None,
            message: None,
            clipboard_clear_at: None,
            last_activity: Instant::now(),
        }
    }

    pub fn clipboard_pending(&self) -> bool {
        self.clipboard_clear_at.is_some()
    }

    /// Lock and wipe every transient secret from the UI state.
    pub fn lock(&mut self, reason: &str) {
        if let Some(vault) = self.unlocked.take() {
            vault.lock();
        }
        self.master_input.clear();
        self.confirm_input.clear();
        self.current_master.clear();
        self.new_master.clear();
        self.confirm_new_master.clear();
        self.new_password.clear();
        self.keyboard_open = false;
        self.selected = None;
        self.reveal_password = false;
        self.adding = false;
        self.changing_master = false;
        self.confirm_delete = None;
        self.search.clear();
        self.clipboard_clear_at = None;
        self.message = Some((reason.to_string(), false));
    }

    pub fn lock_after_idle(&mut self) {
        self.lock("Coffre verrouillé automatiquement après inactivité.");
    }

    fn clear_new_entry(&mut self) {
        self.new_title.clear();
        self.new_username.clear();
        self.new_password.clear();
        self.new_url.clear();
        self.new_notes.clear();
        self.new_favorite = false;
    }

    fn reshuffle_keys(&mut self) {
        self.keys.shuffle(&mut rand::thread_rng());
    }
}

fn strength_tone(score: u8, palette: &Palette) -> Color32 {
    match score {
        0 | 1 => palette.danger,
        2 => palette.warning,
        _ => palette.success,
    }
}

fn strength_meter(ui: &mut Ui, palette: &Palette, password: &str) {
    let strength = password_strength(password);
    let tone = strength_tone(strength.score, palette);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let label = format!("Force : {} · {:.0} bits", strength.label, strength.bits);
    painter.text(Pos2::new(rect.left(), rect.top() + 7.0), Align2::LEFT_CENTER, label, font(11.0), tone);
    let segments = 5usize;
    let gap = 4.0;
    let seg_w = (rect.width() - gap * (segments as f32 - 1.0)) / segments as f32;
    let filled = (strength.score as usize + 1).min(segments);
    for index in 0..segments {
        let seg = Rect::from_min_size(
            Pos2::new(rect.left() + index as f32 * (seg_w + gap), rect.top() + 19.0),
            Vec2::new(seg_w, 4.0),
        );
        painter.rect_filled(seg, 2u8, if index < filled { tone } else { palette.well() });
    }
}

/// Paint the shuffled on-screen keyboard and append clicked keys to the master field.
fn secure_keyboard(ui: &mut Ui, vault: &mut VaultPanel, palette: &Palette) {
    let mut reshuffle = false;
    ui.horizontal(|ui| {
        if link_button(ui, palette, "Régénérer", palette.accent).clicked() {
            reshuffle = true;
        }
        let shift_label = if vault.keyboard_shift { "Maj activée" } else { "Maj" };
        let shift_tone = if vault.keyboard_shift { palette.accent } else { palette.text_muted };
        if link_button(ui, palette, shift_label, shift_tone).clicked() {
            vault.keyboard_shift = !vault.keyboard_shift;
        }
    });
    if reshuffle {
        vault.reshuffle_keys();
    }
    let cols = 7usize;
    let gap = 4.0;
    let width = ui.available_width();
    let key_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).max(28.0);
    let keys = vault.keys.clone();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, 4.0);
        for row in keys.chunks(cols) {
            ui.horizontal(|ui| {
                for &ch in row {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(key_w, 30.0), Sense::click());
                    let hovered = resp.hovered();
                    let painter = ui.painter();
                    painter.rect_filled(rect, 7u8, if hovered { palette.surface_hover } else { palette.well() });
                    painter.rect_stroke(
                        rect,
                        7u8,
                        Stroke::new(1.0, if hovered { with_alpha(palette.accent, 150) } else { palette.border }),
                        StrokeKind::Inside,
                    );
                    let label = if vault.keyboard_shift && ch.is_ascii_lowercase() {
                        ch.to_ascii_uppercase().to_string()
                    } else {
                        ch.to_string()
                    };
                    painter.text(rect.center(), Align2::CENTER_CENTER, &label, semibold(12.5), palette.text);
                    if hovered {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        vault.master_input.push_str(&label);
                        vault.last_activity = Instant::now();
                    }
                }
            });
        }
    });
}

fn painted_value(ui: &mut Ui, palette: &Palette, label: &str, value: &str, masked: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, font(10.5), palette.text_muted);
    let shown = if masked {
        "••••••••••••".to_string()
    } else if value.is_empty() {
        "—".to_string()
    } else {
        value.to_string()
    };
    let text = truncate(&painter, &shown, font(12.0), rect.width() - 78.0, palette.text);
    painter.text(Pos2::new(rect.left() + 76.0, rect.center().y), Align2::LEFT_CENTER, text, font(12.0), palette.text);
}

enum VaultAct {
    Select(String),
    ToggleFavorite(String),
    CopyPassword(String),
    CopyUsername(String),
    OpenUrl(String),
    AskDelete(String),
    Delete(String),
    ToggleReveal,
    CancelDelete,
}

/// Paint the whole vault side panel.
pub fn show_vault_panel(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    let clipboard_secs = state.settings.security.clipboard_clear_seconds.clamp(5, 120) as u64;
    let idle_minutes = state.settings.security.idle_lock_minutes.clamp(1, 240);
    let secure_keyboard_enabled = state.settings.security.secure_keyboard;
    let ctx = ui.ctx().clone();
    let mut open_url: Option<String> = None;

    {
        let vault = &mut state.vault;
        if vault.unlocked.is_none() {
            let exists = vault_exists(&vault.path);
            let info = if exists { burnst_vault::inspect(&vault.path).ok() } else { None };
            if exists {
                let detail = match &info {
                    Some(info) => format!(
                        "{} entrée(s) · Argon2id {} Kio · {}",
                        info.entries.unwrap_or(0),
                        info.kdf.m_cost_kib,
                        if info.dpapi { "enveloppe DPAPI" } else { "sans DPAPI" }
                    ),
                    None => "Argon2id + XChaCha20-Poly1305".to_string(),
                };
                hero_card(
                    ui,
                    palette,
                    Icon::Lock,
                    palette.accent,
                    "Coffre verrouillé",
                    &detail,
                    Some(("Déverrouillage local uniquement", palette.accent)),
                    Some(("EXPÉRIMENTAL", palette.warning)),
                );
            } else {
                hero_card(
                    ui,
                    palette,
                    Icon::Lock,
                    palette.accent,
                    "Créer votre coffre",
                    "Argon2id + XChaCha20-Poly1305",
                    Some(("Enveloppe DPAPI · aucun coffre dans ce profil", palette.text_muted)),
                    Some(("EXPÉRIMENTAL", palette.warning)),
                );
            }
            ui.add_space(2.0);
            message_banner(ui, palette, vault.message.as_ref());

            let mut submit = false;
            if exists {
                field_label(ui, palette, "Mot de passe maître");
                let resp = password_input(ui, "vault-unlock-master", &mut vault.master_input, "Saisissez votre mot de passe maître", palette);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
                if secure_keyboard_enabled {
                    if link_button(ui, palette, if vault.keyboard_open { "Masquer le clavier aléatoire" } else { "Clavier à l'écran aléatoire" }, palette.accent).clicked() {
                        vault.keyboard_open = !vault.keyboard_open;
                    }
                    if vault.keyboard_open {
                        secure_keyboard(ui, vault, palette);
                    }
                }
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, palette, "Déverrouiller", 150.0).clicked() {
                        submit = true;
                    }
                    if secondary_button(ui, palette, "Effacer", 92.0).clicked() {
                        vault.master_input.clear();
                    }
                });
                if submit {
                    if vault.master_input.is_empty() {
                        vault.message = Some(("Saisissez le mot de passe maître.".into(), true));
                    } else {
                        match UnlockedVault::unlock(&vault.path, &vault.master_input) {
                            Ok(unlocked) => {
                                vault.unlocked = Some(unlocked);
                                vault.master_input.clear();
                                vault.keyboard_open = false;
                                vault.selected = None;
                                vault.reveal_password = false;
                                vault.adding = true;
                                vault.last_activity = Instant::now();
                                vault.message = None;
                            }
                            Err(err) => vault.message = Some((err.to_string(), true)),
                        }
                    }
                }
            } else {
                field_label(ui, palette, "Mot de passe maître");
                password_input(ui, "vault-create-master", &mut vault.master_input, "Au moins 8 caractères", palette);
                if !vault.master_input.is_empty() {
                    strength_meter(ui, palette, &vault.master_input);
                }
                field_label(ui, palette, "Confirmer le mot de passe maître");
                let resp = password_input(ui, "vault-create-confirm", &mut vault.confirm_input, "Ressaisissez le même mot de passe", palette);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
                if secure_keyboard_enabled {
                    if link_button(ui, palette, if vault.keyboard_open { "Masquer le clavier aléatoire" } else { "Clavier à l'écran aléatoire" }, palette.accent).clicked() {
                        vault.keyboard_open = !vault.keyboard_open;
                    }
                    if vault.keyboard_open {
                        secure_keyboard(ui, vault, palette);
                    }
                }
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, palette, "Créer le coffre", 170.0).clicked() {
                        submit = true;
                    }
                    if secondary_button(ui, palette, "Effacer", 92.0).clicked() {
                        vault.master_input.clear();
                        vault.confirm_input.clear();
                    }
                });
                if submit {
                    if vault.master_input != vault.confirm_input {
                        vault.message = Some(("Les deux mots de passe ne correspondent pas.".into(), true));
                    } else {
                        match UnlockedVault::create(&vault.path, &vault.master_input, VaultOptions::default()) {
                            Ok(unlocked) => {
                                vault.unlocked = Some(unlocked);
                                vault.master_input.clear();
                                vault.confirm_input.clear();
                                vault.keyboard_open = false;
                                vault.adding = true;
                                vault.last_activity = Instant::now();
                                vault.message = Some(("Coffre créé. Ajoutez votre première entrée.".into(), false));
                            }
                            Err(err) => vault.message = Some((err.to_string(), true)),
                        }
                    }
                }
            }
            note_block(
                ui,
                palette,
                &[
                    "Le mot de passe maître n'est jamais enregistré ni envoyé.",
                    "Sans lui (et sans le compte Windows pour DPAPI), le coffre est irrécupérable.",
                    "Clavier à l'écran : protège la saisie contre les keyloggers, pas contre une capture d'écran.",
                ],
            );
            return;
        }

        // ── Unlocked view ──
        let (count, kdf_kib, dpapi) = {
            let unlocked = vault.unlocked.as_ref().unwrap();
            (unlocked.entries().len(), unlocked.kdf_params().m_cost_kib, unlocked.dpapi_enabled())
        };
        hero_card(
            ui,
            palette,
            Icon::Lock,
            palette.success,
            "Coffre déverrouillé",
            &format!("{count} entrée(s) · Argon2id {kdf_kib} Kio · {}", if dpapi { "DPAPI actif" } else { "sans DPAPI" }),
            Some((&format!("Verrouillage automatique après {idle_minutes} min d'inactivité"), palette.success)),
            Some(("EXPÉRIMENTAL", palette.warning)),
        );

        let half = ((ui.available_width() - 8.0) * 0.5).max(100.0);
        let mut lock_now = false;
        ui.horizontal(|ui| {
            let label = if vault.adding { "Fermer le formulaire" } else { "Ajouter une entrée" };
            if accent_button(ui, palette, label, half).clicked() {
                vault.adding = !vault.adding;
                vault.confirm_delete = None;
                vault.changing_master = false;
            }
            if secondary_button(ui, palette, "Verrouiller", half).clicked() {
                lock_now = true;
            }
        });
        if ui.add(egui::Button::new(egui::RichText::new(if vault.changing_master { "Masquer le changement de mot de passe maître" } else { "Changer le mot de passe maître" }).size(11.5).color(palette.text_muted)).frame(false)).clicked() {
            vault.changing_master = !vault.changing_master;
            vault.adding = false;
        }
        message_banner(ui, palette, vault.message.as_ref());

        if lock_now {
            if vault.clipboard_clear_at.take().is_some() {
                ctx.copy_text(String::new());
            }
            vault.lock("Coffre verrouillé.");
            return;
        }

        if vault.changing_master {
            let mut change_clicked = false;
            let mut cancel = false;
            crate::widgets::card(ui, palette, |ui| {
                field_label(ui, palette, "Mot de passe maître actuel");
                password_input(ui, "vault-master-current", &mut vault.current_master, "Actuel", palette);
                field_label(ui, palette, "Nouveau mot de passe maître");
                password_input(ui, "vault-master-new", &mut vault.new_master, "Au moins 8 caractères", palette);
                if !vault.new_master.is_empty() {
                    strength_meter(ui, palette, &vault.new_master);
                }
                field_label(ui, palette, "Confirmer le nouveau mot de passe");
                password_input(ui, "vault-master-confirm", &mut vault.confirm_new_master, "Ressaisissez", palette);
                ui.horizontal(|ui| {
                    if accent_button(ui, palette, "Changer", 112.0).clicked() {
                        change_clicked = true;
                    }
                    if secondary_button(ui, palette, "Annuler", 88.0).clicked() {
                        cancel = true;
                    }
                });
            });
            if cancel {
                vault.changing_master = false;
                vault.current_master.clear();
                vault.new_master.clear();
                vault.confirm_new_master.clear();
            }
            if change_clicked {
                if vault.new_master != vault.confirm_new_master {
                    vault.message = Some(("Les deux nouveaux mots de passe ne correspondent pas.".into(), true));
                } else {
                    match UnlockedVault::change_master_password(&vault.path, &vault.current_master, &vault.new_master) {
                        Ok(new_vault) => {
                            vault.unlocked = Some(new_vault);
                            vault.current_master.clear();
                            vault.new_master.clear();
                            vault.confirm_new_master.clear();
                            vault.changing_master = false;
                            vault.last_activity = Instant::now();
                            vault.message = Some(("Mot de passe maître changé, coffre ré-chiffré.".into(), false));
                        }
                        Err(err) => vault.message = Some((err.to_string(), true)),
                    }
                }
            }
        }

        if vault.adding {
            let mut save_clicked = false;
            let mut cancel = false;
            crate::widgets::card(ui, palette, |ui| {
                field_label(ui, palette, "Titre");
                text_input(ui, "vault-new-title", &mut vault.new_title, "Ex. GitHub, Banque…", palette);
                field_label(ui, palette, "Identifiant");
                text_input(ui, "vault-new-username", &mut vault.new_username, "E-mail ou pseudo", palette);
                field_label(ui, palette, "Mot de passe");
                password_input(ui, "vault-new-password", &mut vault.new_password, "Saisissez ou générez", palette);
                if !vault.new_password.is_empty() {
                    strength_meter(ui, palette, &vault.new_password);
                }
                let gen = secondary_button(ui, palette, "Générer (20 caractères)", 190.0);
                if gen.clicked() {
                    vault.new_password = generate_password(20);
                }
                field_label(ui, palette, "Site web");
                text_input(ui, "vault-new-url", &mut vault.new_url, "https://exemple.fr", palette);
                field_label(ui, palette, "Notes");
                text_input(ui, "vault-new-notes", &mut vault.new_notes, "Optionnel", palette);
                toggle_row(ui, palette, "Favori", "Épingler en haut de la liste", &mut vault.new_favorite);
                ui.horizontal(|ui| {
                    if accent_button(ui, palette, "Enregistrer", 120.0).clicked() {
                        save_clicked = true;
                    }
                    if secondary_button(ui, palette, "Annuler", 88.0).clicked() {
                        cancel = true;
                    }
                });
            });
            if cancel {
                vault.adding = false;
                vault.clear_new_entry();
            }
            if save_clicked {
                if vault.new_title.trim().is_empty() || vault.new_password.is_empty() {
                    vault.message = Some(("Un titre et un mot de passe sont requis.".into(), true));
                } else {
                    let new_entry = NewEntry {
                        title: vault.new_title.trim(),
                        username: vault.new_username.trim(),
                        password: &vault.new_password,
                        url: vault.new_url.trim(),
                        notes: &vault.new_notes,
                        favorite: vault.new_favorite,
                    };
                    let result = match vault.unlocked.as_mut() {
                        Some(unlocked) => match unlocked.add_entry(new_entry) {
                            Ok(_) => unlocked.save(&vault.path),
                            Err(err) => Err(err),
                        },
                        None => Ok(()),
                    };
                    match result {
                        Ok(()) => {
                            vault.clear_new_entry();
                            vault.adding = false;
                            vault.last_activity = Instant::now();
                            vault.message = Some(("Entrée enregistrée.".into(), false));
                        }
                        Err(err) => vault.message = Some((format!("Enregistrement impossible : {err}"), true)),
                    }
                }
            }
        }

        text_input(ui, "vault-search", &mut vault.search, "Rechercher un titre, un identifiant, un site…", palette);
        let entries: Vec<PasswordEntry> = match vault.unlocked.as_ref() {
            Some(unlocked) => unlocked.search(&vault.search).into_iter().cloned().collect(),
            None => Vec::new(),
        };
        let sub = format!("{} entrée(s) affichée(s)", entries.len());
        crate::widgets::section_header(ui, palette, "Entrées", Some(&sub));

        if entries.is_empty() {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 88.0), Sense::hover());
            let painter = ui.painter_at(rect);
            let radius = palette.radius.clamp(8.0, 18.0) as u8;
            painter.rect_filled(rect, radius, palette.card());
            painter.rect_stroke(rect, radius, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
            let disc = Pos2::new(rect.left() + 34.0, rect.center().y);
            painter.circle_filled(disc, 18.0, palette.well());
            draw_icon(&painter, Rect::from_center_size(disc, Vec2::splat(20.0)), Icon::Lock, palette.text_muted);
            let (title, hint) = if vault.search.trim().is_empty() {
                ("Aucune entrée enregistrée", "Ajoutez votre premier identifiant avec « Ajouter une entrée ».")
            } else {
                ("Aucun résultat", "Modifiez votre recherche pour retrouver une entrée.")
            };
            painter.text(Pos2::new(rect.left() + 64.0, rect.center().y - 10.0), Align2::LEFT_CENTER, title, semibold(12.5), palette.text);
            let hint = truncate(&painter, hint, font(11.0), rect.width() - 78.0, palette.text_muted);
            painter.text(Pos2::new(rect.left() + 64.0, rect.center().y + 9.0), Align2::LEFT_CENTER, hint, font(11.0), palette.text_muted);
        }

        for entry in &entries {
            let is_selected = vault.selected.as_deref() == Some(entry.id.as_str());
            let mut act: Option<VaultAct> = None;
            crate::widgets::card(ui, palette, |ui| {
                let (head, head_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                if head_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let painter = ui.painter_at(head);
                if entry.favorite {
                    draw_icon(
                        &painter,
                        Rect::from_center_size(Pos2::new(head.left() + 9.0, head.top() + 14.0), Vec2::splat(13.0)),
                        Icon::StarFilled,
                        palette.accent,
                    );
                }
                let title_x = head.left() + if entry.favorite { 24.0 } else { 2.0 };
                let title = truncate(&painter, &entry.title, semibold(12.5), head.width() - (title_x - head.left()) - 4.0, palette.text);
                painter.text(Pos2::new(title_x, head.top() + 12.0), Align2::LEFT_CENTER, title, semibold(12.5), palette.text);
                let site = burnst_host(&entry.url).unwrap_or_else(|| "sans site".into());
                let user = if entry.username.trim().is_empty() { "sans identifiant" } else { entry.username.trim() };
                let subtitle = truncate(&painter, &format!("{user} · {site}"), font(10.5), head.width() - (title_x - head.left()), palette.text_muted);
                painter.text(Pos2::new(title_x, head.top() + 28.0), Align2::LEFT_CENTER, subtitle, font(10.5), palette.text_muted);
                if head_resp.clicked() {
                    act = Some(VaultAct::Select(entry.id.clone()));
                }

                ui.horizontal(|ui| {
                    if link_button(ui, palette, if is_selected { "Masquer" } else { "Détails" }, palette.accent).clicked() {
                        act = Some(VaultAct::Select(entry.id.clone()));
                    }
                    if link_button(ui, palette, if entry.favorite { "Retirer" } else { "Épingler" }, palette.text_muted).clicked() {
                        act = Some(VaultAct::ToggleFavorite(entry.id.clone()));
                    }
                    if entry.url.trim().is_empty() {
                        // Nothing to open.
                    } else if link_button(ui, palette, "Ouvrir", palette.accent).clicked() {
                        act = Some(VaultAct::OpenUrl(entry.url.clone()));
                    }
                });

                if is_selected {
                    let (divider, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
                    let p = ui.painter_at(divider);
                    p.line_segment(
                        [Pos2::new(divider.left(), divider.center().y), Pos2::new(divider.right(), divider.center().y)],
                        Stroke::new(1.0, with_alpha(palette.border, 110)),
                    );
                    painted_value(ui, palette, "Identifiant", &entry.username, false);
                    painted_value(ui, palette, "Mot de passe", &entry.password, !vault.reveal_password);
                    if !entry.notes.trim().is_empty() {
                        let notes = entry.notes.clone();
                        ui.add(egui::Label::new(egui::RichText::new(notes).size(11.5).color(palette.text_muted)).wrap());
                    }
                    ui.horizontal_wrapped(|ui| {
                        if !entry.username.is_empty() && link_button(ui, palette, "Copier l'identifiant", palette.accent).clicked() {
                            act = Some(VaultAct::CopyUsername(entry.username.clone()));
                        }
                        if link_button(ui, palette, if vault.reveal_password { "Masquer le mot de passe" } else { "Afficher le mot de passe" }, palette.text_muted).clicked() {
                            act = Some(VaultAct::ToggleReveal);
                        }
                        if link_button(ui, palette, "Copier le mot de passe", palette.accent).clicked() {
                            act = Some(VaultAct::CopyPassword(entry.password.clone()));
                        }
                    });
                    if vault.confirm_delete.as_deref() == Some(entry.id.as_str()) {
                        ui.horizontal_wrapped(|ui| {
                            if link_button(ui, palette, "Confirmer la suppression", palette.danger).clicked() {
                                act = Some(VaultAct::Delete(entry.id.clone()));
                            }
                            if link_button(ui, palette, "Annuler", palette.text_muted).clicked() {
                                act = Some(VaultAct::CancelDelete);
                            }
                        });
                    } else if link_button(ui, palette, "Supprimer l'entrée", palette.danger).clicked() {
                        act = Some(VaultAct::AskDelete(entry.id.clone()));
                    }
                }
            });

            if let Some(action) = act {
                vault.last_activity = Instant::now();
                match action {
                    VaultAct::Select(id) => {
                        if vault.selected.as_deref() == Some(id.as_str()) {
                            vault.selected = None;
                        } else {
                            vault.selected = Some(id);
                        }
                        vault.reveal_password = false;
                        vault.confirm_delete = None;
                    }
                    VaultAct::ToggleFavorite(id) => {
                        if let Some(unlocked) = vault.unlocked.as_mut() {
                            unlocked.toggle_favorite(&id);
                            if let Err(err) = unlocked.save(&vault.path) {
                                vault.message = Some((format!("Enregistrement impossible : {err}"), true));
                            }
                        }
                    }
                    VaultAct::CopyPassword(password) => {
                        ctx.copy_text(password);
                        vault.clipboard_clear_at = Some(Instant::now() + Duration::from_secs(clipboard_secs));
                        vault.message = Some((format!("Mot de passe copié — presse-papiers vidé dans {clipboard_secs} s."), false));
                    }
                    VaultAct::CopyUsername(username) => {
                        ctx.copy_text(username);
                        vault.message = Some(("Identifiant copié.".into(), false));
                    }
                    VaultAct::OpenUrl(url) => open_url = Some(normalize_url(&url)),
                    VaultAct::AskDelete(id) => vault.confirm_delete = Some(id),
                    VaultAct::Delete(id) => {
                        let result = match vault.unlocked.as_mut() {
                            Some(unlocked) => {
                                unlocked.remove_entry(&id);
                                unlocked.save(&vault.path)
                            }
                            None => Ok(()),
                        };
                        match result {
                            Ok(()) => {
                                vault.confirm_delete = None;
                                vault.selected = None;
                                vault.reveal_password = false;
                                vault.message = Some(("Entrée supprimée.".into(), false));
                            }
                            Err(err) => vault.message = Some((format!("Suppression non enregistrée : {err}"), true)),
                        }
                    }
                    VaultAct::ToggleReveal => vault.reveal_password = !vault.reveal_password,
                    VaultAct::CancelDelete => vault.confirm_delete = None,
                }
            }
        }
    }

    if let Some(url) = open_url {
        state.pending_navigation = Some(url);
    }
}

fn normalize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}
