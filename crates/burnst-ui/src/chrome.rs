//! Burn.st browser chrome: unified custom titlebar, floating tabs, omnibox,
//! floating side panel container, and rounded viewport masking.

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use burnst_core::resolve_address_bar;
use egui::epaint::{Mesh, Vertex};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{
    Align2, Color32, CursorIcon, FontId, Frame, Id, Key, LayerId, Margin, Modifiers, Order, Panel,
    PointerButton, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::color::{host_color, mix, with_alpha, Palette};
use crate::icons::{draw_brand_mark, draw_icon, Icon};
use crate::widgets::{contains_cjk, ensure_cjk_fonts, font, semibold, truncate};
use crate::{compact_count, panels, BurnstUi, Panel as SidePanel};

pub const TAB_BAR_HEIGHT: f32 = 44.0;
pub const NAV_BAR_HEIGHT: f32 = 46.0;
pub const SIDE_PANEL_WIDTH: f32 = 368.0;
pub const VIEWPORT_INSET: f32 = 6.0;
const WIN_BTN_W: f32 = 42.0;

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
        } else if self.url.is_empty() || self.url == "burnst://start" || self.url == "servo:newtab" {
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
    Minimize,
    ToggleMaximize,
    CloseWindow,
    StartDrag,
}

#[derive(Debug, Clone, Default)]
pub struct ChromeOutput {
    pub actions: Vec<ChromeAction>,
    /// Bottom edge of the top chrome in logical pixels; the web view area starts here.
    pub toolbar_bottom: f32,
    /// Width occupied by the side panel (including inset), if open.
    pub panel_width: f32,
    /// Exact screen rect occupied by the floating side panel, if open.
    pub panel_rect: Option<Rect>,
    /// Inset margin around the floating webview container.
    pub viewport_inset: f32,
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
    let mut focus_addr = false;
    let (mut new_tab, mut close_tab, mut reload) = (false, false, false);
    let (mut toggle_shield, mut toggle_ext, mut toggle_settings) = (false, false, false);
    let (mut toggle_bookmarks_panel, mut bookmark_here) = (false, false);
    ui.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::L) || i.consume_key(Modifiers::ALT, Key::D) {
            focus_addr = true;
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
    if focus_addr {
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
    if ctx.input(|i| i.key_pressed(Key::Escape)) && state.panel.is_some() {
        let address_focused = ctx.memory(|m| m.focused() == Some(address_id()));
        if !address_focused {
            state.panel = None;
        }
    }

    // Lazily upgrade font definitions only if a tab title or address actually uses CJK glyphs.
    if tabs.iter().any(|t| contains_cjk(&t.title)) || contains_cjk(&state.address_text) {
        ensure_cjk_fonts(&ctx);
    }

    if state.poll_background(&ctx) {
        ctx.request_repaint();
    }
    if state.needs_background_tick() {
        ctx.request_repaint_after(state.background_tick_interval());
    }
    if loading {
        ctx.request_repaint_after(Duration::from_millis(16));
    }
    state.refresh_theme(&ctx);

    let palette = Palette::from_theme(&state.theme);
    let chrome_bg = palette.chrome_bg();
    let mut actions: Vec<ChromeAction> = Vec::new();
    let anim_time = if state.settings.appearance.reduce_motion || !state.settings.appearance.animations {
        0.0
    } else {
        0.11
    };

    Panel::top("burnst_tab_bar")
        .exact_size(TAB_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE.fill(chrome_bg))
        .show(ui, |ui| {
            draw_tab_bar(ui, state, &palette, tabs, active, loading, anim_time, &mut actions);
        });

    let nav_panel = Panel::top("burnst_nav_bar")
        .exact_size(NAV_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE.fill(chrome_bg))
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
                anim_time,
                &mut actions,
            );
        });
    output.toolbar_bottom = nav_panel.response.rect.bottom();

    let inset = if state.window_maximized { 0.0 } else { VIEWPORT_INSET };
    output.viewport_inset = inset;

    if let Some(open) = state.panel {
        let panel_radius = palette.ctrl_radius(16.0);
        let side = Panel::right("burnst_side_panel")
            .exact_size(SIDE_PANEL_WIDTH + inset)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.fill(chrome_bg))
            .show(ui, |ui| {
                let outer = ui.max_rect();
                let card_rect = Rect::from_min_max(
                    Pos2::new(outer.left() + 2.0, outer.top() + if inset > 0.0 { 2.0 } else { 0.0 }),
                    Pos2::new(outer.right() - inset, outer.bottom() - inset),
                );
                let painter = ui.painter();
                painter.rect_filled(card_rect, panel_radius, palette.surface);
                painter.rect_stroke(
                    card_rect,
                    panel_radius,
                    Stroke::new(1.0, palette.separator()),
                    StrokeKind::Inside,
                );
                if palette.dark {
                    painter.line_segment(
                        [
                            Pos2::new(card_rect.left() + panel_radius as f32, card_rect.top() + 0.5),
                            Pos2::new(card_rect.right() - panel_radius as f32, card_rect.top() + 0.5),
                        ],
                        Stroke::new(1.0, palette.sheen()),
                    );
                }
                let mut inner_ui = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                panels::show_panel(&mut inner_ui, state, open);
            });
        output.panel_width = side.response.rect.width();
        output.panel_rect = Some(side.response.rect);
    }

    // Subtle floating outer hairline around the frameless window when unmaximized.
    if state.custom_titlebar && !state.window_maximized {
        let screen = ctx.content_rect();
        let border_layer = LayerId::new(Order::Foreground, Id::unique("burnst_window_border"));
        let bp = ctx.layer_painter(border_layer);
        bp.rect_stroke(screen.shrink(0.5), 8u8, Stroke::new(1.0, palette.window_border()), StrokeKind::Inside);
    }

    // Floating transient toast notification (bookmark toggle, save error, etc.).
    if let Some((msg, at)) = &state.status {
        let elapsed = at.elapsed().as_secs_f32();
        let alpha = if elapsed < 0.14 {
            elapsed / 0.14
        } else if elapsed > 2.4 {
            ((3.0 - elapsed) / 0.6).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if alpha > 0.02 {
            let toast_layer = LayerId::new(Order::Tooltip, Id::unique("burnst_toast"));
            let tp = ctx.layer_painter(toast_layer);
            let screen = ctx.content_rect();
            let f = semibold(12.0);
            let galley = tp.layout_no_wrap(msg.clone(), f.clone(), palette.text);
            let w = galley.size().x + 28.0;
            let h = 32.0;
            let center_x = (screen.width() - output.panel_width) * 0.5;
            let toast_rect = Rect::from_center_size(
                Pos2::new(center_x, screen.bottom() - 28.0 - (1.0 - alpha) * 6.0),
                Vec2::new(w, h),
            );
            let a = (alpha * 245.0) as u8;
            tp.rect_filled(toast_rect, 16u8, with_alpha(palette.surface, a));
            tp.rect_stroke(
                toast_rect,
                16u8,
                Stroke::new(1.0, with_alpha(palette.accent, (alpha * 110.0) as u8)),
                StrokeKind::Inside,
            );
            tp.text(toast_rect.center(), Align2::CENTER_CENTER, msg, f, with_alpha(palette.text, a));
        }
    }

    if let Some(url) = state.pending_navigation.take() {
        actions.push(ChromeAction::Go(url));
    }

    output.actions.extend(actions);
    output
}

/// Mask the 4 sharp corners of the rectangular WebView framebuffer with `palette.chrome_bg()`
/// and stroke a crisp rounded border around it — zero GL shader cost, Arc/Zen floating aesthetic.
pub fn draw_viewport_frame(ctx: &egui::Context, viewport_rect: Rect, palette: &Palette, maximized: bool) {
    let layer = LayerId::new(Order::Middle, Id::unique("burnst_viewport_frame"));
    let painter = ctx.layer_painter(layer);
    if maximized {
        painter.line_segment(
            [
                Pos2::new(viewport_rect.left(), viewport_rect.top()),
                Pos2::new(viewport_rect.right(), viewport_rect.top()),
            ],
            Stroke::new(1.0, palette.separator()),
        );
        return;
    }

    let bg = palette.chrome_bg();
    let r = palette.radius.clamp(6.0, 16.0).min(viewport_rect.width() * 0.25).min(viewport_rect.height() * 0.25);

    // Paint the 4 inverse rounded corner wedges so web content sits cleanly inside a rounded frame.
    let corners = [
        (viewport_rect.left_top(), Pos2::new(viewport_rect.left() + r, viewport_rect.top() + r), std::f32::consts::PI, 3.0 * FRAC_PI_2),
        (viewport_rect.right_top(), Pos2::new(viewport_rect.right() - r, viewport_rect.top() + r), -FRAC_PI_2, 0.0),
        (viewport_rect.right_bottom(), Pos2::new(viewport_rect.right() - r, viewport_rect.bottom() - r), 0.0, FRAC_PI_2),
        (viewport_rect.left_bottom(), Pos2::new(viewport_rect.left() + r, viewport_rect.bottom() - r), FRAC_PI_2, std::f32::consts::PI),
    ];
    let steps = 12usize;
    let mut mesh = Mesh::default();
    for (corner_pt, arc_center, start_a, end_a) in corners {
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex { pos: corner_pt, uv: egui::epaint::WHITE_UV, color: bg });
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = start_a + (end_a - start_a) * t;
            let pt = Pos2::new(arc_center.x + a.cos() * r, arc_center.y + a.sin() * r);
            mesh.vertices.push(Vertex { pos: pt, uv: egui::epaint::WHITE_UV, color: bg });
        }
        for i in 0..steps as u32 {
            mesh.indices.extend_from_slice(&[base, base + 1 + i, base + 2 + i]);
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.rect_stroke(viewport_rect, r as u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_bar(
    ui: &mut Ui,
    state: &mut BurnstUi,
    palette: &Palette,
    tabs: &[TabInfo],
    active: Option<u64>,
    loading: bool,
    anim_time: f32,
    actions: &mut Vec<ChromeAction>,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, TAB_BAR_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    let chrome_bg = palette.chrome_bg();
    painter.rect_filled(rect, 0u8, chrome_bg);

    // Subtle top sheen along titlebar.
    if palette.dark {
        painter.line_segment(
            [Pos2::new(rect.left() + 12.0, rect.top() + 0.5), Pos2::new(rect.right() - 12.0, rect.top() + 0.5)],
            Stroke::new(1.0, palette.sheen()),
        );
    }

    let cy = rect.center().y + 1.0;

    // ── Bespoke Brand Emblem + Wordmark ──
    let brand_hit = Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.top() + 6.0), Vec2::new(92.0, TAB_BAR_HEIGHT - 12.0));
    let badge = Rect::from_center_size(Pos2::new(rect.left() + 24.0, cy), Vec2::splat(24.0));
    draw_brand_mark(&painter, badge, palette);
    let show_wordmark = width >= 780.0;
    if show_wordmark {
        let burn = painter.layout_no_wrap("burn".into(), semibold(14.0), palette.text);
        let st = painter.layout_no_wrap(".st".into(), semibold(14.0), palette.accent);
        let x = badge.right() + 7.5;
        let y = cy - burn.size().y * 0.5 - 0.5;
        let burn_w = burn.size().x;
        painter.galley(Pos2::new(x, y), burn, palette.text);
        painter.galley(Pos2::new(x + burn_w, y), st, palette.accent);
    }
    let brand_resp = ui.interact(brand_hit, ui.scope_id().with("burnst_brand"), Sense::click_and_drag());
    if state.custom_titlebar {
        if brand_resp.drag_started() && ui.input(|i| i.pointer.button_down(PointerButton::Primary)) {
            actions.push(ChromeAction::StartDrag);
        }
        if brand_resp.double_clicked() {
            actions.push(ChromeAction::ToggleMaximize);
        }
    }

    // ── Right-hand window controls + utility buttons ──
    let win_controls_w = if state.custom_titlebar { WIN_BTN_W * 3.0 } else { 0.0 };
    let mut rx = rect.right() - win_controls_w;

    if state.custom_titlebar {
        // Subtle vertical divider between browser controls and window buttons.
        painter.line_segment(
            [Pos2::new(rx - 0.5, cy - 9.0), Pos2::new(rx - 0.5, cy + 9.0)],
            Stroke::new(1.0, palette.separator()),
        );
        draw_window_controls(ui, &painter, rect, rx, state.window_maximized, palette, anim_time, actions);
        rx -= 8.0;
    } else {
        rx -= 10.0;
    }

    let settings_rect = Rect::from_min_size(Pos2::new(rx - 30.0, cy - 15.0), Vec2::splat(30.0));
    let ext_rect = Rect::from_min_size(Pos2::new(settings_rect.left() - 3.0 - 30.0, cy - 15.0), Vec2::splat(30.0));
    let bm_rect = Rect::from_min_size(Pos2::new(ext_rect.left() - 3.0 - 30.0, cy - 15.0), Vec2::splat(30.0));

    // Shield pill dynamically sized so text NEVER truncates.
    let shield_on = state.shield_active();
    let shield_label = if state.shield_loading {
        let dot_phase = ((ui.input(|i| i.time) * 3.5) as usize) % 3;
        match dot_phase {
            0 => "•",
            1 => "• •",
            _ => "• • •",
        }
        .to_string()
    } else if !shield_on {
        "Off".to_string()
    } else {
        compact_count(state.shield_rule_count())
    };
    let label_galley_w = painter
        .layout_no_wrap(shield_label.clone(), semibold(11.5), palette.accent)
        .size()
        .x;
    let shield_w = (label_galley_w + 42.0).clamp(66.0, 118.0);
    let shield_rect = Rect::from_min_size(
        Pos2::new(bm_rect.left() - 8.0 - shield_w, cy - 14.0),
        Vec2::new(shield_w, 28.0),
    );

    // ── Floating Tabs + Draggable Empty Space ──
    let tabs_start = if show_wordmark { rect.left() + 106.0 } else { rect.left() + 48.0 };
    let tabs_end = shield_rect.left() - 10.0;
    let avail = (tabs_end - tabs_start).max(0.0);
    let gap = 4.0;
    let plus_slot = 34.0;
    let max_tab_w = 216.0;
    let min_drag_gap = if state.custom_titlebar && avail > 320.0 { 44.0 } else { 0.0 };
    let n = tabs.len().max(1) as f32;
    let usable_avail = (avail - min_drag_gap).max(0.0);
    let needed = n * (max_tab_w + gap) + plus_slot;
    let tab_w = if needed > usable_avail {
        ((usable_avail - plus_slot - gap) / n - gap).clamp(62.0, max_tab_w)
    } else {
        max_tab_w
    };
    let tab_r = palette.ctrl_radius(10.0);

    let mut x = tabs_start;
    let mut prev_active = false;
    for (idx, tab) in tabs.iter().enumerate() {
        if x + tab_w > tabs_end - 2.0 {
            break;
        }
        let tab_rect = Rect::from_min_size(Pos2::new(x, cy - 16.0), Vec2::new(tab_w, 32.0));
        let is_active = Some(tab.id) == active;
        let tab_id = ui.scope_id().with(("burnst_tab", tab.id));
        let close_id = ui.scope_id().with(("burnst_tab_close", tab.id));
        let tab_resp = ui.interact(tab_rect, tab_id, Sense::click());
        let show_close = is_active || tab_w >= 96.0;
        let close_rect = Rect::from_center_size(Pos2::new(tab_rect.right() - 15.0, cy), Vec2::splat(20.0));
        let close_resp = if show_close {
            ui.interact(close_rect, close_id, Sense::click())
        } else {
            tab_resp.clone()
        };
        let hovering_tab = tab_resp.hovered() || (show_close && close_resp.hovered());
        let hover_t = ui.ctx().animate_bool_with_time(tab_id.with("hov"), hovering_tab, anim_time);

        if is_active {
            // Elevated active tab pill with subtle accent tint rim & specular top sheen.
            painter.rect_filled(tab_rect, tab_r, palette.tab_active());
            painter.rect_stroke(
                tab_rect,
                tab_r,
                Stroke::new(1.0, mix(palette.separator(), palette.accent, 0.16)),
                StrokeKind::Inside,
            );
            if palette.dark {
                painter.line_segment(
                    [
                        Pos2::new(tab_rect.left() + tab_r as f32, tab_rect.top() + 0.5),
                        Pos2::new(tab_rect.right() - tab_r as f32, tab_rect.top() + 0.5),
                    ],
                    Stroke::new(1.0, palette.sheen()),
                );
            }
        } else {
            if hover_t > 0.01 {
                painter.rect_filled(
                    tab_rect,
                    tab_r,
                    with_alpha(palette.surface, (hover_t * 175.0) as u8),
                );
            }
            // Subtle divider between adjacent inactive tabs.
            if idx > 0 && !prev_active && hover_t < 0.1 {
                painter.line_segment(
                    [Pos2::new(x - gap * 0.5, cy - 7.0), Pos2::new(x - gap * 0.5, cy + 7.0)],
                    Stroke::new(1.0, with_alpha(palette.border, 90)),
                );
            }
        }

        if hovering_tab {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        // Favicon (or crisp rounded-square monogram badge).
        let icon_rect = Rect::from_center_size(Pos2::new(tab_rect.left() + 17.0, cy), Vec2::splat(16.0));
        if is_active && loading {
            // Crisp sweeping arc spinner instead of an underline cutting through the text!
            let t = ui.input(|i| i.time) as f32 * 5.2;
            let mut pts = Vec::with_capacity(14);
            for i in 0..=13 {
                let a = t + (i as f32 / 13.0) * 4.4;
                pts.push(Pos2::new(icon_rect.center().x + a.cos() * 7.2, icon_rect.center().y + a.sin() * 7.2));
            }
            painter.circle_stroke(icon_rect.center(), 7.2, Stroke::new(1.6, with_alpha(palette.accent, 55)));
            painter.add(Shape::line(pts, Stroke::new(1.8, palette.accent)));
        } else if let Some(texture) = tab.favicon {
            painter.image(
                texture.id,
                icon_rect,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            let host = tab.host();
            let disc = host_color(&host, palette.dark);
            painter.rect_filled(icon_rect, 5u8, with_alpha(disc, 215));
            let letter = host
                .chars()
                .find(|c| c.is_alphanumeric())
                .or_else(|| tab.display_title().chars().find(|c| c.is_alphanumeric()))
                .unwrap_or('b')
                .to_uppercase()
                .next()
                .unwrap_or('B');
            painter.text(
                icon_rect.center(),
                Align2::CENTER_CENTER,
                letter.to_string(),
                semibold(9.5),
                Color32::from_rgb(8, 12, 22),
            );
        }

        let title_left = icon_rect.right() + 8.0;
        let title_right = if show_close { close_rect.left() - 3.0 } else { tab_rect.right() - 8.0 };
        let title_rect = Rect::from_min_max(
            Pos2::new(title_left, tab_rect.top()),
            Pos2::new(title_right, tab_rect.bottom()),
        );
        let title_font = if is_active { semibold(12.2) } else { font(12.2) };
        let title_color = if is_active {
            palette.text
        } else {
            mix(palette.text_muted, palette.text, hover_t * 0.85)
        };
        let title = truncate(&painter, &tab.display_title(), title_font.clone(), title_rect.width(), title_color);
        painter.with_clip_rect(title_rect).text(
            Pos2::new(title_rect.left(), cy),
            Align2::LEFT_CENTER,
            title,
            title_font,
            title_color,
        );

        // Close button fades in gracefully on inactive tabs.
        if show_close {
            let close_alpha = if is_active {
                0.78 + hover_t * 0.22
            } else {
                hover_t
            };
            if close_alpha > 0.05 {
                let close_hover_t = ui.ctx().animate_bool_with_time(close_id.with("hov"), close_resp.hovered(), anim_time);
                if close_hover_t > 0.02 {
                    painter.rect_filled(
                        close_rect,
                        6u8,
                        with_alpha(palette.surface_hover, (close_hover_t * 255.0) as u8),
                    );
                }
                let close_col = mix(
                    with_alpha(palette.text_muted, (close_alpha * 220.0) as u8),
                    palette.text,
                    close_hover_t,
                );
                draw_icon(&painter, close_rect.shrink(5.5), Icon::Close, close_col);
            }
        }

        if show_close && close_resp.clicked() || tab_resp.middle_clicked() {
            actions.push(ChromeAction::CloseTab(tab.id));
        } else if tab_resp.clicked() && !is_active {
            actions.push(ChromeAction::SelectTab(tab.id));
            state.address_dirty = false;
        }
        prev_active = is_active;
        x += tab_w + gap;
    }

    // New Tab (+) circular button.
    let mut drag_start_x = x + 4.0;
    if x + 28.0 <= tabs_end {
        let plus_rect = Rect::from_center_size(Pos2::new(x + 15.0, cy), Vec2::splat(26.0));
        let resp = ui.interact(plus_rect, ui.scope_id().with("burnst_new_tab"), Sense::click());
        let ht = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), anim_time);
        if ht > 0.01 {
            painter.rect_filled(plus_rect, 13u8, with_alpha(palette.surface_hover, (ht * 255.0) as u8));
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_icon(
            &painter,
            plus_rect.shrink(5.5),
            Icon::Plus,
            mix(palette.text_muted, palette.text, 0.45 + ht * 0.55),
        );
        if resp.clicked() {
            actions.push(ChromeAction::NewTab);
        }
        let _ = resp.on_hover_text("Nouvel onglet (Ctrl+T)");
        drag_start_x = plus_rect.right() + 6.0;
    }

    // Generous draggable empty titlebar spacer (drag to move, double-click to maximize/restore).
    if state.custom_titlebar && tabs_end > drag_start_x + 4.0 {
        let drag_rect = Rect::from_min_max(Pos2::new(drag_start_x, rect.top()), Pos2::new(tabs_end, rect.bottom()));
        let drag_resp = ui.interact(drag_rect, ui.scope_id().with("burnst_title_drag"), Sense::click_and_drag());
        if drag_resp.drag_started() && ui.input(|i| i.pointer.button_down(PointerButton::Primary)) {
            actions.push(ChromeAction::StartDrag);
        }
        if drag_resp.double_clicked() {
            actions.push(ChromeAction::ToggleMaximize);
        }
    }

    // ── Shield Pill ──
    let shield_id = ui.scope_id().with("burnst_shield_pill");
    let shield_resp = ui.interact(shield_rect, shield_id, Sense::click());
    let shield_open = state.panel == Some(SidePanel::Shield);
    let ht = ui.ctx().animate_bool_with_time(shield_id.with("hov"), shield_resp.hovered(), anim_time);
    let fill = if shield_open {
        palette.accent
    } else if shield_on {
        mix(palette.accent_soft(), with_alpha(palette.accent, 68), ht)
    } else {
        mix(palette.well(), palette.surface_hover, ht)
    };
    let border_col = if shield_open {
        palette.accent
    } else if shield_on {
        with_alpha(palette.accent, (85.0 + ht * 85.0) as u8)
    } else {
        palette.separator()
    };
    painter.rect_filled(shield_rect, 9u8, fill);
    painter.rect_stroke(shield_rect, 9u8, Stroke::new(1.0, border_col), StrokeKind::Inside);
    let shield_fg = if shield_open {
        palette.accent_text
    } else if shield_on {
        palette.accent
    } else {
        palette.text_muted
    };
    let shield_icon_rect = Rect::from_center_size(Pos2::new(shield_rect.left() + 15.0, cy), Vec2::splat(14.5));
    draw_icon(
        &painter,
        shield_icon_rect,
        if shield_on && !state.shield_loading { Icon::ShieldCheck } else { Icon::Shield },
        shield_fg,
    );
    let label_rect = Rect::from_min_max(
        Pos2::new(shield_icon_rect.right() + 5.0, shield_rect.top()),
        Pos2::new(shield_rect.right() - 8.0, shield_rect.bottom()),
    );
    painter.with_clip_rect(label_rect).text(
        Pos2::new(label_rect.center().x, cy),
        Align2::CENTER_CENTER,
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
    let _ = shield_resp.on_hover_text(if state.shield_loading {
        "Chargement des listes de filtres…".to_string()
    } else {
        format!("Bouclier Burn.st — {} règles actives (Ctrl+Maj+O)", state.shield_rule_count())
    });

    // ── Utility Buttons ──
    let bm_resp = draw_icon_hit(
        ui,
        &painter,
        bm_rect,
        ui.scope_id().with("burnst_bm_btn"),
        Icon::Bookmarks,
        state.panel == Some(SidePanel::Bookmarks),
        palette,
        anim_time,
    );
    if bm_resp.clicked() {
        state.toggle_panel(SidePanel::Bookmarks);
    }
    let _ = bm_resp.on_hover_text("Favoris (Ctrl+Maj+B)");

    let ext_resp = draw_icon_hit(
        ui,
        &painter,
        ext_rect,
        ui.scope_id().with("burnst_ext_btn"),
        Icon::Extensions,
        state.panel == Some(SidePanel::Extensions),
        palette,
        anim_time,
    );
    if ext_resp.clicked() {
        state.toggle_panel(SidePanel::Extensions);
    }
    let _ = ext_resp.on_hover_text("Extensions (Ctrl+Maj+E)");

    let set_resp = draw_icon_hit(
        ui,
        &painter,
        settings_rect,
        ui.scope_id().with("burnst_settings_btn"),
        Icon::Settings,
        state.panel == Some(SidePanel::Settings),
        palette,
        anim_time,
    );
    if set_resp.clicked() {
        state.toggle_panel(SidePanel::Settings);
    }
    let _ = set_resp.on_hover_text("Réglages (Ctrl+,)");
}

#[allow(clippy::too_many_arguments)]
fn draw_window_controls(
    ui: &Ui,
    painter: &egui::Painter,
    bar_rect: Rect,
    start_x: f32,
    maximized: bool,
    palette: &Palette,
    anim_time: f32,
    actions: &mut Vec<ChromeAction>,
) {
    let buttons = [
        (Icon::Minimize, ChromeAction::Minimize, false, "Réduire"),
        (
            if maximized { Icon::Restore } else { Icon::Maximize },
            ChromeAction::ToggleMaximize,
            false,
            if maximized { "Restaurer" } else { "Agrandir" },
        ),
        (Icon::Close, ChromeAction::CloseWindow, true, "Fermer"),
    ];
    for (i, (icon, action, is_close, tip)) in buttons.into_iter().enumerate() {
        let btn_rect = Rect::from_min_size(
            Pos2::new(start_x + i as f32 * WIN_BTN_W, bar_rect.top()),
            Vec2::new(WIN_BTN_W, bar_rect.height()),
        );
        let id = ui.scope_id().with(("burnst_win_btn", i));
        let resp = ui.interact(btn_rect, id, Sense::click());
        let ht = ui.ctx().animate_bool_with_time(id.with("hov"), resp.hovered(), anim_time);
        if ht > 0.01 {
            let fill = if is_close {
                with_alpha(palette.close_hover(), (ht * 245.0) as u8)
            } else {
                with_alpha(palette.surface_hover, (ht * 220.0) as u8)
            };
            let radius = if is_close && !maximized {
                egui::CornerRadius { nw: 0, ne: 8, sw: 0, se: 0 }
            } else {
                egui::CornerRadius::ZERO
            };
            painter.rect_filled(btn_rect, radius, fill);
        }
        let icon_col = if is_close && ht > 0.3 {
            Color32::WHITE
        } else {
            mix(palette.text_muted, palette.text, 0.35 + ht * 0.65)
        };
        draw_icon(painter, Rect::from_center_size(btn_rect.center(), Vec2::splat(13.5)), icon, icon_col);
        if resp.clicked() {
            actions.push(action);
        }
        let _ = resp.on_hover_text(tip);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_icon_hit(
    ui: &Ui,
    painter: &egui::Painter,
    rect: Rect,
    id: Id,
    icon: Icon,
    active: bool,
    palette: &Palette,
    anim_time: f32,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered();
    let ht = ui.ctx().animate_bool_with_time(id.with("hov"), hovered, anim_time);
    if active {
        painter.rect_filled(rect, 8u8, palette.accent_soft());
        painter.rect_stroke(rect, 8u8, Stroke::new(1.0, with_alpha(palette.accent, 110)), StrokeKind::Inside);
    } else if ht > 0.01 {
        painter.rect_filled(rect, 8u8, with_alpha(palette.surface_hover, (ht * 255.0) as u8));
    }
    let color = if active {
        palette.accent
    } else {
        mix(palette.text_muted, palette.text, 0.40 + ht * 0.60)
    };
    draw_icon(painter, rect.shrink(7.0), icon, color);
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
    anim_time: f32,
    actions: &mut Vec<ChromeAction>,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, NAV_BAR_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0u8, palette.chrome_bg());
    let cy = rect.center().y - 1.0;

    let mut x = rect.left() + 8.0;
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
        let btn = Rect::from_min_size(Pos2::new(x, cy - 16.0), Vec2::splat(32.0));
        let resp = nav_button(ui, &painter, btn, icon, enabled, palette, anim_time);
        if resp.clicked() && enabled {
            actions.push(action);
        }
        let _ = resp.on_hover_text(tooltip);
        x += 34.0;
    }
    x += 6.0;

    let right_pad = if state.panel.is_some() { 10.0 } else { 10.0 };
    let addr_rect = Rect::from_min_max(
        Pos2::new(x, cy - 17.0),
        Pos2::new(rect.right() - right_pad, cy + 17.0),
    );
    if addr_rect.width() < 120.0 {
        return;
    }

    let addr_id = address_id();
    let addr_focused = ui.ctx().memory(|m| m.focused() == Some(addr_id));
    let focus_t = ui.ctx().animate_bool_with_time(addr_id.with("foc_anim"), addr_focused, anim_time);
    let addr_r = (palette.radius + 3.0).clamp(9.0, 17.0) as u8;

    if focus_t > 0.01 {
        painter.rect_stroke(
            addr_rect.expand(1.5),
            addr_r + 1,
            Stroke::new(3.0, with_alpha(palette.accent, (focus_t * 52.0) as u8)),
            StrokeKind::Outside,
        );
    }
    let omni_fill = mix(palette.omnibox_bg(), palette.surface, focus_t);
    painter.rect_filled(addr_rect, addr_r, omni_fill);
    painter.rect_stroke(
        addr_rect,
        addr_r,
        Stroke::new(1.0 + focus_t * 0.5, mix(palette.separator(), palette.accent, focus_t)),
        StrokeKind::Inside,
    );

    // Scheme / TLS security badge on the left.
    let scheme_rect = Rect::from_center_size(Pos2::new(addr_rect.left() + 19.0, cy), Vec2::splat(16.0));
    let trimmed = state.address_text.trim();
    if trimmed.starts_with("burnst://") || trimmed.starts_with("servo:") || trimmed.starts_with("about:") {
        draw_brand_mark(&painter, Rect::from_center_size(scheme_rect.center(), Vec2::splat(16.0)), palette);
    } else if trimmed.starts_with("https://") {
        let pill = Rect::from_center_size(scheme_rect.center(), Vec2::splat(22.0));
        painter.rect_filled(pill, 7u8, with_alpha(palette.success, if palette.dark { 28 } else { 32 }));
        draw_icon(&painter, scheme_rect.shrink(1.0), Icon::Lock, palette.success);
    } else if trimmed.starts_with("http://") {
        let pill = Rect::from_center_size(scheme_rect.center(), Vec2::splat(22.0));
        painter.rect_filled(pill, 7u8, with_alpha(palette.warning, 32));
        draw_icon(&painter, scheme_rect.shrink(1.0), Icon::Unlock, palette.warning);
    } else {
        draw_icon(&painter, scheme_rect.shrink(0.5), Icon::Search, palette.text_muted);
    }

    // Bookmark star on the right.
    let current_url = tabs
        .iter()
        .find(|t| Some(t.id) == active)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    let bookmarked = !current_url.is_empty() && state.bookmarks.contains(&current_url);
    let star_rect = Rect::from_center_size(Pos2::new(addr_rect.right() - 18.0, cy), Vec2::splat(26.0));
    let star_id = ui.scope_id().with("burnst_bookmark_btn");
    let star_resp = ui.interact(star_rect, star_id, Sense::click());
    let star_ht = ui.ctx().animate_bool_with_time(star_id.with("hov"), star_resp.hovered(), anim_time);
    if star_ht > 0.01 {
        painter.rect_filled(star_rect, 8u8, with_alpha(palette.surface_hover, (star_ht * 255.0) as u8));
    }
    if star_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    draw_icon(
        &painter,
        star_rect.shrink(5.5),
        if bookmarked { Icon::StarFilled } else { Icon::Star },
        if bookmarked {
            palette.accent
        } else {
            mix(palette.text_muted, palette.text, star_ht)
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
    let _ = star_resp.on_hover_text(if bookmarked {
        "Retirer des favoris (Ctrl+D)"
    } else {
        "Ajouter aux favoris (Ctrl+D)"
    });

    let trimmed = state.address_text.trim();
    // Subtle keycap hint when empty and unfocused.
    let hint_right = if !addr_focused && trimmed.is_empty() && addr_rect.width() > 360.0 {
        let k_rect = Rect::from_center_size(Pos2::new(star_rect.left() - 26.0, cy), Vec2::new(40.0, 20.0));
        painter.rect_filled(k_rect, 5u8, palette.well());
        painter.rect_stroke(k_rect, 5u8, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
        painter.text(k_rect.center(), Align2::CENTER_CENTER, "Ctrl L", semibold(9.5), palette.text_muted);
        k_rect.left() - 8.0
    } else {
        star_rect.left() - 6.0
    };

    let text_rect = Rect::from_min_max(
        Pos2::new(scheme_rect.right() + 9.0, addr_rect.top() + 1.0),
        Pos2::new(hint_right, addr_rect.bottom() - 1.0),
    );

    // Pretty unfocused URL highlighting (dim scheme, crisp host, muted path) vs live TextEdit when focused.
    if !addr_focused && !trimmed.is_empty() && !state.address_dirty {
        let click_resp = ui.interact(text_rect, ui.scope_id().with("burnst_url_preview"), Sense::click());
        if click_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }
        draw_pretty_url(&painter, text_rect, trimmed, palette);
        if click_resp.clicked() {
            ui.ctx().memory_mut(|m| m.request_focus(addr_id));
            if let Some(mut text_state) = TextEditState::load(ui.ctx(), addr_id) {
                text_state.cursor.set_char_range(Some(CCursorRange::two(
                    CCursor::new(0),
                    CCursor::new(state.address_text.chars().count()),
                )));
                text_state.store(ui.ctx(), addr_id);
            }
        }
    } else {
        let response = ui.put(
            text_rect,
            TextEdit::singleline(&mut state.address_text)
                .id(addr_id)
                .frame(Frame::NONE)
                .margin(Margin::symmetric(0, 6))
                .align(Align2::LEFT_CENTER)
                .font(font(13.0))
                .text_color(palette.text)
                .hint_text(egui::RichText::new("Rechercher ou saisir une adresse…").color(with_alpha(palette.text_muted, 195)))
                .desired_width(text_rect.width()),
        );
        if response.changed() {
            state.address_dirty = true;
        }
        if response.gained_focus() {
            if let Some(mut text_state) = TextEditState::load(ui.ctx(), addr_id) {
                text_state.cursor.set_char_range(Some(CCursorRange::two(
                    CCursor::new(0),
                    CCursor::new(state.address_text.chars().count()),
                )));
                text_state.store(ui.ctx(), addr_id);
            }
        }
        // Singleline TextEdit surrenders focus while handling Enter, so the press
        // is read from `lost_focus()` — `has_focus()` is already false this frame.
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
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
        if response.lost_focus() && !ui.input(|i| i.key_pressed(Key::Enter)) && state.address_dirty {
            if let Some(tab) = tabs.iter().find(|t| Some(t.id) == active) {
                if !tab.url.is_empty() {
                    state.address_dirty = false;
                    state.address_text = tab.url.clone();
                }
            }
        }
    }

    // Ultra-slim animated loading bar gliding along the bottom chrome edge (zero text overlap!).
    if loading {
        let bar_y = rect.bottom() - 2.0;
        let track = Rect::from_min_max(Pos2::new(rect.left() + 8.0, bar_y), Pos2::new(rect.right() - 8.0, bar_y + 2.0));
        painter.rect_filled(track, 1u8, with_alpha(palette.accent, 38));
        let phase = (ui.input(|i| i.time) as f32 * 0.72).fract();
        let seg_w = track.width() * 0.30;
        let start_x = track.left() - seg_w + (track.width() + seg_w * 1.4) * phase;
        let clamped_min = start_x.max(track.left());
        let clamped_max = (start_x + seg_w).min(track.right());
        if clamped_max > clamped_min {
            let pulse = Rect::from_min_max(Pos2::new(clamped_min, bar_y), Pos2::new(clamped_max, bar_y + 2.0));
            painter.rect_filled(pulse, 1u8, palette.accent);
        }
    }
}

/// Split a URL into `(scheme, host, rest)` for clean high-contrast unfocused display.
fn draw_pretty_url(painter: &egui::Painter, rect: Rect, url: &str, palette: &Palette) {
    let clipped = painter.with_clip_rect(rect);
    let cy = rect.center().y;
    let f = font(13.0);
    let host_f = semibold(13.0);

    let (scheme, rest) = if let Some(idx) = url.find("://") {
        (&url[..idx + 3], &url[idx + 3..])
    } else {
        ("", url)
    };
    let (host, path) = match rest.find(['/', '?', '#']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };

    let mut x = rect.left();
    if !scheme.is_empty() && scheme != "https://" {
        let g = clipped.layout_no_wrap(scheme.to_string(), f.clone(), with_alpha(palette.warning, 210));
        let w = g.size().x;
        clipped.galley(Pos2::new(x, cy - g.size().y * 0.5), g, palette.warning);
        x += w;
    } else if !scheme.is_empty() {
        let g = clipped.layout_no_wrap(scheme.to_string(), f.clone(), with_alpha(palette.text_muted, 155));
        let w = g.size().x;
        clipped.galley(Pos2::new(x, cy - g.size().y * 0.5), g, with_alpha(palette.text_muted, 155));
        x += w;
    }

    if !host.is_empty() {
        let g = clipped.layout_no_wrap(host.to_string(), host_f, palette.text);
        let w = g.size().x;
        clipped.galley(Pos2::new(x, cy - g.size().y * 0.5), g, palette.text);
        x += w;
    }

    if !path.is_empty() && x < rect.right() {
        let g = clipped.layout_no_wrap(path.to_string(), f, with_alpha(palette.text_muted, 195));
        clipped.galley(Pos2::new(x, cy - g.size().y * 0.5), g, with_alpha(palette.text_muted, 195));
    }
}

fn nav_button(
    ui: &Ui,
    painter: &egui::Painter,
    rect: Rect,
    icon: Icon,
    enabled: bool,
    palette: &Palette,
    anim_time: f32,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let id = ui.scope_id().with(("burnst_nav", rect.left() as i32));
    let resp = ui.interact(rect, id, sense);
    let ht = ui.ctx().animate_bool_with_time(id.with("hov"), enabled && resp.hovered(), anim_time);
    if ht > 0.01 {
        painter.rect_filled(rect, 9u8, with_alpha(palette.surface_hover, (ht * 255.0) as u8));
    }
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let color = if !enabled {
        with_alpha(palette.text_muted, 85)
    } else {
        mix(with_alpha(palette.text, 210), palette.text, ht)
    };
    draw_icon(painter, rect.shrink(7.5), icon, color);
    resp
}

/// Primary accent button spanning `width`.
pub fn accent_button(ui: &mut Ui, palette: &Palette, label: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let ht = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.10);
    let r = palette.ctrl_radius(10.0);
    let painter = ui.painter();
    let fill = mix(palette.accent, Color32::WHITE, ht * 0.14);
    if ht > 0.05 {
        painter.rect_stroke(rect.expand(1.0), r + 1, Stroke::new(2.0, with_alpha(palette.accent, (ht * 65.0) as u8)), StrokeKind::Outside);
    }
    painter.rect_filled(rect, r, fill);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.2), palette.accent_text);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[allow(dead_code)]
fn _assert_font(_: FontId) {}

