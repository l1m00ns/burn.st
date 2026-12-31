//! Hand-painted widgets and fast cached text utilities for Burn.st.
//!
//! Everything here is drawn with the egui painter so the look stays sharp,
//! uniform and low-latency across every theme and platform.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Align2, Color32, Context, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    Painter, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::color::{mix, with_alpha, Palette};
use crate::icons::{draw_icon, Icon};

const SEMIBOLD: &str = "burnst-semibold";
const BOLD: &str = "burnst-bold";

static CJK_LOADED: AtomicBool = AtomicBool::new(false);

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(SEMIBOLD)))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(BOLD)))
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

const PLEX_REGULAR: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
const PLEX_MEDIUM: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Medium.ttf");
const PLEX_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
const PLEX_BOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Bold.ttf");
const PLEX_MONO: &[u8] = include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf");

fn build_fonts(include_cjk: bool) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut loaded_cjk = Vec::new();

    // Embedded type family: deterministic rendering on every platform, zero
    // dependency on installed system fonts. IBM Plex Sans + Mono (OFL).
    for (name, bytes) in [
        ("Burnst Plex Regular", PLEX_REGULAR),
        ("Burnst Plex Medium", PLEX_MEDIUM),
        ("Burnst Plex SemiBold", PLEX_SEMIBOLD),
        ("Burnst Plex Bold", PLEX_BOLD),
        ("Burnst Plex Mono", PLEX_MONO),
    ] {
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    }

    // Load large CJK font files lazily so startup avoids reading ~33 MB synchronously.
    if include_cjk {
        #[cfg(target_os = "windows")]
        let cjk_candidates: &[(&str, &str)] = &[
            (r"C:\Windows\Fonts\malgun.ttf", "Malgun Gothic"),
            (r"C:\Windows\Fonts\msyh.ttc", "Microsoft YaHei"),
        ];
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        let cjk_candidates: &[(&str, &str)] = &[
            ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "Noto Sans CJK"),
            ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", "WenQuanYi Micro Hei"),
        ];
        #[cfg(target_os = "macos")]
        let cjk_candidates: &[(&str, &str)] = &[
            ("/System/Library/Fonts/AppleSDGothicNeo.ttc", "Apple SD Gothic Neo"),
            ("/System/Library/Fonts/STHeiti Medium.ttc", "STHeiti Medium"),
        ];
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "freebsd", target_os = "macos")))]
        let cjk_candidates: &[(&str, &str)] = &[];
        for (path, name) in cjk_candidates {
            if !fonts.font_data.contains_key(*name) {
                if let Ok(bytes) = std::fs::read(path) {
                    fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
                    loaded_cjk.push(name.to_string());
                }
            }
        }
    }

    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        for name in ["Burnst Plex Regular", "Burnst Plex Medium"] {
            family.insert(0, name.to_string());
        }
        family.extend(loaded_cjk.iter().cloned());
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        family.insert(0, "Burnst Plex Mono".to_string());
        family.extend(loaded_cjk.iter().cloned());
    }
    let proportional_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut semibold_family = vec!["Burnst Plex SemiBold".to_string()];
    semibold_family.extend(proportional_fallback.iter().cloned());
    let mut bold_family = vec!["Burnst Plex Bold".to_string()];
    bold_family.extend(proportional_fallback.iter().cloned());
    fonts.families.insert(FontFamily::Name(Arc::from(SEMIBOLD)), semibold_family);
    fonts.families.insert(FontFamily::Name(Arc::from(BOLD)), bold_family);
    fonts
}

/// Fast startup font installation (~2.8 MB on Windows; CJK loaded lazily on demand).
pub fn install_fonts(ctx: &Context) {
    CJK_LOADED.store(false, Ordering::Relaxed);
    ctx.set_fonts(build_fonts(false));
}

/// True when `text` contains East Asian glyphs requiring CJK fallback fonts.
pub fn contains_cjk(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c as u32,
            0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF
        )
    })
}

/// Upgrade font definitions with CJK fallbacks once when non-Latin chrome text appears.
pub fn ensure_cjk_fonts(ctx: &Context) {
    if !CJK_LOADED.swap(true, Ordering::Relaxed) {
        ctx.set_fonts(build_fonts(true));
        clear_truncate_cache();
    }
}

thread_local! {
    static TRUNCATE_CACHE: RefCell<HashMap<u64, String>> = RefCell::new(HashMap::with_capacity(128));
}

fn clear_truncate_cache() {
    TRUNCATE_CACHE.with(|c| c.borrow_mut().clear());
}

fn truncate_key(text: &str, font: &FontId, max_width: f32) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    ((max_width * 2.0).round() as i32).hash(&mut hasher);
    ((font.size * 10.0).round() as i32).hash(&mut hasher);
    format_family_tag(&font.family).hash(&mut hasher);
    hasher.finish()
}

fn format_family_tag(family: &FontFamily) -> u8 {
    match family {
        FontFamily::Proportional => 0,
        FontFamily::Monospace => 1,
        FontFamily::Name(n) if n.as_ref() == SEMIBOLD => 2,
        FontFamily::Name(n) if n.as_ref() == BOLD => 3,
        FontFamily::Name(_) => 4,
    }
}

/// Truncate `text` with an ellipsis so it fits into `max_width` pixels (cached O(1) on repeat frames).
pub fn truncate(painter: &Painter, text: &str, font: FontId, max_width: f32, color: Color32) -> String {
    if max_width <= 0.0 || text.is_empty() {
        return String::new();
    }
    // Quick upper-bound check: short labels almost never exceed width.
    let key = truncate_key(text, &font, max_width);
    if let Some(cached) = TRUNCATE_CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return cached;
    }

    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    let out = if galley.size().x <= max_width {
        text.to_string()
    } else {
        let chars: Vec<char> = text.chars().collect();
        let mut lo = 0usize;
        let mut hi = chars.len();
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            let mut candidate = String::with_capacity(mid * 2 + 4);
            for ch in &chars[..mid] {
                candidate.push(*ch);
            }
            candidate.push('…');
            let w = painter.layout_no_wrap(candidate, font.clone(), color).size().x;
            if w <= max_width {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let mut result: String = chars[..lo].iter().collect();
        result.push('…');
        result
    };

    TRUNCATE_CACHE.with(|c| {
        let mut map = c.borrow_mut();
        if map.len() > 512 {
            map.clear();
        }
        map.insert(key, out.clone());
    });
    out
}

/// Draw a single line of text clipped to `rect`.
pub fn paint_text(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: FontId,
    color: Color32,
    anchor: Align2,
) {
    let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    clipped.text(anchor.pos_in_rect(&rect), anchor, text, font, color);
}

/// Convenience: vertically centred left-aligned text inside `rect` (clipped).
pub fn label_left(painter: &Painter, rect: Rect, text: &str, font: FontId, color: Color32) {
    let p = Pos2::new(rect.left(), rect.center().y);
    let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    clipped.text(p, Align2::LEFT_CENTER, text, font, color);
}

/// Icon button with smooth hover wash. Allocates `size` × `size`.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    palette: &Palette,
    enabled: bool,
    tooltip: &str,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let hovered = enabled && response.hovered();
    let t = ui.ctx().animate_bool_with_time(response.id, hovered, 0.10);
    let painter = ui.painter();
    if t > 0.01 {
        let alpha = (t * 255.0) as u8;
        painter.rect_filled(rect, 8u8, with_alpha(palette.surface_hover, alpha));
    } else if enabled && response.is_pointer_button_down_on() {
        painter.rect_filled(rect, 8u8, palette.surface);
    }
    let color = if !enabled {
        with_alpha(palette.text_muted, 105)
    } else {
        mix(with_alpha(palette.text, 215), palette.text, t)
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.58));
    draw_icon(painter, icon_rect, icon, color);
    if response.hovered() {
        ui.ctx().set_cursor_icon(if enabled { CursorIcon::PointingHand } else { CursorIcon::Default });
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Crisp rounded toggle switch (`36×20`). Returns true when toggled.
pub fn toggle(ui: &mut Ui, on: &mut bool, palette: &Palette) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let mut changed = false;
    if response.clicked() {
        *on = !*on;
        changed = true;
    }
    paint_toggle(ui, rect, response.id, *on, response.hovered(), palette);
    changed
}

fn paint_toggle(
    ui: &Ui,
    rect: Rect,
    id: egui::Id,
    on: bool,
    hovered: bool,
    palette: &Palette,
) {
    let t = ui.ctx().animate_bool_responsive(id, on);
    let track = Rect::from_center_size(rect.center(), Vec2::new(36.0, 20.0));
    let painter = ui.painter();
    let off = if hovered { palette.surface_hover } else { palette.well() };
    let on_col = if hovered {
        mix(palette.accent, Color32::WHITE, 0.12)
    } else {
        palette.accent
    };
    let track_col = mix(off, on_col, t);
    painter.rect_filled(track, 10u8, track_col);
    if t < 0.99 {
        painter.rect_stroke(
            track,
            10u8,
            Stroke::new(1.0, with_alpha(palette.border, ((1.0 - t) * 200.0) as u8)),
            StrokeKind::Inside,
        );
    }
    let knob_x = track.left() + 10.0 + (track.width() - 20.0) * t;
    let knob_c = Pos2::new(knob_x, track.center().y);
    if hovered {
        painter.circle_filled(knob_c, 9.5, with_alpha(if on { palette.accent } else { palette.text }, 36));
    }
    painter.circle_filled(knob_c + Vec2::new(0.0, 0.8), 7.2, with_alpha(Color32::BLACK, if palette.dark { 75 } else { 28 }));
    let knob_col = mix(if palette.dark { palette.text } else { Color32::WHITE }, palette.accent_text, t);
    painter.circle_filled(knob_c, 7.0, knob_col);
}

/// Animated segmented control spanning the available width. Returns true if changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    options: &[(T, &str)],
    selected: &mut T,
    palette: &Palette,
) -> bool {
    let width = ui.available_width();
    let (rect, container) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    let painter = ui.painter();
    let r = palette.ctrl_radius(11.0);
    painter.rect_filled(rect, r, palette.well());
    painter.rect_stroke(rect, r, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
    let mut changed = false;
    if options.is_empty() {
        return false;
    }
    let seg_w = rect.width() / options.len() as f32;
    let selected_idx = options.iter().position(|(v, _)| *v == *selected).unwrap_or(0) as f32;
    let anim_idx = ui.ctx().animate_value_with_time(container.id.with("seg_pos"), selected_idx, 0.14);

    // Smooth sliding active pill.
    let pill = Rect::from_min_size(
        Pos2::new(rect.left() + anim_idx * seg_w, rect.top()),
        Vec2::new(seg_w, rect.height()),
    )
    .shrink(2.5);
    let pill_r = r.saturating_sub(2).max(4);
    painter.rect_filled(pill, pill_r, palette.accent);

    for (index, (value, label)) in options.iter().enumerate() {
        let seg_rect = Rect::from_min_size(
            Pos2::new(rect.left() + index as f32 * seg_w, rect.top()),
            Vec2::new(seg_w, rect.height()),
        )
        .shrink(2.5);
        let id = container.id.with(("segment", index));
        let resp = ui.interact(seg_rect, id, Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let active = *selected == *value;
        if !active && resp.hovered() {
            painter.rect_filled(seg_rect, pill_r, with_alpha(palette.surface_hover, 175));
        }
        let color = if active {
            palette.accent_text
        } else if resp.hovered() {
            palette.text
        } else {
            palette.text_muted
        };
        let f = if active { semibold(12.0) } else { font(12.0) };
        painter
            .with_clip_rect(seg_rect)
            .text(seg_rect.center(), Align2::CENTER_CENTER, *label, f, color);
        if resp.clicked() && !active {
            *selected = *value;
            changed = true;
        }
    }
    changed
}

/// Slider with a glowing accent track. Returns true when the value changed.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, palette: &Palette) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click_and_drag());
    let (min, max) = (*range.start(), *range.end());
    let span = (max - min).max(f32::EPSILON);
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 8.0, rect.center().y - 2.0),
        Pos2::new(rect.right() - 8.0, rect.center().y + 2.0),
    );
    let mut changed = false;
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            let new_value = min + t * span;
            if (new_value - *value).abs() > f32::EPSILON {
                *value = new_value;
                changed = true;
            }
        }
    }
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let active = response.hovered() || response.dragged();
    let painter = ui.painter();
    painter.rect_filled(track, 2u8, palette.well());
    let filled = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * t, track.bottom()));
    painter.rect_filled(filled, 2u8, palette.accent);
    let knob = Pos2::new(track.left() + track.width() * t, rect.center().y);
    if active {
        painter.circle_filled(knob, 10.5, palette.accent_glow());
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    painter.circle_filled(knob, 6.2, palette.accent);
    painter.circle_stroke(knob, 6.2, Stroke::new(1.8, palette.card()));
    changed
}

/// Themed single-line text input with a painted rounded frame and focus halo.
pub fn text_input(
    ui: &mut Ui,
    id: impl Hash + std::fmt::Debug,
    text: &mut String,
    hint: &str,
    palette: &Palette,
) -> Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
    let painter = ui.painter().clone();
    let r = palette.ctrl_radius(11.0);
    painter.rect_filled(rect, r, palette.well());
    painter.rect_stroke(rect, r, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let input_id = ui.scope_id().with(("burnst-input", id));
    let response = ui.put(
        inner,
        TextEdit::singleline(text)
            .id(input_id)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(0, 7))
            .align(Align2::LEFT_CENTER)
            .font(font(12.5))
            .text_color(palette.text)
            .hint_text(RichText::new(hint).color(with_alpha(palette.text_muted, 195)))
            .desired_width(inner.width()),
    );
    if response.has_focus() {
        let p = ui.painter();
        p.rect_stroke(rect.expand(1.5), r + 1, Stroke::new(3.0, palette.accent_glow()), StrokeKind::Outside);
        p.rect_stroke(rect, r, Stroke::new(1.4, palette.accent), StrokeKind::Inside);
    }
    response
}

/// Masked single-line input for passwords and other secrets.
pub fn password_input(
    ui: &mut Ui,
    id: impl Hash + std::fmt::Debug,
    text: &mut String,
    hint: &str,
    palette: &Palette,
) -> Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
    let painter = ui.painter().clone();
    let r = palette.ctrl_radius(11.0);
    painter.rect_filled(rect, r, palette.well());
    painter.rect_stroke(rect, r, Stroke::new(1.0, palette.separator()), StrokeKind::Inside);
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let input_id = ui.scope_id().with(("burnst-secret-input", id));
    let response = ui.put(
        inner,
        TextEdit::singleline(text)
            .id(input_id)
            .password(true)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(0, 7))
            .align(Align2::LEFT_CENTER)
            .font(font(12.5))
            .text_color(palette.text)
            .hint_text(RichText::new(hint).color(with_alpha(palette.text_muted, 195)))
            .desired_width(inner.width()),
    );
    if response.has_focus() {
        let p = ui.painter();
        p.rect_stroke(rect.expand(1.5), r + 1, Stroke::new(3.0, palette.accent_glow()), StrokeKind::Outside);
        p.rect_stroke(rect, r, Stroke::new(1.4, palette.accent), StrokeKind::Inside);
    }
    response
}

/// Neutral secondary button (well fill, subtle border, smooth hover).
pub fn secondary_button(ui: &mut Ui, palette: &Palette, label: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let r = palette.ctrl_radius(10.0);
    let painter = ui.painter();
    let fill = mix(palette.well(), palette.surface_hover, t);
    painter.rect_filled(rect, r, fill);
    painter.rect_stroke(rect, r, Stroke::new(1.0, mix(palette.separator(), palette.accent, t * 0.35)), StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.0), palette.text);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Small inline text button (e.g. "Supprimer", "Modifier").
pub fn link_button(ui: &mut Ui, _palette: &Palette, label: &str, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), semibold(11.5), color);
    let width = galley.size().x + 12.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6u8, with_alpha(color, 28));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, semibold(11.5), color);
    resp
}

/// Section caption used inside the side panel. The subtitle wraps instead of
/// being cut, so no explanation is ever lost to the panel width.
pub fn section_header(ui: &mut Ui, palette: &Palette, title: &str, subtitle: Option<&str>) {
    ui.add_space(8.0);
    let width = ui.available_width();
    let title_h = 18.0;
    let sub_galley = subtitle.map(|s| {
        let mut job = LayoutJob::simple(s.to_string(), font(11.2), palette.text_muted, width);
        job.wrap.max_width = width;
        ui.painter().layout_job(job)
    });
    let sub_h = sub_galley.as_ref().map(|g| g.size().y).unwrap_or(0.0);
    let total_h = title_h + if sub_galley.is_some() { 2.0 + sub_h } else { 0.0 } + 4.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter();
    // Short ember tick anchors each section without repeating dots on every row.
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 4.0), Vec2::new(2.5, 12.0)),
        1u8,
        palette.accent,
    );
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 9.5),
        Align2::LEFT_CENTER,
        title,
        semibold(12.8),
        palette.text,
    );
    if let Some(galley) = sub_galley {
        painter.galley(Pos2::new(rect.left() + 10.0, rect.top() + title_h + 2.0), galley, palette.text_muted);
    }
}

/// Draw a refined rounded card frame around `content`.
pub fn card<R>(ui: &mut Ui, palette: &Palette, content: impl FnOnce(&mut Ui) -> R) -> R {
    let radius = palette.radius.clamp(8.0, 22.0) as u8;
    let resp = Frame::NONE
        .fill(palette.card())
        .stroke(Stroke::new(1.0, palette.separator()))
        .corner_radius(radius)
        .inner_margin(Margin::symmetric(13, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        });
    // Subtle top specular sheen line.
    if palette.dark {
        let r = resp.response.rect;
        ui.painter().line_segment(
            [
                Pos2::new(r.left() + radius as f32, r.top() + 0.5),
                Pos2::new(r.right() - radius as f32, r.top() + 0.5),
            ],
            Stroke::new(1.0, palette.sheen()),
        );
    }
    resp.inner
}

/// Clickable full-row label + wrapped subtitle + animated toggle switch.
pub fn toggle_row(ui: &mut Ui, palette: &Palette, title: &str, subtitle: &str, on: &mut bool) -> bool {
    let width = ui.available_width();
    let text_width = (width - 62.0).max(60.0);
    let mut job = LayoutJob::simple(subtitle.to_string(), font(11.0), palette.text_muted, text_width);
    job.wrap.max_width = text_width;
    let sub_galley = ui.painter().layout_job(job);
    let sub_h = sub_galley.size().y.max(14.0);
    let row_h = (10.0 + 16.0 + 3.0 + sub_h + 10.0).max(46.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::click());
    let hovered = resp.hovered();
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(
            rect.expand2(Vec2::new(7.0, 0.0)),
            7u8,
            with_alpha(palette.surface_hover, if palette.dark { 110 } else { 140 }),
        );
    }
    painter.text(
        Pos2::new(rect.left(), rect.top() + 18.0),
        Align2::LEFT_CENTER,
        title,
        font(12.6),
        palette.text,
    );
    painter.galley(Pos2::new(rect.left(), rect.top() + 29.0), sub_galley, palette.text_muted);
    let toggle_rect = Rect::from_min_size(Pos2::new(rect.right() - 40.0, rect.center().y - 11.0), Vec2::new(38.0, 22.0));
    paint_toggle(ui, toggle_rect, resp.id.with("knob"), *on, hovered, palette);
    changed
}

/// Small rounded pill label. Returns the allocated rect.
pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(10.5), fg);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 10u8, bg);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, semibold(10.5), fg);
    rect
}

/// Build a multi-style line for the painter (used for rich labels).
pub fn styled_job(text: &str, font: FontId, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap.max_width = f32::INFINITY;
    job
}
