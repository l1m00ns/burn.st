//! Shared painting helpers for the vault, security, Tor and bookmark panels.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::color::{with_alpha, Palette};
use crate::icons::{draw_icon, Icon};
use crate::widgets::{font, semibold, slider, truncate};

/// Hero card shared by the protection panels: ember status rule, plain glyph,
/// title, one detail line, an optional dot + status and an optional corner badge.
/// Flat card surface — no tinted wash, no halo.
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
    painter.rect_filled(hero, radius, palette.card());
    painter.rect_stroke(hero, radius, Stroke::new(1.0, with_alpha(tone, 78)), StrokeKind::Inside);
    let rule = Rect::from_min_size(Pos2::new(hero.left(), hero.top() + 16.0), Vec2::new(3.0, hero.height() - 32.0));
    painter.rect_filled(rule, 2u8, tone);
    let center = Pos2::new(hero.left() + 40.0, hero.center().y);
    draw_icon(&painter, Rect::from_center_size(center, Vec2::splat(30.0)), icon, tone);
    let text_x = hero.left() + 78.0;

    let mut badge_left = f32::INFINITY;
    if let Some((label, color)) = badge {
        let g = painter.layout_no_wrap(label.into(), semibold(9.5), color);
        let pill_w = g.size().x + 16.0;
        let pill = Rect::from_min_size(
            Pos2::new(hero.right() - 12.0 - pill_w, hero.top() + 11.0),
            Vec2::new(pill_w, 19.0),
        );
        painter.rect_filled(pill, 5u8, with_alpha(color, if palette.dark { 26 } else { 22 }));
        painter.rect_stroke(pill, 5u8, Stroke::new(1.0, with_alpha(color, 105)), StrokeKind::Inside);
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
/// The message wraps instead of being clipped.
pub fn message_banner(ui: &mut Ui, palette: &Palette, message: Option<&(String, bool)>) {
    let Some((text, is_error)) = message else {
        return;
    };
    let tone = if *is_error { palette.danger } else { palette.success };
    let width = ui.available_width();
    let text_w = (width - 26.0).max(60.0);
    let mut job = egui::text::LayoutJob::simple(text.clone(), font(11.5), palette.text, text_w);
    job.wrap.max_width = text_w;
    let galley = ui.painter().layout_job(job);
    let height = (galley.size().y + 18.0).max(34.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8u8, palette.card());
    painter.rect_stroke(rect, 8u8, Stroke::new(1.0, with_alpha(tone, 110)), StrokeKind::Inside);
    painter.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 7.0), Vec2::new(2.5, height - 14.0)), 1u8, tone);
    painter.galley(Pos2::new(rect.left() + 13.0, rect.top() + 9.0), galley, palette.text);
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

/// Muted multi-line explanatory footnote. Each line wraps to the panel width
/// so no sentence is ever cut mid-word.
pub fn note_block(ui: &mut Ui, palette: &Palette, lines: &[&str]) {
    let width = ui.available_width();
    let galleys: Vec<_> = lines
        .iter()
        .map(|line| {
            let mut job = egui::text::LayoutJob::simple(line.to_string(), font(10.6), palette.text_muted, width);
            job.wrap.max_width = width;
            ui.painter().layout_job(job)
        })
        .collect();
    let line_gap = 4.0;
    let height: f32 = galleys.iter().map(|g| g.size().y + line_gap).sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    let mut y = rect.top() + 6.0;
    for galley in galleys {
        let h = galley.size().y;
        painter.galley(Pos2::new(rect.left(), y), galley, palette.text_muted);
        y += h + line_gap;
    }
}
