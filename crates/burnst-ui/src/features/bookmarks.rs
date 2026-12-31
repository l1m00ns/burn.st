//! Favoris panel: search, folder filter, add/edit, pin and delete bookmarks.

use burnst_core::{burnst_host, Bookmark};
use egui::{Align2, Pos2, Rect, Sense, Ui, Vec2};

use super::common::{field_label, hero_card, message_banner, note_block};
use crate::chrome::accent_button;
use crate::color::{with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::panels::chip_flow;
use crate::widgets::{
    card, font, link_button, secondary_button, section_header, semibold, text_input, truncate,
};
use crate::BurnstUi;

#[derive(Default)]
pub struct BookmarkPanel {
    pub search: String,
    pub folder: Option<String>,
    pub adding: bool,
    pub new_title: String,
    pub new_url: String,
    pub new_folder: String,
    pub message: Option<(String, bool)>,
    pub confirm_delete: Option<u64>,
}

enum BmAct {
    Open(String),
    SetPinned(u64, bool),
    AskDelete(u64),
    Delete(u64),
    CancelDelete,
}

fn normalize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("://") || trimmed.starts_with("about:") || trimmed.starts_with("burnst:") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}

fn empty_bookmarks(ui: &mut Ui, palette: &Palette, title: &str, hint: &str) {
    let width = ui.available_width();
    let hint_w = (width - 82.0).max(80.0);
    let mut job = egui::text::LayoutJob::simple(hint.to_string(), font(11.0), palette.text_muted, hint_w);
    job.wrap.max_width = hint_w;
    let hint_galley = ui.painter().layout_job(job);
    let hint_h = hint_galley.size().y;
    let height = (38.0 + hint_h).max(86.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = palette.radius.clamp(8.0, 18.0) as u8;
    painter.rect_filled(rect, radius, palette.card());
    painter.rect_stroke(rect, radius, egui::Stroke::new(1.0, palette.separator()), egui::StrokeKind::Inside);
    let text_top = rect.center().y - (16.0 + hint_h) * 0.5;
    let disc = Pos2::new(rect.left() + 32.0, text_top + 16.0);
    painter.circle_filled(disc, 16.0, palette.well());
    draw_icon(
        &painter,
        Rect::from_center_size(disc, Vec2::splat(17.0)),
        Icon::Star,
        palette.text_muted,
    );
    painter.text(
        Pos2::new(rect.left() + 60.0, text_top + 8.0),
        Align2::LEFT_CENTER,
        title,
        semibold(12.5),
        palette.text,
    );
    painter.galley(Pos2::new(rect.left() + 60.0, text_top + 21.0), hint_galley, palette.text_muted);
}

/// Paint the whole bookmarks side panel.
pub fn show_bookmarks_panel(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    // A filter that points to a folder removed elsewhere falls back to "Tous".
    if let Some(folder) = &state.bookmark_panel.folder {
        if !state.bookmarks.folders.contains(folder) {
            state.bookmark_panel.folder = None;
        }
    }
    let total = state.bookmarks.bookmarks.len();
    let pinned = state.bookmarks.bookmarks.iter().filter(|b| b.pinned).count();
    let folder_count = state.bookmarks.folders.len();
    let status = if pinned > 0 {
        format!(
            "{pinned} épinglé{} en tête de liste",
            if pinned > 1 { "s" } else { "" }
        )
    } else {
        "Étoile ou Ctrl+D pour ajouter la page".to_string()
    };
    hero_card(
        ui,
        palette,
        Icon::StarFilled,
        palette.accent,
        "Favoris",
        &format!("{total} favori(s) · {folder_count} dossier(s) · stockage local"),
        Some((&status, palette.text_muted)),
        None,
    );

    text_input(
        ui,
        "bookmarks-search",
        &mut state.bookmark_panel.search,
        "Rechercher un titre, un site, un dossier…",
        palette,
    );

    let mut chips: Vec<(String, bool)> = Vec::with_capacity(folder_count + 1);
    chips.push(("Tous".to_string(), state.bookmark_panel.folder.is_none()));
    for folder in &state.bookmarks.folders {
        chips.push((folder.clone(), state.bookmark_panel.folder.as_deref() == Some(folder.as_str())));
    }
    if let Some(index) = chip_flow(ui, palette, &chips) {
        state.bookmark_panel.folder = if index == 0 {
            None
        } else {
            state.bookmarks.folders.get(index - 1).cloned()
        };
        state.bookmark_panel.confirm_delete = None;
    }

    let half = ((ui.available_width() - 8.0) * 0.5).max(100.0);
    let mut toggle_form = false;
    let mut clear_filters = false;
    ui.horizontal(|ui| {
        let label = if state.bookmark_panel.adding { "Fermer" } else { "Ajouter un favori" };
        if accent_button(ui, palette, label, half).clicked() {
            toggle_form = true;
        }
        let has_filter = state.bookmark_panel.folder.is_some() || !state.bookmark_panel.search.trim().is_empty();
        if secondary_button(ui, palette, "Effacer les filtres", half).clicked() && has_filter {
            clear_filters = true;
        }
    });
    if clear_filters {
        state.bookmark_panel.search.clear();
        state.bookmark_panel.folder = None;
        state.bookmark_panel.confirm_delete = None;
    }
    if toggle_form {
        state.bookmark_panel.adding = !state.bookmark_panel.adding;
        if state.bookmark_panel.adding {
            state.bookmark_panel.new_title.clear();
            state.bookmark_panel.new_url.clear();
            state.bookmark_panel.new_folder = state
                .bookmark_panel
                .folder
                .clone()
                .unwrap_or_else(|| "Favoris".to_string());
        }
    }

    message_banner(ui, palette, state.bookmark_panel.message.as_ref());

    if state.bookmark_panel.adding {
        let mut save = false;
        let mut cancel = false;
        card(ui, palette, |ui| {
            field_label(ui, palette, "Titre");
            text_input(ui, "bm-new-title", &mut state.bookmark_panel.new_title, "Ex. Documentation Rust", palette);
            field_label(ui, palette, "Adresse");
            text_input(ui, "bm-new-url", &mut state.bookmark_panel.new_url, "https://exemple.fr/page", palette);
            field_label(ui, palette, "Dossier");
            text_input(ui, "bm-new-folder", &mut state.bookmark_panel.new_folder, "Favoris", palette);
            ui.horizontal(|ui| {
                if accent_button(ui, palette, "Enregistrer", 120.0).clicked() {
                    save = true;
                }
                if secondary_button(ui, palette, "Annuler", 88.0).clicked() {
                    cancel = true;
                }
            });
        });
        if cancel {
            state.bookmark_panel.adding = false;
            state.bookmark_panel.new_url.clear();
        }
        if save {
            let url = normalize_url(&state.bookmark_panel.new_url);
            if url.is_empty() {
                state.bookmark_panel.message = Some(("Une adresse est requise pour créer un favori.".into(), true));
            } else {
                let title = state.bookmark_panel.new_title.trim().to_string();
                let folder = state.bookmark_panel.new_folder.trim().to_string();
                let updated = state.bookmarks.contains(&url);
                let title = if title.is_empty() {
                    burnst_host(&url).unwrap_or_else(|| url.clone())
                } else {
                    title
                };
                state.bookmarks.add(&title, &url, if folder.is_empty() { "Favoris" } else { &folder });
                if state.save_bookmarks() {
                    state.bookmark_panel.message = Some((
                        if updated { "Favori mis à jour.".into() } else { "Favori ajouté.".into() },
                        false,
                    ));
                }
                state.bookmark_panel.adding = false;
                state.bookmark_panel.new_title.clear();
                state.bookmark_panel.new_url.clear();
                state.bookmark_panel.new_folder.clear();
            }
        }
    }

    let query = state.bookmark_panel.search.clone();
    let folder_filter = state.bookmark_panel.folder.clone();
    let entries: Vec<Bookmark> = state
        .bookmarks
        .search(&query)
        .into_iter()
        .filter(|b| folder_filter.as_deref().map(|f| b.folder == f).unwrap_or(true))
        .cloned()
        .collect();
    let sub = format!("{} résultat(s)", entries.len());
    section_header(ui, palette, "Liste", Some(&sub));

    if entries.is_empty() {
        if total == 0 {
            empty_bookmarks(
                ui,
                palette,
                "Aucun favori pour l'instant",
                "Cliquez sur l'étoile dans la barre d'adresse ou sur « Ajouter un favori ».",
            );
        } else {
            empty_bookmarks(
                ui,
                palette,
                "Aucun résultat",
                "Aucun favori ne correspond à cette recherche ou à ce dossier.",
            );
        }
        return;
    }

    for entry in &entries {
        let confirming = state.bookmark_panel.confirm_delete == Some(entry.id);
        let mut act: Option<BmAct> = None;
        card(ui, palette, |ui| {
            let (head, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
            let painter = ui.painter_at(head);
            if entry.pinned {
                draw_icon(
                    &painter,
                    Rect::from_center_size(Pos2::new(head.left() + 9.0, head.top() + 14.0), Vec2::splat(13.0)),
                    Icon::StarFilled,
                    palette.accent,
                );
            }
            let title_x = head.left() + if entry.pinned { 24.0 } else { 2.0 };
            let title = truncate(
                &painter,
                &entry.display_title(),
                semibold(12.5),
                head.width() - (title_x - head.left()) - 66.0,
                palette.text,
            );
            painter.text(Pos2::new(title_x, head.top() + 12.0), Align2::LEFT_CENTER, title, semibold(12.5), palette.text);
            let host = burnst_host(&entry.url).unwrap_or_else(|| entry.url.clone());
            let sub = truncate(
                &painter,
                &host,
                font(10.5),
                head.width() - (title_x - head.left()) - 4.0,
                palette.text_muted,
            );
            painter.text(Pos2::new(title_x, head.top() + 28.0), Align2::LEFT_CENTER, sub, font(10.5), palette.text_muted);
            // Folder pill on the top-right of the card.
            let folder_text = truncate(&painter, &entry.folder, semibold(9.5), 60.0, palette.text_muted);
            let g = painter.layout_no_wrap(folder_text.clone(), semibold(9.5), palette.text_muted);
            let pill = Rect::from_min_size(
                Pos2::new(head.right() - g.size().x - 14.0, head.top() + 5.0),
                Vec2::new(g.size().x + 14.0, 18.0),
            );
            painter.rect_filled(pill, 9u8, palette.well());
            painter.text(pill.center(), Align2::CENTER_CENTER, folder_text, semibold(9.5), palette.text_muted);

            ui.horizontal_wrapped(|ui| {
                if link_button(ui, palette, "Ouvrir", palette.accent).clicked() {
                    act = Some(BmAct::Open(entry.url.clone()));
                }
                let pin_label = if entry.pinned { "Détacher" } else { "Épingler" };
                if link_button(ui, palette, pin_label, palette.text_muted).clicked() {
                    act = Some(BmAct::SetPinned(entry.id, !entry.pinned));
                }
                if link_button(ui, palette, "Modifier", palette.text_muted).clicked() {
                    // Fill the add form with this entry so it can be moved or renamed.
                    state.bookmark_panel.adding = true;
                    state.bookmark_panel.new_title = entry.title.clone();
                    state.bookmark_panel.new_url = entry.url.clone();
                    state.bookmark_panel.new_folder = entry.folder.clone();
                }
                if !confirming && link_button(ui, palette, "Supprimer", palette.danger).clicked() {
                    act = Some(BmAct::AskDelete(entry.id));
                }
            });
            if confirming {
                ui.horizontal_wrapped(|ui| {
                    painter_warning(ui, palette);
                    if link_button(ui, palette, "Confirmer la suppression", palette.danger).clicked() {
                        act = Some(BmAct::Delete(entry.id));
                    }
                    if link_button(ui, palette, "Annuler", palette.text_muted).clicked() {
                        act = Some(BmAct::CancelDelete);
                    }
                });
            }
        });

        if let Some(action) = act {
            match action {
                BmAct::Open(url) => state.pending_navigation = Some(url),
                BmAct::SetPinned(id, pinned) => {
                    state.bookmarks.set_pinned(id, pinned);
                    state.save_bookmarks();
                }
                BmAct::AskDelete(id) => state.bookmark_panel.confirm_delete = Some(id),
                BmAct::Delete(id) => {
                    state.bookmarks.remove_id(id);
                    state.save_bookmarks();
                    state.bookmark_panel.confirm_delete = None;
                    state.bookmark_panel.message = Some(("Favori supprimé.".into(), false));
                }
                BmAct::CancelDelete => state.bookmark_panel.confirm_delete = None,
            }
        }
    }

    note_block(
        ui,
        palette,
        &[
            "Les favoris sont enregistrés dans bookmarks.json à côté des réglages.",
            "Épinglez vos pages essentielles : elles remontent en tête de liste et sur la page d'accueil.",
        ],
    );
}

fn painter_warning(ui: &mut Ui, palette: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(74.0, 24.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        "Supprimer ?",
        font(11.0),
        with_alpha(palette.danger, 220),
    );
}
