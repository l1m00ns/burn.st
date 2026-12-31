//! Content of the eight Burn.st side panels and their shared header/icon rail.

use std::path::PathBuf;

use burnst_core::{parse_hex_color, widget_label, ProtectionLevel, Theme, ThemeName};
use egui::{
    Align, Align2, Color32, CursorIcon, Id, Key, Layout, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2,
};

use crate::chrome::accent_button;
use crate::color::{host_color, mix, with_alpha, Palette};
use crate::features::bookmarks::show_bookmarks_panel;
use crate::features::security::show_security_panel;
use crate::features::tor::show_tor_panel;
use crate::features::vault::show_vault_panel;
use crate::icons::{draw_brand_mark, draw_icon, Icon};
use crate::widgets::{
    badge, bold, card, font, icon_button, secondary_button, section_header, segmented, semibold, slider, text_input,
    toggle, toggle_row, truncate,
};
use crate::{compact_count, BurnstUi, Panel, ShieldTestResult};

const ACCENTS: [&str; 8] = [
    "#ff6b35", "#f5b44a", "#57d9a3", "#5aa9e6", "#a78bfa", "#ff6b8a", "#b7d65a", "#d9d2c3",
];

const THEME_DESCRIPTIONS: [(ThemeName, &str); 5] = [
    (ThemeName::Midnight, "Graphite et braise"),
    (ThemeName::Amoled, "Noir absolu"),
    (ThemeName::Paper, "Papier chaud"),
    (ThemeName::Nord, "Bleu arctique"),
    (ThemeName::Moss, "Forêt profonde"),
];

/// Render the whole side panel (header, compact icon rail, scrolling body).
pub fn show_panel(ui: &mut Ui, state: &mut BurnstUi, panel: Panel) {
    let palette = Palette::from_theme(&state.theme);
    let panel_rect = ui.max_rect();
    let ctx = ui.ctx().clone();

    // ── Header ──
    let header_rect = Rect::from_min_size(panel_rect.min, Vec2::new(panel_rect.width(), 64.0));
    {
        let painter = ui.painter_at(header_rect);
        let (title, subtitle) = match panel {
            Panel::Shield => ("Bouclier", "Pubs, traqueurs et paramètres de suivi"),
            Panel::Security => ("Sécurité", "Anti-hameçonnage, fichiers et verrouillage"),
            Panel::Vault => ("Coffre", "Mots de passe chiffrés localement"),
            Panel::Tor => ("Tor", "Connexion rapide et routage SOCKS5h"),
            Panel::Bookmarks => ("Favoris", "Dossiers, épingles et recherche"),
            Panel::Appearance => ("Apparence", "Thèmes, accent et arrondis"),
            Panel::Extensions => ("Extensions", "Convertisseur Chrome / Firefox"),
            Panel::Settings => ("Réglages", "Recherche, vie privée et performances"),
        };

        let text_x = header_rect.left() + 18.0;
        let max_text_w = (header_rect.right() - 46.0 - text_x).max(40.0);
        painter.text(
            Pos2::new(text_x, header_rect.top() + 25.0),
            Align2::LEFT_CENTER,
            title,
            semibold(16.5),
            palette.text,
        );
        let sub = truncate(&painter, subtitle, font(11.2), max_text_w, palette.text_muted);
        painter.text(
            Pos2::new(text_x, header_rect.top() + 43.0),
            Align2::LEFT_CENTER,
            sub,
            font(11.2),
            palette.text_muted,
        );

        let close_rect = Rect::from_center_size(
            Pos2::new(header_rect.right() - 25.0, header_rect.top() + 31.0),
            Vec2::splat(28.0),
        );
        let close_resp = ui.interact(close_rect, ui.scope_id().with("burnst_panel_close"), Sense::click());
        if close_resp.hovered() {
            painter.rect_filled(close_rect, 8u8, palette.surface_hover);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_icon(
            &painter,
            close_rect.shrink(6.5),
            Icon::Close,
            if close_resp.hovered() { palette.text } else { palette.text_muted },
        );
        if close_resp.clicked() {
            state.panel = None;
        }
    }

    // ── Labelled 4×2 panel switcher — every section readable without hovering ──
    let rail_rect = Rect::from_min_size(
        Pos2::new(panel_rect.left() + 12.0, header_rect.bottom() + 0.0),
        Vec2::new(panel_rect.width() - 24.0, 92.0),
    );
    {
        let painter = ui.painter_at(rail_rect);
        let rail_r = palette.ctrl_radius(12.0);
        painter.rect_filled(rail_rect, rail_r, palette.well());
        painter.rect_stroke(rail_rect, rail_r, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);

        let cols = 4usize;
        let rows = 2usize;
        let cell_w = rail_rect.width() / cols as f32;
        let cell_h = rail_rect.height() / rows as f32;
        for (idx, option) in Panel::ALL.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let cell = Rect::from_min_size(
                Pos2::new(
                    rail_rect.left() + col as f32 * cell_w,
                    rail_rect.top() + row as f32 * cell_h,
                ),
                Vec2::new(cell_w, cell_h),
            )
            .shrink2(Vec2::new(3.0, 3.0));
            let resp = ui.interact(
                cell,
                ui.scope_id().with(("burnst_rail_btn", idx)),
                Sense::click(),
            );
            let selected = *option == panel;
            let cell_r = rail_r.saturating_sub(3).max(5);
            if selected {
                painter.rect_filled(cell, cell_r, palette.accent_soft());
                painter.rect_stroke(cell, cell_r, Stroke::new(1.0, with_alpha(palette.accent, 120)), StrokeKind::Inside);
            } else if resp.hovered() {
                painter.rect_filled(cell, cell_r, with_alpha(palette.surface_hover, 170));
            }
            let icon_col = if selected {
                palette.accent
            } else if resp.hovered() {
                palette.text
            } else {
                palette.text_muted
            };
            draw_icon(
                &painter,
                Rect::from_center_size(Pos2::new(cell.center().x, cell.top() + 18.0), Vec2::splat(15.0)),
                option.icon(),
                icon_col,
            );
            let label_col = if selected {
                palette.text
            } else {
                mix(palette.text_muted, palette.text, if resp.hovered() { 0.8 } else { 0.25 })
            };
            painter.text(
                Pos2::new(cell.center().x, cell.top() + 34.0),
                Align2::CENTER_CENTER,
                option.label(),
                if selected { semibold(10.2) } else { font(10.2) },
                label_col,
            );
            if resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() && !selected {
                state.panel = Some(*option);
            }
            let _ = resp.on_hover_text(option.label());
        }
    }

    // Subtle divider below rail.
    ui.painter().line_segment(
        [
            Pos2::new(panel_rect.left() + 14.0, rail_rect.bottom() + 10.0),
            Pos2::new(panel_rect.right() - 14.0, rail_rect.bottom() + 10.0),
        ],
        Stroke::new(1.0, with_alpha(palette.border, 95)),
    );

    // ── Scrollable Body ──
    let body_rect = Rect::from_min_max(
        Pos2::new(panel_rect.left() + 14.0, rail_rect.bottom() + 18.0),
        Pos2::new(panel_rect.right() - 14.0, panel_rect.bottom() - 10.0),
    );
    let mut body_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(body_rect)
            .layout(Layout::top_down(Align::Min))
            .id_salt("burnst_panel_body"),
    );
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut body_ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            match panel {
                Panel::Shield => shield_content(ui, state, &palette),
                Panel::Security => show_security_panel(ui, state, &palette),
                Panel::Vault => show_vault_panel(ui, state, &palette),
                Panel::Tor => show_tor_panel(ui, state, &palette),
                Panel::Bookmarks => show_bookmarks_panel(ui, state, &palette),
                Panel::Appearance => appearance_content(ui, state, &palette),
                Panel::Extensions => extensions_content(ui, state, &palette),
                Panel::Settings => settings_content(ui, state, &palette),
            }
            ui.add_space(10.0);
        });

    // Zero per-frame clone + debounced disk save (never stalls slider drags!).
    let had_input = ctx.input(|i| {
        i.pointer.any_released()
            || i.pointer.any_click()
            || i.pointer.primary_down()
            || !i.events.is_empty()
    });
    if had_input {
        state.sync_settings_dirty();
    }
    state.refresh_theme(&ctx);
}

// ───────────────────────────── Shield ─────────────────────────────

fn shield_content(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    let stats = state.shield.stats().clone();
    let on = state.shield_active();
    let loading = state.shield_loading;

    // Hero card.
    let width = ui.available_width();
    let (hero, _) = ui.allocate_exact_size(Vec2::new(width, 96.0), Sense::hover());
    {
        let painter = ui.painter_at(hero);
        let radius = palette.ctrl_radius(14.0);
        let fill = palette.card();
        painter.rect_filled(hero, radius, fill);
        painter.rect_stroke(
            hero,
            radius,
            Stroke::new(1.0, if on { with_alpha(palette.accent, 95) } else { palette.separator() }),
            StrokeKind::Inside,
        );
        // Ember status rule on the left replaces the washed tinted card.
        if on {
            let rule = Rect::from_min_size(Pos2::new(hero.left(), hero.top() + 16.0), Vec2::new(3.0, hero.height() - 32.0));
            painter.rect_filled(rule, 2u8, palette.accent);
        }
        let glyph_center = Pos2::new(hero.left() + 42.0, hero.center().y);
        let glyph_color = if on { palette.accent } else { palette.text_muted };
        draw_icon(
            &painter,
            Rect::from_center_size(glyph_center, Vec2::splat(32.0)),
            if on { Icon::ShieldCheck } else { Icon::Shield },
            glyph_color,
        );
        let text_x = hero.left() + 78.0;
        let max_w = (hero.right() - 14.0 - text_x).max(40.0);
        let title = if loading {
            "Chargement des listes…"
        } else if on {
            "Protection active"
        } else {
            "Protection désactivée"
        };
        let level = match state.settings.shield.level {
            ProtectionLevel::Standard => "Standard",
            ProtectionLevel::Strict => "Strict",
            ProtectionLevel::Off => "Off",
        };
        let g = painter.layout_no_wrap(level.into(), semibold(10.0), palette.text_muted);
        let pill = Rect::from_min_size(
            Pos2::new(hero.right() - 12.0 - g.size().x - 14.0, hero.top() + 12.0),
            Vec2::new(g.size().x + 14.0, 19.0),
        );
        painter.rect_filled(pill, 9u8, palette.well());
        painter.rect_stroke(pill, 9u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
        painter.text(pill.center(), Align2::CENTER_CENTER, level, semibold(10.0), palette.text_muted);

        let title_w = (pill.left() - 8.0 - text_x).max(40.0);
        let title = truncate(&painter, title, semibold(14.0), title_w, palette.text);
        painter.text(Pos2::new(text_x, hero.top() + 26.0), Align2::LEFT_CENTER, title, semibold(14.0), palette.text);
        let line = format!(
            "{} règles réseau · {} cosmétiques",
            compact_count(stats.network_rules),
            compact_count(stats.cosmetic_rules)
        );
        let line = truncate(&painter, &line, font(11.0), max_w, palette.text_muted);
        painter.text(Pos2::new(text_x, hero.top() + 47.0), Align2::LEFT_CENTER, line, font(11.0), palette.text_muted);
        let status = if loading {
            "Lecture des listes locales…"
        } else if !state.shield_errors.is_empty() {
            "Certaines listes n'ont pas pu être lues"
        } else if !on {
            "Bouclier désactivé pour tous les sites"
        } else {
            "Listes chargées et prêtes"
        };
        let status_color = if loading {
            palette.accent
        } else if !state.shield_errors.is_empty() {
            palette.warning
        } else if !on {
            palette.text_muted
        } else {
            palette.success
        };
        painter.circle_filled(Pos2::new(text_x + 4.0, hero.top() + 67.0), 3.0, status_color);
        let status = truncate(&painter, status, font(10.8), max_w - 12.0, palette.text_muted);
        painter.text(Pos2::new(text_x + 13.0, hero.top() + 67.0), Align2::LEFT_CENTER, status, font(10.8), palette.text_muted);
    }

    section_header(ui, palette, "Niveau de protection", Some("Standard équilibre compatibilité ; Strict renforce le blocage tiers."));
    let mut level = state.settings.shield.level;
    let options = [
        (ProtectionLevel::Standard, "Standard"),
        (ProtectionLevel::Strict, "Strict"),
        (ProtectionLevel::Off, "Désactivé"),
    ];
    if segmented(ui, &options, &mut level, palette) {
        state.settings.shield.level = level;
    }

    card(ui, palette, |ui| {
        let _ = toggle_row(ui, palette, "Filtrage cosmétique", "Masque les bannières et widgets publicitaires", &mut state.settings.shield.cosmetic_filtering);
        let _ = toggle_row(ui, palette, "Traqueurs connus", "Réseaux pub, analytique et pixels de suivi", &mut state.settings.shield.block_known_trackers);
        let _ = toggle_row(ui, palette, "Nettoyage des liens", "Retire utm_*, fbclid, gclid des URL", &mut state.settings.shield.strip_tracking_params);
        let _ = toggle_row(ui, palette, "Forcer HTTPS", "Mise à niveau sécurisée des pages HTTP", &mut state.settings.shield.upgrade_https);
    });

    section_header(ui, palette, "Listes de filtres", Some("Format EasyList / uBlock et fichiers hosts."));
    card(ui, palette, |ui| {
        let count = state.settings.shield.lists.len();
        for index in 0..count {
            let list = state.settings.shield.lists[index].clone();
            let row = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover()).0;
            let painter = ui.painter();
            if index > 0 {
                painter.line_segment(
                    [Pos2::new(row.left(), row.top()), Pos2::new(row.right(), row.top())],
                    Stroke::new(1.0, with_alpha(palette.border, 95)),
                );
            }
            let name = truncate(painter, &list.name, font(12.2), row.width() - 54.0, palette.text);
            painter.text(Pos2::new(row.left(), row.top() + 14.0), Align2::LEFT_CENTER, name, font(12.2), palette.text);
            let sub = if list.kind == "hosts" { "Fichier hosts" } else { "Liste EasyList" };
            painter.text(Pos2::new(row.left(), row.top() + 30.0), Align2::LEFT_CENTER, sub, font(10.5), palette.text_muted);
            let toggle_rect = Rect::from_min_size(Pos2::new(row.right() - 38.0, row.center().y - 11.0), Vec2::new(38.0, 22.0));
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(toggle_rect)
                    .layout(Layout::left_to_right(Align::Center))
                    .id_salt(("burnst_list_toggle", index)),
            );
            let mut enabled = list.enabled;
            if toggle(&mut child, &mut enabled, palette) {
                state.settings.shield.lists[index].enabled = enabled;
            }
        }
        let builtin_row = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover()).0;
        let painter = ui.painter();
        painter.line_segment(
            [Pos2::new(builtin_row.left(), builtin_row.top()), Pos2::new(builtin_row.right(), builtin_row.top())],
            Stroke::new(1.0, with_alpha(palette.border, 95)),
        );
        painter.text(
            Pos2::new(builtin_row.left(), builtin_row.center().y + 2.0),
            Align2::LEFT_CENTER,
            "Liste intégrée Burn.st · toujours active",
            font(10.8),
            palette.text_muted,
        );
    });

    section_header(ui, palette, "Tester une adresse", Some("Vérifie une URL contre les listes chargées."));
    let resp = text_input(ui, "shield-test-url", &mut state.shield_test_url, "https://securepubads.g.doubleclick.net/…", palette);
    let submit_by_enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    ui.horizontal(|ui| {
        if accent_button(ui, palette, "Tester", 104.0).clicked() || submit_by_enter {
            state.run_shield_test();
        }
        if secondary_button(ui, palette, "Effacer", 84.0).clicked() {
            state.shield_test_url.clear();
            state.shield_test_result = None;
        }
    });
    if let Some(result) = &state.shield_test_result {
        shield_result_card(ui, palette, result);
    }
    for err in &state.shield_errors {
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
        ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, format!("• {err}"), font(10.5), palette.warning);
    }
}

fn shield_result_card(ui: &mut Ui, palette: &Palette, result: &ShieldTestResult) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let (tone, title, detail) = if result.blocked {
        (palette.danger, "Requête bloquée", format!("Règle : {}", result.rule))
    } else if result.exception {
        (palette.warning, "Autorisée par exception", format!("Exception : {}", result.rule))
    } else {
        (palette.text_muted, "Aucune règle correspondante", "Cette URL passerait à travers le bouclier.".to_string())
    };
    let r = palette.ctrl_radius(12.0);
    painter.rect_filled(rect, r, mix(palette.card(), tone, 0.10));
    painter.rect_stroke(rect, r, Stroke::new(1.0, with_alpha(tone, 115)), StrokeKind::Inside);
    painter.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 3.8, tone);
    painter.text(Pos2::new(rect.left() + 28.0, rect.top() + 20.0), Align2::LEFT_CENTER, title, semibold(12.0), palette.text);
    let detail = truncate(&painter, &detail, font(10.8), rect.width() - 28.0, palette.text_muted);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 40.0), Align2::LEFT_CENTER, detail, font(10.8), palette.text_muted);
}

// ─────────────────────────── Appearance ───────────────────────────

fn appearance_content(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    section_header(ui, palette, "Thèmes", Some("Cinq ambiances complètes appliquées en direct."));
    let width = ui.available_width();
    let gap = 8.0;
    let card_w = (width - gap) * 0.5;
    let card_h = 84.0;
    let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(width, 3.0 * card_h + 2.0 * gap), Sense::hover());
    for (index, (name, description)) in THEME_DESCRIPTIONS.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let rect = Rect::from_min_size(
            Pos2::new(grid_rect.left() + col as f32 * (card_w + gap), grid_rect.top() + row as f32 * (card_h + gap)),
            Vec2::new(if index == 4 { width } else { card_w }, card_h),
        );
        let resp = ui.interact(rect, ui.scope_id().with(("burnst_theme_card", index)), Sense::click());
        let preview = Palette::from_theme(&Theme::builtin(*name));
        let selected = state.settings.appearance.theme == name.as_str()
            || ThemeName::parse(&state.settings.appearance.theme) == Some(*name);
        let painter = ui.painter_at(rect);
        let radius = 12u8;

        // Miniature browser window silhouette.
        painter.rect_filled(rect, radius, preview.chrome_bg());
        let mini_vp = Rect::from_min_max(
            Pos2::new(rect.left() + 8.0, rect.top() + 26.0),
            Pos2::new(rect.right() - 8.0, rect.bottom() - 32.0),
        );
        painter.rect_filled(mini_vp, 5u8, preview.surface);
        painter.rect_stroke(mini_vp, 5u8, Stroke::new(1.0, preview.separator()), StrokeKind::Inside);

        // Mini tab pills + accent bar inside top bar.
        let tab1 = Rect::from_min_size(Pos2::new(rect.left() + 9.0, rect.top() + 9.0), Vec2::new(34.0, 11.0));
        let tab2 = Rect::from_min_size(Pos2::new(tab1.right() + 4.0, rect.top() + 10.0), Vec2::new(24.0, 9.0));
        painter.rect_filled(tab1, 4u8, preview.tab_active());
        painter.rect_filled(tab2, 3u8, with_alpha(preview.surface, 130));
        let bar = Rect::from_min_size(Pos2::new(rect.right() - 38.0, rect.top() + 11.0), Vec2::new(28.0, 7.0));
        painter.rect_filled(bar, 3.5, preview.accent);

        painter.rect_stroke(
            rect.shrink(0.5),
            radius,
            Stroke::new(
                if selected { 1.8 } else { 1.0 },
                if selected {
                    palette.accent
                } else if resp.hovered() {
                    preview.accent
                } else {
                    with_alpha(preview.border, 185)
                },
            ),
            StrokeKind::Inside,
        );
        painter.text(Pos2::new(rect.left() + 11.0, rect.bottom() - 20.0), Align2::LEFT_CENTER, name.as_str(), semibold(12.0), preview.text);
        painter.text(Pos2::new(rect.left() + 11.0, rect.bottom() - 8.5), Align2::LEFT_CENTER, *description, font(9.8), preview.text_muted);
        if selected {
            let check_center = Pos2::new(rect.right() - 15.0, rect.bottom() - 15.0);
            painter.circle_filled(check_center, 7.5, palette.accent);
            draw_icon(&painter, Rect::from_center_size(check_center, Vec2::splat(11.0)), Icon::Check, palette.accent_text);
        }
        if resp.hovered() && !selected {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.settings.appearance.theme = name.as_str().to_string();
        }
    }

    section_header(ui, palette, "Couleur d'accent", Some("Sélection rapide ou code hexadécimal."));
    card(ui, palette, |ui| {
        let current = state.settings.appearance.resolve_theme().accent;
        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
        let spacing = row_rect.width() / ACCENTS.len() as f32;
        let mut clicked: Option<&str> = None;
        for (index, hex) in ACCENTS.iter().enumerate() {
            let center = Pos2::new(row_rect.left() + spacing * (index as f32 + 0.5), row_rect.center().y);
            let resp = ui.interact(
                Rect::from_center_size(center, Vec2::splat(32.0)),
                ui.scope_id().with(("burnst_accent", index)),
                Sense::click(),
            );
            let color = crate::color::hex(hex, palette.accent);
            let painter = ui.painter();
            let selected = current.eq_ignore_ascii_case(hex);
            if selected || resp.hovered() {
                painter.circle_stroke(
                    center,
                    14.5,
                    Stroke::new(if selected { 1.8 } else { 1.2 }, if selected { palette.text } else { with_alpha(palette.text_muted, 150) }),
                );
            }
            painter.circle_filled(center, 10.5, color);
            if selected {
                let lum = (0.2126 * color.r() as f32 + 0.7152 * color.g() as f32 + 0.0722 * color.b() as f32) / 255.0;
                let ink = if lum > 0.35 { Color32::from_rgb(23, 11, 5) } else { Color32::WHITE };
                draw_icon(painter, Rect::from_center_size(center, Vec2::splat(12.0)), Icon::Check, ink);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                clicked = Some(hex);
            }
        }
        if let Some(hex) = clicked {
            state.settings.appearance.accent_color = hex.to_string();
        }
        ui.add_space(4.0);
        let label = ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover()).0;
        ui.painter().text(Pos2::new(label.left(), label.center().y), Align2::LEFT_CENTER, "Code hexadécimal", font(10.8), palette.text_muted);
        let resp = text_input(ui, "accent-hex", &mut state.settings.appearance.accent_color, "#ff6b35", palette);
        if resp.lost_focus() && parse_hex_color(&state.settings.appearance.accent_color).is_none() {
            state.settings.appearance.accent_color = format!("#{:02x}{:02x}{:02x}", palette.accent.r(), palette.accent.g(), palette.accent.b());
        }
    });

    section_header(ui, palette, "Forme & mouvement", None);
    card(ui, palette, |ui| {
        let mut radius = state.settings.appearance.corner_radius as f32;
        let before = radius;
        if slider_row(ui, palette, "Arrondi des angles", &format!("{} px", before.round() as u8), &mut radius, 4.0..=22.0) || radius != before {
            state.settings.appearance.corner_radius = radius.round().clamp(4.0, 22.0) as u8;
        }
        ui.add_space(4.0);
        let mut font_size = state.settings.appearance.font_size;
        let before_size = font_size;
        if slider_row(ui, palette, "Taille du texte", &format!("{:.0} px", before_size), &mut font_size, 11.0..=20.0) || font_size != before_size {
            state.settings.appearance.font_size = font_size.round();
        }
        ui.add_space(4.0);
        let _ = toggle_row(ui, palette, "Translucidité", "Surfaces vitrées selon le thème", &mut state.settings.appearance.translucent);
        let _ = toggle_row(ui, palette, "Animations", "Transitions douces des contrôles", &mut state.settings.appearance.animations);
        let _ = toggle_row(ui, palette, "Réduire les mouvements", "Désactive les transitions animées", &mut state.settings.appearance.reduce_motion);
    });

    section_header(ui, palette, "Densité", Some("Ajuste l'espacement général."));
    let current_density = state.settings.appearance.density.clone();
    let mut density: &str = current_density.as_str();
    let options = [("compact", "Compact"), ("comfortable", "Confortable"), ("cozy", "Aéré")];
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("burnst_density"));
    if segmented(&mut child, &options, &mut density, palette) {
        state.settings.appearance.density = density.to_string();
    }

    section_header(ui, palette, "Widgets d'accueil", Some("Activez et réordonnez les cartes."));
    card(ui, palette, |ui| {
        let mut move_up: Option<usize> = None;
        let mut move_down: Option<usize> = None;
        let total = state.settings.appearance.new_tab_widgets.len();
        for (index, widget) in state.settings.appearance.new_tab_widgets.iter_mut().enumerate() {
            let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
            let painter = ui.painter_at(row);
            let label = widget_label(&widget.id);
            let text = truncate(&painter, label, font(12.2), row.width() - 120.0, palette.text);
            painter.text(Pos2::new(row.left() + 2.0, row.center().y), Align2::LEFT_CENTER, text, font(12.2), palette.text);

            for (slot, symbol, enabled, target) in [
                (0usize, "↑", index > 0, &mut move_up),
                (1usize, "↓", index + 1 < total, &mut move_down),
            ] {
                let btn = Rect::from_center_size(
                    Pos2::new(row.right() - 96.0 + slot as f32 * 24.0, row.center().y),
                    Vec2::splat(22.0),
                );
                let resp = ui.interact(btn, ui.scope_id().with(("burnst_widget_move", index, slot)), Sense::click());
                if enabled {
                    if resp.hovered() {
                        ui.painter().rect_filled(btn, 6u8, palette.surface_hover);
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    painter.text(btn.center(), Align2::CENTER_CENTER, symbol, semibold(11.5), if resp.hovered() { palette.text } else { palette.text_muted });
                    if resp.clicked() {
                        *target = Some(index);
                    }
                } else {
                    painter.text(btn.center(), Align2::CENTER_CENTER, symbol, semibold(11.5), with_alpha(palette.text_muted, 65));
                }
            }

            let track = Rect::from_center_size(Pos2::new(row.right() - 22.0, row.center().y), Vec2::new(36.0, 20.0));
            let resp = ui.interact(track, ui.scope_id().with(("burnst_widget_toggle", index)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let on = widget.enabled;
            let t = ui.ctx().animate_bool_responsive(resp.id, on);
            painter.rect_filled(track, 10u8, mix(palette.well(), palette.accent, t));
            if t < 0.99 {
                painter.rect_stroke(track, 10u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
            }
            let knob_x = track.left() + 10.0 + (track.width() - 20.0) * t;
            painter.circle_filled(Pos2::new(knob_x, track.center().y), 7.0, mix(palette.text, palette.accent_text, t));
            if resp.clicked() {
                widget.enabled = !on;
            }
        }
        if let Some(index) = move_up {
            state.settings.appearance.new_tab_widgets.swap(index, index - 1);
        }
        if let Some(index) = move_down {
            state.settings.appearance.new_tab_widgets.swap(index, index + 1);
        }
    });
}

fn slider_row(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    value_text: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let painter = ui.painter();
    painter.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, font(12.2), palette.text);
    painter.text(Pos2::new(rect.right(), rect.center().y), Align2::RIGHT_CENTER, value_text, semibold(11.2), palette.accent);
    slider(ui, value, range, palette)
}

// ─────────────────────────── Extensions ───────────────────────────

fn extensions_content(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    section_header(ui, palette, "Convertir une extension", Some("Chrome (MV2/MV3) ou Firefox vers un paquet normalisé."));
    let label1 = ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover()).0;
    ui.painter().text(Pos2::new(label1.left(), label1.center().y), Align2::LEFT_CENTER, "Dossier source", font(10.8), palette.text_muted);
    text_input(ui, "ext-source", &mut state.ext_source, r"C:\chemin\vers\extension", palette);
    ui.horizontal(|ui| {
        let convert = accent_button(ui, palette, "Convertir", 108.0);
        let example = secondary_button(ui, palette, "Essayer l'exemple", 148.0);
        let source_ready = !state.ext_source.trim().is_empty() && PathBuf::from(state.ext_source.trim()).join("manifest.json").is_file();
        let example_dir = BurnstUi::example_extension_dir();
        if (convert.clicked() || (source_ready && ui.input(|i| i.key_pressed(Key::Enter)))) && !state.ext_source.trim().is_empty() {
            let source = PathBuf::from(state.ext_source.trim());
            state.convert_extension(&source);
        }
        if example.clicked() {
            if let Some(dir) = example_dir {
                state.ext_source = dir.to_string_lossy().to_string();
                state.convert_extension(&dir);
            } else {
                state.ext_message = Some(Err("L'exemple chrome-mv3-news-tidy est introuvable.".into()));
            }
        }
    });
    if let Some(message) = &state.ext_message {
        let (text, color) = match message {
            Ok(text) => (text.as_str(), palette.success),
            Err(text) => (text.as_str(), palette.danger),
        };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 10u8, mix(palette.card(), color, 0.12));
        painter.rect_stroke(rect, 10u8, Stroke::new(1.0, with_alpha(color, 100)), StrokeKind::Inside);
        let text = truncate(&painter, text, font(11.2), rect.width() - 24.0, palette.text);
        painter.text(Pos2::new(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, text, font(11.2), palette.text);
    }

    section_header(
        ui,
        palette,
        "Extensions converties",
        Some(&format!("{} paquet(s)", state.extensions.len())),
    );
    if state.extensions.is_empty() {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 96.0), Sense::hover());
        let painter = ui.painter_at(rect);
        let radius = palette.ctrl_radius(16.0);
        painter.rect_filled(rect, radius, palette.card());
        painter.rect_stroke(rect, radius, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
        let icon_center = Pos2::new(rect.left() + 34.0, rect.center().y);
        painter.circle_filled(icon_center, 19.0, palette.well());
        draw_icon(&painter, Rect::from_center_size(icon_center, Vec2::splat(20.0)), Icon::Folder, palette.text_muted);
        painter.text(Pos2::new(rect.left() + 64.0, rect.center().y - 11.0), Align2::LEFT_CENTER, "Aucune extension convertie", semibold(12.2), palette.text);
        painter.text(Pos2::new(rect.left() + 64.0, rect.center().y + 9.0), Align2::LEFT_CENTER, "Les paquets convertis apparaîtront ici.", font(10.8), palette.text_muted);
    } else {
        for report in &state.extensions {
            extension_card(ui, palette, report);
        }
    }
}

fn extension_card(ui: &mut Ui, palette: &Palette, report: &burnst_ext::ConversionReport) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 98.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = palette.ctrl_radius(16.0);
    painter.rect_filled(rect, radius, palette.card());
    painter.rect_stroke(rect, radius, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);

    let name = truncate(&painter, &report.name, semibold(12.8), rect.width() - 120.0, palette.text);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 20.0), Align2::LEFT_CENTER, name, semibold(12.8), palette.text);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 38.0), Align2::LEFT_CENTER, format!("v{} · {}", report.version, report.source_browser), font(10.5), palette.text_muted);

    let pct = (report.completeness * 100.0).round() as i32;
    let tone = if report.fully_supported { palette.success } else if pct >= 75 { palette.warning } else { palette.danger };
    let label = format!("{pct} %");
    let g = painter.layout_no_wrap(label.clone(), semibold(10.8), tone);
    let pill = Rect::from_min_size(Pos2::new(rect.right() - 14.0 - g.size().x - 16.0, rect.top() + 12.0), Vec2::new(g.size().x + 16.0, 21.0));
    painter.rect_filled(pill, 10u8, mix(palette.card(), tone, 0.18));
    painter.text(pill.center(), Align2::CENTER_CENTER, label, semibold(10.8), tone);

    let track = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.top() + 54.0), Vec2::new(rect.width() - 28.0, 5.0));
    painter.rect_filled(track, 3u8, palette.well());
    let fill_w = track.width() * report.completeness.clamp(0.0, 1.0);
    painter.rect_filled(Rect::from_min_size(track.min, Vec2::new(fill_w, track.height())), 3u8, tone);

    let detail = if !report.unsupported_permissions.is_empty() {
        format!("Non prises en charge : {}", report.unsupported_permissions.join(", "))
    } else if !report.partial_capabilities.is_empty() {
        format!("Partielles : {}", report.partial_capabilities.join(", "))
    } else {
        "Toutes les capacités déclarées sont compatibles.".to_string()
    };
    let detail_color = if report.unsupported_permissions.is_empty() && report.partial_capabilities.is_empty() { palette.text_muted } else { palette.warning };
    let detail = truncate(&painter, &detail, font(10.5), rect.width() - 28.0, detail_color);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 74.0), Align2::LEFT_CENTER, detail, font(10.5), detail_color);
    painter.text(Pos2::new(rect.left() + 14.0, rect.top() + 88.0), Align2::LEFT_CENTER, format!("{} fichiers · {} capacités", report.files_copied, report.capabilities.len()), font(10.0), palette.text_muted);
}

// ──────────────────────────── Settings ────────────────────────────

fn settings_content(ui: &mut Ui, state: &mut BurnstUi, palette: &Palette) {
    section_header(ui, palette, "Recherche & démarrage", None);
    let engines: Vec<(String, bool)> = state
        .settings
        .search_engines
        .iter()
        .map(|e| (e.name.clone(), e.id == state.settings.default_search_engine))
        .collect();
    if let Some(index) = chip_flow(ui, palette, &engines) {
        if let Some(engine) = state.settings.search_engines.get(index) {
            state.settings.default_search_engine = engine.id.clone();
        }
    }
    let home_label = ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover()).0;
    ui.painter().text(Pos2::new(home_label.left(), home_label.center().y), Align2::LEFT_CENTER, "Page d'accueil", font(10.8), palette.text_muted);
    text_input(ui, "settings-homepage", &mut state.settings.general.homepage, "burnst://start", palette);
    let current_startup = state.settings.general.startup.clone();
    let mut startup: &str = current_startup.as_str();
    let startup_options = [("new_tab", "Nouvel onglet"), ("restore", "Restaurer la session")];
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("burnst_startup"));
    if segmented(&mut child, &startup_options, &mut startup, palette) {
        state.settings.general.startup = startup.to_string();
    }

    section_header(ui, palette, "Vie privée", Some("Appliqué au moteur et au bouclier Burn.st."));
    card(ui, palette, |ui| {
        let current_cookies = state.settings.privacy.third_party_cookies.clone();
        let mut cookies: &str = current_cookies.as_str();
        let cookie_label = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover()).0;
        ui.painter().text(Pos2::new(cookie_label.left(), cookie_label.center().y), Align2::LEFT_CENTER, "Cookies tiers", font(11.8), palette.text);
        let options = [("block", "Bloquer"), ("partition", "Cloisonner"), ("allow", "Autoriser")];
        if segmented(ui, &options, &mut cookies, palette) {
            state.settings.privacy.third_party_cookies = cookies.to_string();
        }
        ui.add_space(4.0);
        let _ = toggle_row(ui, palette, "Protection empreinte", "Uniformise les API exposées", &mut state.settings.privacy.fingerprinting_protection);
        let _ = toggle_row(ui, palette, "Do Not Track", "Envoie l'en-tête DNT", &mut state.settings.privacy.do_not_track);
        let _ = toggle_row(ui, palette, "Global Privacy Control", "Refus de vente des données (GPC)", &mut state.settings.privacy.global_privacy_control);
        let _ = toggle_row(ui, palette, "HTTPS uniquement", "Refuse les pages non chiffrées", &mut state.settings.privacy.https_only);
        let _ = toggle_row(ui, palette, "Navigation sûre", "Alerte avant domaines suspects", &mut state.settings.privacy.safe_browsing);
    });

    section_header(ui, palette, "Performances", Some("Empreinte mémoire minimale."));
    card(ui, palette, |ui| {
        let _ = toggle_row(ui, palette, "Économiseur mémoire", "Décharge les onglets inactifs", &mut state.settings.general.memory_saver.enabled);
        let mut max_tabs = state.settings.general.memory_saver.max_active_tabs as f32;
        let before = max_tabs;
        if slider_row(ui, palette, "Onglets actifs maximum", &format!("{:.0}", before), &mut max_tabs, 2.0..=24.0) || max_tabs != before {
            state.settings.general.memory_saver.max_active_tabs = max_tabs.round().clamp(2.0, 24.0) as u32;
        }
        ui.add_space(4.0);
        let mut sleep = state.settings.general.memory_saver.tab_sleep_after_seconds as f32;
        let before_sleep = sleep;
        let minutes = (before_sleep / 60.0).round() as u32;
        if slider_row(ui, palette, "Mise en veille après", &format!("{minutes} min"), &mut sleep, 60.0..=3600.0) || sleep != before_sleep {
            state.settings.general.memory_saver.tab_sleep_after_seconds = (sleep.round() as u32 / 30 * 30).max(30);
        }
        ui.add_space(4.0);
        let _ = toggle_row(ui, palette, "Accélération matérielle", "Rendu GPU et décodage vidéo", &mut state.settings.general.hardware_acceleration);
        let _ = toggle_row(ui, palette, "Alerte fermeture", "Confirme la fermeture multi-onglets", &mut state.settings.general.warn_on_close_multiple_tabs);
    });

    section_header(ui, palette, "Raccourcis clavier", None);
    card(ui, palette, |ui| {
        let rows: [(&str, &str, &str, &str); 8] = [
            ("Ctrl", "", "T", "Nouvel onglet"),
            ("Ctrl", "", "L", "Barre d'adresse"),
            ("Ctrl", "", "R", "Actualiser"),
            ("Ctrl", "", "D", "Favori"),
            ("Ctrl", "Maj", "B", "Panneau favoris"),
            ("Ctrl", "Maj", "O", "Bouclier"),
            ("Ctrl", "Maj", "E", "Extensions"),
            ("Ctrl", "", ",", "Réglages"),
        ];
        for (i, (mod1, mod2, key, action)) in rows.into_iter().enumerate() {
            let row = ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover()).0;
            if i > 0 {
                ui.painter().line_segment(
                    [Pos2::new(row.left(), row.top()), Pos2::new(row.right(), row.top())],
                    Stroke::new(1.0, with_alpha(palette.border, 75)),
                );
            }
            let mut x = row.left();
            for part in [mod1, mod2, key] {
                if part.is_empty() {
                    continue;
                }
                let w = (part.len() as f32 * 6.4 + 13.0).max(22.0);
                let pill = Rect::from_min_size(Pos2::new(x, row.center().y - 9.0), Vec2::new(w, 18.0));
                ui.painter().rect_filled(pill, 5u8, palette.well());
                ui.painter().rect_stroke(pill, 5u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
                ui.painter().text(pill.center(), Align2::CENTER_CENTER, part, semibold(9.8), palette.text);
                x += w + 4.0;
            }
            ui.painter().text(Pos2::new(row.right(), row.center().y), Align2::RIGHT_CENTER, action, font(11.2), palette.text_muted);
        }
    });

    // About footer with bespoke Burn.st mark.
    let (about, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());
    let painter = ui.painter_at(about);
    let badge_rect = Rect::from_min_size(Pos2::new(about.left(), about.top() + 8.0), Vec2::splat(34.0));
    draw_brand_mark(&painter, badge_rect, palette);
    painter.text(Pos2::new(badge_rect.right() + 12.0, about.top() + 18.0), Align2::LEFT_CENTER, "Burn.st 0.1.0", semibold(13.2), palette.text);
    let sub = truncate(&painter, "Navigateur Rust sur Servo · MPL-2.0", font(10.5), about.width() - 48.0, palette.text_muted);
    painter.text(Pos2::new(badge_rect.right() + 12.0, about.top() + 34.0), Align2::LEFT_CENTER, sub, font(10.5), palette.text_muted);
    let path_line = truncate(&painter, &format!("{}", state.settings_path.display()), font(9.8), about.width(), with_alpha(palette.text_muted, 180));
    painter.text(Pos2::new(about.left(), about.top() + 52.0), Align2::LEFT_CENTER, path_line, font(9.8), with_alpha(palette.text_muted, 180));
}

/// Selectable chips laid out in rows. Returns the index clicked this frame.
pub(crate) fn chip_flow(ui: &mut Ui, palette: &Palette, items: &[(String, bool)]) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let width = ui.available_width();
    let font_id = semibold(11.2);
    let mut x = 0.0;
    let mut row = 0usize;
    let mut placements = Vec::with_capacity(items.len());
    for (text, _) in items {
        let text_w = ui.painter().layout_no_wrap(text.clone(), font_id.clone(), palette.text).size().x;
        let chip_w = text_w + 22.0;
        if x > 0.0 && x + chip_w > width {
            x = 0.0;
            row += 1;
        }
        placements.push((x, row, chip_w));
        x += chip_w + 6.0;
    }
    let rows = row + 1;
    let height = rows as f32 * 28.0 + (rows.saturating_sub(1)) as f32 * 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let mut clicked = None;
    for (index, ((text, active), (px, r, w))) in items.iter().zip(placements.iter()).enumerate() {
        let chip = Rect::from_min_size(Pos2::new(rect.left() + px, rect.top() + *r as f32 * 34.0), Vec2::new(*w, 28.0));
        let id = Id::unique(("burnst_chip", index, text));
        let resp = ui.interact(chip, id, Sense::click());
        let painter = ui.painter();
        let cr = palette.ctrl_radius(9.0);
        if *active {
            painter.rect_filled(chip, cr, palette.accent);
        } else {
            painter.rect_filled(chip, cr, if resp.hovered() { palette.surface_hover } else { palette.well() });
            painter.rect_stroke(
                chip,
                cr,
                Stroke::new(1.0, if resp.hovered() { with_alpha(palette.accent, 110) } else { palette.separator() }),
                StrokeKind::Inside,
            );
        }
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            text,
            if *active { semibold(11.2) } else { font(11.2) },
            if *active { palette.accent_text } else { palette.text_muted },
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(index);
        }
    }
    clicked
}

#[allow(dead_code)]
fn _unused(_: fn(&mut Ui, &Palette, &str, f32) -> Response) {
    let _ = (icon_button, badge, bold, host_color);
}


