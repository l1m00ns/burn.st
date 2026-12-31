//! Hand-painted widgets that give Burn.st its own feel.
//!
//! Everything here is drawn with the egui painter instead of relying on the
//! default egui theme, so the look is identical on every platform and no
//! widget styling leaks between themes.

use std::ops::RangeInclusive;
use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, Context, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    Painter, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::color::{with_alpha, Palette};
use crate::icons::{draw_icon, Icon};

const SEMIBOLD: &str = "burnst-semibold";
const BOLD: &str = "burnst-bold";

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(SEMIBOLD)))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(BOLD)))
}

/// Load Segoe UI (regular / semibold / bold) when available; fall back to the
/// bundled egui fonts on other systems. Safe to call more than once.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let mut loaded_regular = Vec::new();
    let mut loaded_semibold = Vec::new();
    let mut loaded_bold = Vec::new();
    let mut loaded_cjk = Vec::new();

    let candidates: [(&str, &str, &mut Vec<String>); 3] = [
        (r"C:\Windows\Fonts\segoeui.ttf", "Segoe UI", &mut loaded_regular),
        (r"C:\Windows\Fonts\seguisb.ttf", "Segoe UI Semibold", &mut loaded_semibold),
        (r"C:\Windows\Fonts\segoeuib.ttf", "Segoe UI Bold", &mut loaded_bold),
    ];
    for (path, name, target) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            target.push(name.to_string());
        }
    }

    // CJK fallbacks for tab titles and chrome text, so pages in Chinese,
    // Japanese or Korean keep readable labels in the native UI.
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

    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        for name in loaded_regular.iter().rev() {
            family.insert(0, name.clone());
        }
        for name in loaded_semibold.iter() {
            family.push(name.clone());
        }
        for name in loaded_bold.iter() {
            family.push(name.clone());
        }
        family.extend(loaded_cjk.iter().cloned());
    }
    let proportional_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut semibold_family = loaded_semibold.clone();
    semibold_family.extend(proportional_fallback.iter().cloned());
    let mut bold_family = loaded_bold.clone();
    bold_family.extend(proportional_fallback.iter().cloned());
    // Even when the Windows fonts are missing the custom families must exist.
    let mut semibold_family = semibold_family;
    if semibold_family.is_empty() {
        semibold_family = proportional_fallback.clone();
    }
    let mut bold_family = bold_family;
    if bold_family.is_empty() {
        bold_family = proportional_fallback;
    }
    fonts.families.insert(FontFamily::Name(Arc::from(SEMIBOLD)), semibold_family);
    fonts.families.insert(FontFamily::Name(Arc::from(BOLD)), bold_family);
    ctx.set_fonts(fonts);
}

/// Truncate `text` with an ellipsis so it fits into `max_width` pixels.
pub fn truncate(painter: &Painter, text: &str, font: FontId, max_width: f32, color: egui::Color32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    if galley.size().x <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        let w = painter.layout_no_wrap(candidate, font.clone(), color).size().x;
        if w <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

/// Draw a single line of text clipped to `rect`.
pub fn paint_text(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: FontId,
    color: egui::Color32,
    anchor: Align2,
) {
    let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    clipped.text(anchor.pos_in_rect(&rect), anchor, text, font, color);
}

/// Convenience: vertically centred left-aligned text inside `rect` (clipped).
pub fn label_left(painter: &Painter, rect: Rect, text: &str, font: FontId, color: egui::Color32) {
    let p = Pos2::new(rect.left(), rect.center().y);
    let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    clipped.text(p, Align2::LEFT_CENTER, text, font, color);
}

/// Icon button with hover wash. Allocates `size` × `size`.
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
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, 9u8, palette.surface_hover);
    } else if enabled && response.is_pointer_button_down_on() {
        painter.rect_filled(rect, 9u8, palette.surface);
    }
    let color = if !enabled {
        with_alpha(palette.text_muted, 110)
    } else if hovered {
        palette.text
    } else {
        with_alpha(palette.text, 220)
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size * 0.62));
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

/// Rounded toggle switch. Returns true when the value changed this frame.
pub fn toggle(ui: &mut Ui, on: &mut bool, palette: &Palette) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(40.0, 24.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let mut changed = false;
    if response.clicked() {
        *on = !*on;
        changed = true;
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let track = Rect::from_center_size(rect.center(), Vec2::new(38.0, 22.0));
    let painter = ui.painter();
    let off = palette.well();
    let on_col = palette.accent;
    let track_col = crate::color::mix(off, on_col, t);
    painter.rect_filled(track, 11u8, track_col);
    if !*on {
        painter.rect_stroke(track, 11u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
    }
    let knob_x = track.left() + 11.0 + (track.width() - 22.0) * t;
    painter.circle_filled(Pos2::new(knob_x, track.center().y), 8.0, if *on { palette.accent_text } else { palette.text });
    changed
}

/// Segmented control spanning the available width. Returns true if changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    options: &[(T, &str)],
    selected: &mut T,
    palette: &Palette,
) -> bool {
    let width = ui.available_width();
    let (rect, container) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 10u8, palette.well());
    let mut changed = false;
    if options.is_empty() {
        return false;
    }
    let seg_w = rect.width() / options.len() as f32;
    for (index, (value, label)) in options.iter().enumerate() {
        let seg_rect = Rect::from_min_size(Pos2::new(rect.left() + index as f32 * seg_w, rect.top()), Vec2::new(seg_w, rect.height())).shrink(3.0);
        let id = container.id.with(("segment", index));
        let resp = ui.interact(seg_rect, id, Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let active = *selected == *value;
        if active {
            painter.rect_filled(seg_rect, 8u8, palette.accent);
        } else if resp.hovered() {
            painter.rect_filled(seg_rect, 8u8, palette.surface_hover);
        }
        let color = if active { palette.accent_text } else { palette.text_muted };
        let font = if active { semibold(12.5) } else { font(12.5) };
        painter.with_clip_rect(seg_rect).text(seg_rect.center(), Align2::CENTER_CENTER, *label, font, color);
        if resp.clicked() && !active {
            *selected = *value;
            changed = true;
        }
    }
    changed
}

/// Slider with a filled accent track. Returns true when the value changed.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, palette: &Palette) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click_and_drag());
    let (min, max) = (*range.start(), *range.end());
    let span = (max - min).max(f32::EPSILON);
    let track = Rect::from_min_max(Pos2::new(rect.left() + 9.0, rect.center().y - 2.5), Pos2::new(rect.right() - 9.0, rect.center().y + 2.5));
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
    let painter = ui.painter();
    painter.rect_filled(track, 3u8, palette.well());
    let filled = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * t, track.bottom()));
    painter.rect_filled(filled, 3u8, palette.accent);
    let knob = Pos2::new(track.left() + track.width() * t, rect.center().y);
    if response.hovered() || response.dragged() {
        painter.circle_filled(knob, 10.0, with_alpha(palette.accent, 60));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    painter.circle_filled(knob, 6.5, palette.accent);
    painter.circle_stroke(knob, 6.5, Stroke::new(2.0, palette.card()));
    changed
}

/// Themed single-line text input with a painted rounded frame.
pub fn text_input(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    text: &mut String,
    hint: &str,
    palette: &Palette,
) -> Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 9u8, palette.well());
    painter.rect_stroke(rect, 9u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let input_id = ui.scope_id().with(("burnst-input", id));
    let response = ui.put(
        inner,
        TextEdit::singleline(text)
            .id(input_id)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(0, 8))
            .align(Align2::LEFT_CENTER)
            .font(font(13.0))
            .text_color(palette.text)
            .hint_text(RichText::new(hint).color(with_alpha(palette.text_muted, 200)))
            .desired_width(inner.width()),
    );
    if response.has_focus() {
        let painter = ui.painter();
        painter.rect_stroke(rect, 9u8, Stroke::new(1.5, palette.accent), StrokeKind::Inside);
    }
    response
}

/// Masked single-line input for passwords and other secrets.
pub fn password_input(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    text: &mut String,
    hint: &str,
    palette: &Palette,
) -> Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 9u8, palette.well());
    painter.rect_stroke(rect, 9u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
    let inner = rect.shrink2(Vec2::new(10.0, 0.0));
    let input_id = ui.scope_id().with(("burnst-secret-input", id));
    let response = ui.put(
        inner,
        TextEdit::singleline(text)
            .id(input_id)
            .password(true)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(0, 8))
            .align(Align2::LEFT_CENTER)
            .font(font(13.0))
            .text_color(palette.text)
            .hint_text(RichText::new(hint).color(with_alpha(palette.text_muted, 200)))
            .desired_width(inner.width()),
    );
    if response.has_focus() {
        let painter = ui.painter();
        painter.rect_stroke(rect, 9u8, Stroke::new(1.5, palette.accent), StrokeKind::Inside);
    }
    response
}

/// Neutral secondary button (well fill, subtle border).
pub fn secondary_button(ui: &mut Ui, palette: &Palette, label: &str, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let painter = ui.painter();
    let fill = if resp.hovered() { palette.surface_hover } else { palette.well() };
    painter.rect_filled(rect, 9u8, fill);
    painter.rect_stroke(rect, 9u8, Stroke::new(1.0, palette.border), StrokeKind::Inside);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, semibold(12.0), palette.text);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Small inline text button (e.g. "Supprimer", "Modifier").
pub fn link_button(ui: &mut Ui, _palette: &Palette, label: &str, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), semibold(11.5), color);
    let width = galley.size().x + 14.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6u8, with_alpha(color, 26));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, semibold(11.5), color);
    resp
}

/// Small section caption used inside the side panel.
pub fn section_header(ui: &mut Ui, palette: &Palette, title: &str, subtitle: Option<&str>) {
    ui.add_space(6.0);
    let height = if subtitle.is_some() { 36.0 } else { 20.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.top() + 8.0),
        Align2::LEFT_CENTER,
        title,
        semibold(13.5),
        palette.text,
    );
    if let Some(sub) = subtitle {
        let sub = truncate(painter, sub, font(11.5), rect.width(), palette.text_muted);
        painter.text(
            Pos2::new(rect.left(), rect.top() + 26.0),
            Align2::LEFT_CENTER,
            sub,
            font(11.5),
            palette.text_muted,
        );
    }
}

/// Draw a rounded card frame around `content`.
pub fn card<R>(ui: &mut Ui, palette: &Palette, content: impl FnOnce(&mut Ui) -> R) -> R {
    let radius = palette.radius.clamp(8.0, 24.0) as u8;
    Frame::NONE
        .fill(palette.card())
        .stroke(Stroke::new(1.0, palette.separator()))
        .corner_radius(radius)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

/// A compact label + toggle row inside the panel. Returns true if toggled.
pub fn toggle_row(ui: &mut Ui, palette: &Palette, title: &str, subtitle: &str, on: &mut bool) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let text_width = rect.width() - 54.0;
    let painter = ui.painter();
    painter.text(Pos2::new(rect.left(), rect.top() + 13.0), Align2::LEFT_CENTER, title, font(13.0), palette.text);
    let sub = truncate(painter, subtitle, font(11.0), text_width, palette.text_muted);
    painter.text(Pos2::new(rect.left(), rect.top() + 30.0), Align2::LEFT_CENTER, sub, font(11.0), palette.text_muted);
    let toggle_rect = Rect::from_min_size(Pos2::new(rect.right() - 44.0, rect.center().y - 12.0), Vec2::new(40.0, 24.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(toggle_rect).layout(egui::Layout::left_to_right(Align::Center)));
    toggle(&mut child, on, palette)
}

/// Small rounded pill label. Returns the allocated rect.
pub fn badge(ui: &mut Ui, text: &str, fg: egui::Color32, bg: egui::Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(10.5), fg);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 10u8, bg);
    painter.text(rect.center(), Align2::CENTER_CENTER, text, semibold(10.5), fg);
    rect
}

/// Build a multi-style line for the painter (used for rich labels).
pub fn styled_job(text: &str, font: FontId, color: egui::Color32) -> LayoutJob {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap.max_width = f32::INFINITY;
    job
}
