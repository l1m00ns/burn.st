//! Shared painting helpers for the vault, security, Tor and bookmark panels.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::color::{mix, with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::widgets::{font, semibold, slider, truncate};

/// Hero card shared by the protection panels: glyph disc on the left, title,
/// one detail line, an optional status dot + label and an optional corner badge.
#[allow(clippy::too_many_arguments)]
pub fn hero_card(
    ui: &mut Ui,
    palette: &Palette,
    icon: Icon,
    tone: Color32,
    title: &str,
    detail: &str,
    status: Option<(&str, Color32)>,
    badge: Option<(&str, Color32)>,
) {
    let width = ui.available_width();
    let (hero, _) = ui.allocate_exact_size(Vec2::new(width, 98.0), Sense::hover());
    let painter = ui.painter_at(hero);
    let radius = palette.radius.clamp(10.0, 20.0) as u8;
    painter.rect_filled(hero, radius, mix(palette.card(), tone, 0.09));
    painter.rect_stroke(hero, radius, Stroke::new(1.0, with_alpha(tone, 90)), StrokeKind::Inside);
    let center = Pos2::new(hero.left() + 44.0, hero.center().y);
    painter.circle_filled(center, 29.0, with_alpha(tone, 34));
    draw_icon(&painter, Rect::from_center_size(center, Vec2::splat(32.0)), icon, tone);
    let text_x = hero.left() + 86.0;

    let mut badge_left = f32::INFINITY;
    if let Some((label, color)) = badge {
        let g = painter.layout_no_wrap(label.into(), semibold(9.5), color);
        let pill_w = g.size().x + 16.0;
        let pill = Rect::from_min_size(
            Pos2::new(hero.right() - 12.0 - pill_w, hero.top() + 11.0),
            Vec2::new(pill_w, 19.0),
        );
        painter.rect_filled(pill, 9u8, with_alpha(color, 30));
        painter.rect_stroke(pill, 9u8, Stroke::new(1.0, with_alpha(color, 110)), StrokeKind::Inside);
        painter.text(pill.center(), Align2::CENTER_CENTER, label, semibold(9.5), color);
        badge_left = pill.left();
    }

    // The badge only sits on the title row, so the two lower lines can use the
    // full card width.
    let title_w = if badge.is_some() {
        (badge_left - 8.0 - text_x).max(40.0)
    } else {
        (hero.right() - 12.0 - text_x).max(40.0)
    };
    let title = truncate(&painter, title, semibold(14.5), title_w, palette.text);
    painter.text(Pos2::new(text_x, hero.top() + 26.0), Align2::LEFT_CENTER, title, semibold(14.5), palette.text);
    let detail_w = (hero.right() - 12.0 - text_x).max(40.0);
    let detail = truncate(&painter, detail, font(11.5), detail_w, palette.text_muted);
    painter.text(Pos2::new(text_x, hero.top() + 47.0), Align2::LEFT_CENTER, detail, font(11.5), palette.text_muted);

    if let Some((label, color)) = status {
        painter.circle_filled(Pos2::new(text_x + 4.0, hero.top() + 71.0), 3.0, color);
        let label = truncate(&painter, label, font(11.0), (hero.right() - 14.0 - text_x - 14.0).max(40.0), palette.text_muted);
        painter.text(Pos2::new(text_x + 14.0, hero.top() + 71.0), Align2::LEFT_CENTER, label, font(11.0), palette.text_muted);
    }
}

/// Dismissed-by-time feedback strip. `is_error` picks the danger tone.
pub fn message_banner(ui: &mut Ui, palette: &Palette, message: Option<&(String, bool)>) {
    let Some((text, is_error)) = message else {
        return;
    };
    let tone = if *is_error { palette.danger } else { palette.success };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10u8, mix(palette.card(), tone, 0.12));
    painter.rect_stroke(rect, 10u8, Stroke::new(1.0, with_alpha(tone, 100)), StrokeKind::Inside);
    let text = truncate(&painter, text, font(11.5), rect.width() - 24.0, palette.text);
    painter.text(Pos2::new(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, text, font(11.5), palette.text);
}

/// Small muted caption placed above an input.
pub fn field_label(ui: &mut Ui, palette: &Palette, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover());
    let clipped = ui.painter().with_clip_rect(rect);
    let text = truncate(&clipped, text, font(11.0), rect.width(), palette.text_muted);
    clipped.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, text, font(11.0), palette.text_muted);
}

/// Labelled slider row. Returns true when the value changed.
pub fn slider_row(
    ui: &mut Ui,
    palette: &Palette,
    label: &str,
    value_text: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let painter = ui.painter();
    painter.text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, font(12.5), palette.text);
    painter.text(Pos2::new(rect.right(), rect.center().y), Align2::RIGHT_CENTER, value_text, semibold(11.5), palette.accent);
    slider(ui, value, range, palette)
}

/// Muted multi-line explanatory footnote.
pub fn note_block(ui: &mut Ui, palette: &Palette, lines: &[&str]) {
    let height = lines.len() as f32 * 15.0 + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    for (index, line) in lines.iter().enumerate() {
        let text = truncate(&painter, line, font(10.5), rect.width(), palette.text_muted);
        painter.text(
            Pos2::new(rect.left(), rect.top() + 8.0 + index as f32 * 15.0),
            Align2::LEFT_CENTER,
            text,
            font(10.5),
            palette.text_muted,
        );
    }
}
