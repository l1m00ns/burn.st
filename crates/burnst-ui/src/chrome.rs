//! Burn.st browser chrome: tab strip, navigation bar and address bar.

use std::time::Duration;

use burnst_core::resolve_address_bar;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{
    Align2, Color32, CursorIcon, FontId, Frame, Id, Key, Modifiers, Panel, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::color::{host_color, with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::widgets::{bold, font, semibold, truncate};
use crate::{compact_count, panels, BurnstUi, Panel as SidePanel};

pub const TAB_BAR_HEIGHT: f32 = 44.0;
pub const NAV_BAR_HEIGHT: f32 = 54.0;
pub const SIDE_PANEL_WIDTH: f32 = 368.0;

pub fn address_id() -> Id {
    Id::unique("burnst-address-input")
}

/// Move keyboard focus into the address bar (used by the start page).
pub fn focus_address(ctx: &egui::Context) {
    ctx.memory_mut(|m| m.request_focus(address_id()));
}

/// Metadata about a tab, supplied by the embedder (Servoshell or the preview app).
#[derive(Debug, Clone)]
pub struct TabInfo {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub favicon: Option<egui::load::SizedTexture>,
}

impl TabInfo {
    pub fn display_title(&self) -> String {
        let title = self.title.trim();
        if !title.is_empty() {
            title.to_string()
        } else if self.url.is_empty() || self.url == "burnst://start" {
            "Nouvel onglet".into()
        } else {
            self.url.clone()
        }
    }

    pub fn host(&self) -> String {
        burnst_shield::host_from_url(&self.url).unwrap_or_else(|| "burnst".into())
    }
}

/// Commands emitted by the chrome towards the embedder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChromeAction {
    Back,
    Forward,
    Reload,
    Stop,
    Go(String),
    SelectTab(u64),
    CloseTab(u64),
    NewTab,
    NewWindow,
}

#[derive(Debug, Clone, Default)]
pub struct ChromeOutput {
    pub actions: Vec<ChromeAction>,
    /// Bottom edge of the chrome in logical pixels; the web view starts here.
    pub toolbar_bottom: f32,
    /// Width occupied by the side panel, if open.
    pub panel_width: f32,
}

/// Draw the full chrome and handle its shortcuts. Must be called with the root
/// `Ui` before the web view area is laid out.
pub fn show_chrome(
    ui: &mut Ui,
    state: &mut BurnstUi,
    tabs: &[TabInfo],
    active: Option<u64>,
    can_go_back: bool,
    can_go_forward: bool,
    loading: bool,
) -> ChromeOutput {
    let mut output = ChromeOutput::default();
    let ctx = ui.ctx().clone();

    // Keyboard shortcuts owned by the chrome.
    let mut focus_address = false;
    let (mut new_tab, mut close_tab, mut reload) = (false, false, false);
    let (mut toggle_shield, mut toggle_ext, mut toggle_settings) = (false, false, false);
    let (mut toggle_bookmarks_panel, mut bookmark_here) = (false, false);
    ui.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::L) || i.consume_key(Modifiers::ALT, Key::D) {
            focus_address = true;
        }
        if i.consume_key(Modifiers::COMMAND, Key::T) {
            new_tab = true;
        }
        if i.consume_key(Modifiers::COMMAND, Key::W) {
            close_tab = true;
        }
        if i.consume_key(Modifiers::COMMAND, Key::R) {
            reload = true;
        }
        if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::O) {
            toggle_shield = true;
        }
        if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::E) {
            toggle_ext = true;
        }
        if i.consume_key(Modifiers::COMMAND, Key::Comma) {
            toggle_settings = true;
        }
        if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::B) {
            toggle_bookmarks_panel = true;
        }
        if i.consume_key(Modifiers::COMMAND, Key::D) {
            bookmark_here = true;
        }
    });
    if toggle_bookmarks_panel {
        state.toggle_panel(SidePanel::Bookmarks);
    }
    if bookmark_here {
        if let Some(tab) = tabs.iter().find(|t| Some(t.id) == active) {
            if !tab.url.is_empty() {
                state.toggle_bookmark(&tab.display_title(), &tab.url);
            }
        }
    }
    if toggle_shield {
        state.toggle_panel(SidePanel::Shield);
    }
    if toggle_ext {
        state.toggle_panel(SidePanel::Extensions);
    }
    if toggle_settings {
        state.toggle_panel(SidePanel::Settings);
    }
    if focus_address {
        ctx.memory_mut(|m| m.request_focus(address_id()));
    }
    if new_tab {
        output.actions.push(ChromeAction::NewTab);
    }
    if close_tab {
        if let Some(id) = active {
            output.actions.push(ChromeAction::CloseTab(id));
        }
    }
    if reload {
        output.actions.push(if loading { ChromeAction::Stop } else { ChromeAction::Reload });
    }
    // Escape closes the side panel unless the address bar owns the keyboard.
    if ctx.input(|i| i.key_pressed(Key::Escape)) && state.panel.is_some() {
        let address_focused = ctx.memory(|m| m.focused() == Some(address_id()));
        if !address_focused {
            state.panel = None;
        }
    }

    if state.poll_background(&ctx) {
        ctx.request_repaint();
    }
    if state.needs_background_tick() {
        ctx.request_repaint_after(Duration::from_millis(200));
    }
    state.refresh_theme(&ctx);

    let palette = Palette::from_theme(&state.theme);
    let mut actions: Vec<ChromeAction> = Vec::new();

    let tab_panel = Panel::top("burnst_tab_bar")
        .exact_size(TAB_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE.fill(palette.bg))
        .show(ui, |ui| {
            draw_tab_bar(ui, state, &palette, tabs, active, &mut actions);
        });
    let _ = tab_panel;

    let nav_panel = Panel::top("burnst_nav_bar")
        .exact_size(NAV_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE.fill(palette.bg))
        .show(ui, |ui| {
            draw_nav_bar(
                ui,
                state,
                &palette,
                tabs,
                active,
                can_go_back,
                can_go_forward,
                loading,
                &mut actions,
            );
        });
    output.toolbar_bottom = nav_panel.response.rect.bottom();

    if let Some(open) = state.panel {
        let side = Panel::right("burnst_side_panel")
            .exact_size(SIDE_PANEL_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.fill(palette.surface))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [Pos2::new(rect.left(), rect.top()), Pos2::new(rect.left(), rect.bottom())],
                    Stroke::new(1.0, palette.separator()),
                );
                panels::show_panel(ui, state, open);
            });
        output.panel_width = side.response.rect.width();
    }
    if let Some(url) = state.pending_navigation.take() {
        actions.push(ChromeAction::Go(url));
    }

    output.actions.extend(actions);
    output
}

fn draw_tab_bar(
    ui: &mut Ui,
    state: &mut BurnstUi,
    palette: &Palette,
    tabs: &[TabInfo],
    active: Option<u64>,
    actions: &mut Vec<ChromeAction>,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, TAB_BAR_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);
    let cy = rect.center().y;

    // Brand badge + wordmark.
    let badge = Rect::from_center_size(Pos2::new(rect.left() + 24.0, cy), Vec2::splat(24.0));
    painter.rect_filled(badge, 7u8, palette.accent);
    painter.text(badge.center(), Align2::CENTER_CENTER, "b", bold(16.0), palette.accent_text);
    let show_wordmark = width >= 720.0;
    if show_wordmark {
        let burn = painter.layout_no_wrap("burn".into(), semibold(14.5), palette.text);
        let st = painter.layout_no_wrap(".st".into(), semibold(14.5), palette.accent);
        let x = badge.right() + 7.0;
        let y = cy - burn.size().y * 0.5;
        let burn_w = burn.size().x;
        painter.galley(Pos2::new(x, y), burn, palette.text);
        painter.galley(Pos2::new(x + burn_w, y), st, palette.accent);
    }

    // Right-hand controls.
    let settings_rect = Rect::from_min_size(Pos2::new(rect.right() - 10.0 - 32.0, cy - 16.0), Vec2::splat(32.0));
    let ext_rect = Rect::from_min_size(Pos2::new(settings_rect.left() - 4.0 - 32.0, cy - 16.0), Vec2::splat(32.0));
    let shield_w = 98.0;
    let shield_rect = Rect::from_min_size(Pos2::new(ext_rect.left() - 8.0 - shield_w, cy - 14.0), Vec2::new(shield_w, 28.0));

    let tabs_start = if show_wordmark { 112.0 } else { 48.0 };
    let tabs_end = shield_rect.left() - 8.0;
    let avail = (tabs_end - tabs_start).max(0.0);
    let gap = 4.0;
    let plus_slot = 30.0;
    let max_tab_w = 188.0;
    let n = tabs.len().max(1) as f32;
    let needed = n * (max_tab_w + gap) + plus_slot;
    let tab_w = if needed > avail {
        ((avail - plus_slot - gap) / n - gap).clamp(72.0, max_tab_w)
    } else {
        max_tab_w
    };

    let mut x = tabs_start;
    for tab in tabs {
        if x + tab_w > tabs_end - 2.0 {
            break;
        }
        let tab_rect = Rect::from_min_size(Pos2::new(x, cy - 16.0), Vec2::new(tab_w, 32.0));
        let is_active = Some(tab.id) == active;
        let tab_id = ui.scope_id().with(("burnst_tab", tab.id));
        let close_id = ui.scope_id().with(("burnst_tab_close", tab.id));
        let tab_resp = ui.interact(tab_rect, tab_id, Sense::click());
        let close_rect = Rect::from_center_size(Pos2::new(tab_rect.right() - 16.0, cy), Vec2::splat(20.0));
        let close_resp = ui.interact(close_rect, close_id, Sense::click());
        let hovering_close = close_resp.hovered();

        if is_active {
            painter.rect_filled(tab_rect, 10u8, palette.surface);
            painter.rect_stroke(tab_rect, 10u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
            let indicator = Rect::from_center_size(
                Pos2::new(tab_rect.center().x, tab_rect.bottom() - 3.5),
                Vec2::new((tab_w * 0.28).clamp(18.0, 34.0), 2.5),
            );
            painter.rect_filled(indicator, 2u8, palette.accent);
        } else if tab_resp.hovered() {
            painter.rect_filled(tab_rect, 10u8, with_alpha(palette.surface, 175));
        }

        if tab_resp.hovered() || close_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        // Favicon placeholder: the page's initial on a coloured disc.
        let icon_rect = Rect::from_center_size(Pos2::new(tab_rect.left() + 18.0, cy), Vec2::splat(16.0));
        if let Some(texture) = tab.favicon {
            painter.image(
                texture.id,
                icon_rect,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            let host = tab.host();
            let disc = host_color(&host, palette.dark);
            painter.circle_filled(icon_rect.center(), 8.0, disc);
            let letter = host
                .chars()
                .find(|c| c.is_alphanumeric())
                .or_else(|| tab.display_title().chars().find(|c| c.is_alphanumeric()))
                .unwrap_or('b')
                .to_uppercase()
                .next()
                .unwrap_or('B');
            let ink = Color32::from_rgb(10, 14, 24);
            painter.text(icon_rect.center(), Align2::CENTER_CENTER, letter.to_string(), semibold(9.0), ink);
        }

        let title_left = icon_rect.right() + 8.0;
        let title_right = close_rect.left() - 4.0;
        let title_rect = Rect::from_min_max(Pos2::new(title_left, tab_rect.top()), Pos2::new(title_right, tab_rect.bottom()));
        let title_font = if is_active { semibold(12.5) } else { font(12.5) };
        let title_color = if is_active || tab_resp.hovered() { palette.text } else { palette.text_muted };
        let title = truncate(&painter, &tab.display_title(), title_font.clone(), title_rect.width(), title_color);
        painter.with_clip_rect(title_rect).text(
            Pos2::new(title_rect.left(), cy),
            Align2::LEFT_CENTER,
            title,
            title_font,
            title_color,
        );

        // Close button.
        if hovering_close {
            painter.rect_filled(close_rect, 6u8, if is_active { palette.surface_hover } else { palette.surface });
        }
        let close_color = if hovering_close {
            palette.text
        } else if is_active {
            with_alpha(palette.text_muted, 230)
        } else {
            with_alpha(palette.text_muted, 130)
        };
        draw_icon(&painter, close_rect.shrink(5.0), Icon::Close, close_color);

        if close_resp.clicked() || tab_resp.middle_clicked() {
            actions.push(ChromeAction::CloseTab(tab.id));
        } else if tab_resp.clicked() && !is_active {
            actions.push(ChromeAction::SelectTab(tab.id));
            state.address_dirty = false;
        }
        x += tab_w + gap;
    }

    if x + 28.0 <= tabs_end {
        let plus_rect = Rect::from_center_size(Pos2::new(x + 13.0, cy), Vec2::splat(26.0));
        let resp = ui.interact(plus_rect, ui.scope_id().with("burnst_new_tab"), Sense::click());
        if resp.hovered() {
            painter.rect_filled(plus_rect, 8u8, palette.surface_hover);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_icon(&painter, plus_rect.shrink(5.0), Icon::Plus, with_alpha(palette.text, 210));
        if resp.clicked() {
            actions.push(ChromeAction::NewTab);
        }
        let _ = resp.on_hover_text("Nouvel onglet (Ctrl+T)");
    }

    // Shield badge.
    let shield_resp = ui.interact(shield_rect, ui.scope_id().with("burnst_shield_pill"), Sense::click());
    let shield_open = state.panel == Some(SidePanel::Shield);
    let shield_on = state.shield_active();
    let fill = if shield_open {
        palette.accent
    } else if shield_resp.hovered() {
        with_alpha(palette.accent, 62)
    } else {
        palette.accent_soft()
    };
    painter.rect_filled(shield_rect, 14u8, fill);
    painter.rect_stroke(
        shield_rect,
        14u8,
        Stroke::new(1.0, with_alpha(palette.accent, if shield_open { 255 } else { 80 })),
        StrokeKind::Inside,
    );
    let shield_fg = if shield_open {
        palette.accent_text
    } else if shield_on {
        palette.accent
    } else {
        palette.text_muted
    };
    let shield_icon_rect = Rect::from_center_size(Pos2::new(shield_rect.left() + 17.0, cy), Vec2::splat(15.0));
    draw_icon(&painter, shield_icon_rect, Icon::Shield, shield_fg);
    let shield_label = if state.shield_loading {
        "Charg…".to_string()
    } else if !shield_on {
        "Désactivé".to_string()
    } else {
        compact_count(state.shield_rule_count())
    };
    let label_rect = Rect::from_min_max(Pos2::new(shield_icon_rect.right() + 5.0, shield_rect.top()), Pos2::new(shield_rect.right() - 8.0, shield_rect.bottom()));
    painter.with_clip_rect(label_rect).text(
        Pos2::new(label_rect.left(), cy),
        Align2::LEFT_CENTER,
        shield_label,
        semibold(11.5),
        shield_fg,
    );
    if shield_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if shield_resp.clicked() {
        state.toggle_panel(SidePanel::Shield);
    }
    let _ = shield_resp.on_hover_text(format!(
        "Bouclier Burn.st — {} règles actives",
        state.shield_rule_count()
    ));

    // Extensions button.
    let ext_resp = draw_icon_hit(ui, &painter, ext_rect, ui.scope_id().with("burnst_ext_btn"), Icon::Extensions, state.panel == Some(SidePanel::Extensions), palette);
    if ext_resp.clicked() {
        state.toggle_panel(SidePanel::Extensions);
    }
    let _ = ext_resp.on_hover_text("Extensions (Ctrl+Maj+E)");

    // Settings button.
    let set_resp = draw_icon_hit(ui, &painter, settings_rect, ui.scope_id().with("burnst_settings_btn"), Icon::Settings, state.panel == Some(SidePanel::Settings), palette);
    if set_resp.clicked() {
        state.toggle_panel(SidePanel::Settings);
    }
    let _ = set_resp.on_hover_text("Réglages (Ctrl+,)");
}

fn draw_icon_hit(
    ui: &Ui,
    painter: &egui::Painter,
    rect: Rect,
    id: Id,
    icon: Icon,
    active: bool,
    palette: &Palette,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered();
    if active {
        painter.rect_filled(rect, 9u8, palette.surface);
        painter.rect_stroke(rect, 9u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
    } else if hovered {
        painter.rect_filled(rect, 9u8, palette.surface_hover);
    }
    let color = if active {
        palette.accent
    } else if hovered {
        palette.text
    } else {
        with_alpha(palette.text, 215)
    };
    draw_icon(painter, rect.shrink(8.0), icon, color);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[allow(clippy::too_many_arguments)]
fn draw_nav_bar(
    ui: &mut Ui,
    state: &mut BurnstUi,
    palette: &Palette,
    tabs: &[TabInfo],
    active: Option<u64>,
    can_go_back: bool,
    can_go_forward: bool,
    loading: bool,
    actions: &mut Vec<ChromeAction>,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, NAV_BAR_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.bg);
    painter.line_segment(
        [Pos2::new(rect.left(), rect.bottom() - 0.5), Pos2::new(rect.right(), rect.bottom() - 0.5)],
        Stroke::new(1.0, palette.separator()),
    );
    let cy = rect.center().y;

    let mut x = rect.left() + 10.0;
    for (icon, enabled, action, tooltip) in [
        (Icon::Back, can_go_back, ChromeAction::Back, "Précédent (Alt+←)"),
        (Icon::Forward, can_go_forward, ChromeAction::Forward, "Suivant (Alt+→)"),
        (
            if loading { Icon::Stop } else { Icon::Reload },
            true,
            if loading { ChromeAction::Stop } else { ChromeAction::Reload },
            if loading { "Arrêter" } else { "Actualiser (Ctrl+R)" },
        ),
    ] {
        let btn = Rect::from_min_size(Pos2::new(x, cy - 17.0), Vec2::splat(34.0));
        let resp = nav_button(ui, &painter, btn, icon, enabled, palette);
        if resp.clicked() && enabled {
            actions.push(action);
        }
        let _ = resp.on_hover_text(tooltip);
        x += 36.0;
    }
    x += 4.0;

    let addr_rect = Rect::from_min_max(
        Pos2::new(x, cy - 19.0),
        Pos2::new(rect.right() - 10.0, cy + 19.0),
    );
    if addr_rect.width() < 120.0 {
        return;
    }
    painter.rect_filled(addr_rect, 19u8, palette.surface);
    painter.rect_stroke(addr_rect, 19u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);

    // Scheme indicator.
    let scheme_rect = Rect::from_center_size(Pos2::new(addr_rect.left() + 20.0, cy), Vec2::splat(17.0));
    let trimmed = state.address_text.trim();
    let (icon_kind, icon_color) = if trimmed.starts_with("https://") {
        (Some(Icon::Lock), palette.success)
    } else if trimmed.starts_with("http://") {
        (Some(Icon::Lock), palette.warning)
    } else if trimmed.starts_with("burnst://") || trimmed.starts_with("about:") {
        (None, palette.accent)
    } else if trimmed.is_empty() {
        (Some(Icon::Search), palette.text_muted)
    } else {
        (Some(Icon::Search), palette.text_muted)
    };
    if let Some(icon) = icon_kind {
        draw_icon(&painter, scheme_rect, icon, icon_color);
    } else {
        let badge = Rect::from_center_size(scheme_rect.center(), Vec2::splat(16.0));
        painter.rect_filled(badge, 5u8, palette.accent);
        painter.text(badge.center(), Align2::CENTER_CENTER, "b", bold(11.0), palette.accent_text);
    }

    let current_url = tabs
        .iter()
        .find(|t| Some(t.id) == active)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    let bookmarked = !current_url.is_empty() && state.bookmarks.contains(&current_url);
    let star_rect = Rect::from_center_size(Pos2::new(addr_rect.right() - 20.0, cy), Vec2::splat(28.0));
    let star_id = ui.scope_id().with("burnst_bookmark_btn");
    let star_resp = ui.interact(star_rect, star_id, Sense::click());
    if star_resp.hovered() {
        painter.rect_filled(star_rect, 8u8, palette.surface_hover);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    draw_icon(
        &painter,
        star_rect.shrink(6.0),
        if bookmarked { Icon::StarFilled } else { Icon::Star },
        if bookmarked {
            palette.accent
        } else if star_resp.hovered() {
            palette.text
        } else {
            palette.text_muted
        },
    );
    if star_resp.clicked() && !current_url.is_empty() {
        let title = tabs
            .iter()
            .find(|t| Some(t.id) == active)
            .map(|t| t.display_title())
            .unwrap_or_else(|| current_url.clone());
        state.toggle_bookmark(&title, &current_url);
    }
    let _ = star_resp.on_hover_text(if bookmarked { "Retirer des favoris (Ctrl+D)" } else { "Ajouter aux favoris (Ctrl+D)" });

    let text_rect = Rect::from_min_max(
        Pos2::new(scheme_rect.right() + 7.0, addr_rect.top() + 2.0),
        Pos2::new(star_rect.left() - 4.0, addr_rect.bottom() - 2.0),
    );
    let response = ui.put(
        text_rect,
        TextEdit::singleline(&mut state.address_text)
            .id(address_id())
            .frame(Frame::NONE)
            .margin(egui::Margin::symmetric(0, 6))
            .font(font(13.5))
            .text_color(palette.text)
            .hint_text(egui::RichText::new("Rechercher ou saisir une adresse").color(with_alpha(palette.text_muted, 210)))
            .desired_width(text_rect.width()),
    );
    if response.has_focus() {
        painter.rect_stroke(addr_rect, 19u8, Stroke::new(1.5, palette.accent), StrokeKind::Inside);
    }
    if response.changed() {
        state.address_dirty = true;
    }
    if response.gained_focus() {
        if let Some(mut text_state) = TextEditState::load(ui.ctx(), address_id()) {
            text_state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(0),
                CCursor::new(state.address_text.len()),
            )));
            text_state.store(ui.ctx(), address_id());
        }
    }
    if response.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        let raw = state.address_text.trim().to_string();
        if !raw.is_empty() {
            let engines = &state.settings.search_engines;
            let default = engines
                .iter()
                .find(|e| e.id == state.settings.default_search_engine)
                .or_else(|| engines.first());
            let resolved = match default {
                Some(engine) => resolve_address_bar(&raw, engine, engines),
                None => raw,
            };
            state.address_dirty = false;
            response.surrender_focus();
            actions.push(ChromeAction::Go(resolved));
        }
    }
}

fn nav_button(
    ui: &Ui,
    painter: &egui::Painter,
    rect: Rect,
    icon: Icon,
    enabled: bool,
    palette: &Palette,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, ui.scope_id().with(("burnst_nav", rect.left() as i32)), sense);
    if enabled && resp.hovered() {
        painter.rect_filled(rect, 10u8, palette.surface_hover);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let color = if !enabled {
        with_alpha(palette.text_muted, 95)
    } else if resp.hovered() {
        palette.text
    } else {
        with_alpha(palette.text, 220)
    };
    draw_icon(painter, rect.shrink(8.0), icon, color);
    resp
}

/// Small helper used by panels: an icon + label button spanning `width`.
#[allow(dead_code)]
pub fn accent_button(ui: &mut Ui, palette: &Palette, label: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    let fill = if hovered {
        crate::color::mix(palette.accent, Color32::WHITE, 0.12)
    } else {
        palette.accent
    };
    painter.rect_filled(rect, 9u8, fill);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.5), palette.accent_text);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[allow(dead_code)]
fn _assert_font(_: FontId) {}
