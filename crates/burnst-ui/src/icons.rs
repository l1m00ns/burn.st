//! Crisp vector icons and brand mark drawn directly with the egui painter.
//!
//! Drawing them ourselves keeps Burn.st independent from icon fonts and
//! guarantees sharp rendering across every DPI, theme and platform.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

use crate::color::{with_alpha, Palette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Back,
    Forward,
    Reload,
    Stop,
    Close,
    Plus,
    Minimize,
    Maximize,
    Restore,
    Shield,
    ShieldCheck,
    Security,
    Vault,
    Tor,
    Bookmarks,
    Appearance,
    Extensions,
    Settings,
    Search,
    Lock,
    Unlock,
    Globe,
    Star,
    StarFilled,
    Check,
    ChevronDown,
    Clock,
    Bolt,
    Folder,
    Play,
    Spark,
}

fn p(cx: f32, cy: f32, r: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(cx + x * r, cy + y * r)
}

fn line(painter: &Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    painter.line_segment([a, b], stroke);
}

fn polyline(painter: &Painter, points: Vec<Pos2>, stroke: Stroke) {
    painter.add(Shape::line(points, stroke));
}

fn closed(painter: &Painter, mut points: Vec<Pos2>, stroke: Stroke) {
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    painter.add(Shape::line(points, stroke));
}

/// Draw the Burn.st emblem: a solid ember tile with a cut-out lowercase `b`.
/// Flat, high-contrast, legible down to 16 px — no glow, no gradient, no sparkle.
pub fn draw_brand_mark(painter: &Painter, rect: Rect, palette: &Palette) {
    let s = rect.width().min(rect.height());
    let sq = Rect::from_center_size(rect.center(), Vec2::splat(s));
    let radius = (s * 0.255).round().clamp(3.0, 13.0) as u8;
    let ink = palette.accent_text;

    painter.rect_filled(sq, radius, palette.accent);

    // Geometric lowercase 'b': capsule stem + counter-punched bowl.
    let cx = sq.left() + s * 0.355;
    let stem_top = sq.top() + s * 0.225;
    let stem_bot = sq.top() + s * 0.760;
    let stem_w = (s * 0.150).max(1.8);
    let stem_r = stem_w * 0.5;
    let stem_rect = Rect::from_min_max(
        Pos2::new(cx - stem_r, stem_top),
        Pos2::new(cx + stem_r, stem_bot),
    );
    let bowl_c = Pos2::new(sq.left() + s * 0.530, sq.top() + s * 0.610);
    let bowl_r = s * 0.238;
    let hole_r = s * 0.104;

    painter.rect_filled(stem_rect, stem_r.round() as u8, ink);
    painter.circle_filled(bowl_c, bowl_r, ink);
    // Bridge between the vertical stem and the bowl.
    let bridge = Rect::from_min_max(
        Pos2::new(cx - stem_r, sq.top() + s * 0.585),
        Pos2::new(bowl_c.x, bowl_c.y + bowl_r - s * 0.004),
    );
    painter.rect_filled(bridge, 0u8, ink);
    // Counter cut back to the ember tile (shifted right, like a real 'b').
    painter.circle_filled(bowl_c + Vec2::new(s * 0.012, 0.0), hole_r, palette.accent);
}

fn draw_four_point_spark(painter: &Painter, c: Pos2, r: f32, color: Color32) {
    let inner = r * 0.30;
    let pts = vec![
        Pos2::new(c.x, c.y - r),
        Pos2::new(c.x + inner, c.y - inner),
        Pos2::new(c.x + r, c.y),
        Pos2::new(c.x + inner, c.y + inner),
        Pos2::new(c.x, c.y + r),
        Pos2::new(c.x - inner, c.y + inner),
        Pos2::new(c.x - r, c.y),
        Pos2::new(c.x - inner, c.y - inner),
    ];
    // Split into 4 triangles around center so concavity renders cleanly without convex hull fill bug.
    for i in 0..8 {
        let next = (i + 1) % 8;
        painter.add(Shape::convex_polygon(vec![c, pts[i], pts[next]], color, Stroke::NONE));
    }
}

/// Draw `icon` centred inside `rect` with the given colour.
pub fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let sq = rect.width().min(rect.height());
    let c = rect.center();
    let r = sq * 0.37;
    let sw = (sq * 0.082).clamp(1.2, 2.0);
    let stroke = Stroke::new(sw, color);
    let thin = Stroke::new((sw * 0.88).max(1.0), color);

    match icon {
        Icon::Back => {
            polyline(
                painter,
                vec![p(c.x, c.y, r, 0.36, -0.76), p(c.x, c.y, r, -0.38, 0.0), p(c.x, c.y, r, 0.36, 0.76)],
                stroke,
            );
        }
        Icon::Forward => {
            polyline(
                painter,
                vec![p(c.x, c.y, r, -0.36, -0.76), p(c.x, c.y, r, 0.38, 0.0), p(c.x, c.y, r, -0.36, 0.76)],
                stroke,
            );
        }
        Icon::Reload => {
            let mut points = Vec::with_capacity(23);
            let start = -42f32.to_radians();
            let end = 248f32.to_radians();
            let steps = 22;
            for i in 0..=steps {
                let a = start + (end - start) * (i as f32 / steps as f32);
                points.push(Pos2::new(c.x + a.cos() * r * 0.84, c.y + a.sin() * r * 0.84));
            }
            let tip = *points.last().unwrap();
            let tangent = Vec2::new(-end.sin(), end.cos()).normalized();
            let normal = Vec2::new(tangent.y, -tangent.x);
            let back = tip - tangent * (r * 0.56);
            line(painter, tip, back + normal * (r * 0.38), stroke);
            line(painter, tip, back - normal * (r * 0.38), stroke);
            polyline(painter, points, stroke);
        }
        Icon::Stop | Icon::Close => {
            let e = if icon == Icon::Close { 0.54 } else { 0.58 };
            line(painter, p(c.x, c.y, r, -e, -e), p(c.x, c.y, r, e, e), stroke);
            line(painter, p(c.x, c.y, r, e, -e), p(c.x, c.y, r, -e, e), stroke);
        }
        Icon::Plus => {
            line(painter, p(c.x, c.y, r, -0.66, 0.0), p(c.x, c.y, r, 0.66, 0.0), stroke);
            line(painter, p(c.x, c.y, r, 0.0, -0.66), p(c.x, c.y, r, 0.0, 0.66), stroke);
        }
        Icon::Minimize => {
            let y = c.y.round();
            line(painter, Pos2::new(c.x - r * 0.72, y), Pos2::new(c.x + r * 0.72, y), Stroke::new(1.2, color));
        }
        Icon::Maximize => {
            let box_rect = Rect::from_center_size(c, Vec2::splat((r * 1.48).round()));
            painter.rect_stroke(box_rect, 1.5, Stroke::new(1.2, color), StrokeKind::Inside);
        }
        Icon::Restore => {
            let s = (r * 1.18).round();
            let front = Rect::from_center_size(c + Vec2::new(-r * 0.14, r * 0.16), Vec2::splat(s));
            let back_off = Vec2::new(r * 0.32, -r * 0.32);
            let back_tl = front.min + back_off;
            let back_tr = Pos2::new(front.right() + back_off.x, back_tl.y);
            let back_br = Pos2::new(back_tr.x, front.bottom() + back_off.y);
            let st = Stroke::new(1.15, color);
            polyline(
                painter,
                vec![
                    Pos2::new(back_tl.x, front.top()),
                    back_tl,
                    back_tr,
                    back_br,
                    Pos2::new(front.right(), back_br.y),
                ],
                st,
            );
            painter.rect_stroke(front, 1.0, st, StrokeKind::Inside);
        }
        Icon::Shield => {
            closed(painter, shield_points(c, r), stroke);
        }
        Icon::ShieldCheck => {
            let pts = shield_points(c, r);
            painter.add(Shape::convex_polygon(pts.clone(), with_alpha(color, 34), Stroke::NONE));
            closed(painter, pts, stroke);
            polyline(
                painter,
                vec![
                    p(c.x, c.y, r, -0.34, 0.04),
                    p(c.x, c.y, r, -0.06, 0.32),
                    p(c.x, c.y, r, 0.38, -0.22),
                ],
                Stroke::new((sw * 0.92).max(1.15), color),
            );
        }
        Icon::Security => {
            closed(painter, shield_points(c, r), thin);
            painter.circle_filled(p(c.x, c.y, r, 0.0, -0.08), r * 0.19, color);
            line(painter, p(c.x, c.y, r, 0.0, 0.08), p(c.x, c.y, r, 0.0, 0.38), thin);
        }
        Icon::Vault => {
            let head = p(c.x, c.y, r, -0.28, -0.18);
            painter.circle_stroke(head, r * 0.42, thin);
            line(painter, p(c.x, c.y, r, 0.04, 0.10), p(c.x, c.y, r, 0.72, 0.72), thin);
            line(painter, p(c.x, c.y, r, 0.46, 0.46), p(c.x, c.y, r, 0.66, 0.26), thin);
            line(painter, p(c.x, c.y, r, 0.64, 0.64), p(c.x, c.y, r, 0.84, 0.44), thin);
        }
        Icon::Tor => {
            painter.circle_stroke(c, r * 0.88, thin);
            painter.circle_stroke(c, r * 0.52, thin);
            painter.circle_filled(c, r * 0.20, color);
        }
        Icon::Bookmarks => {
            let pts = vec![
                p(c.x, c.y, r, -0.56, -0.82),
                p(c.x, c.y, r, 0.56, -0.82),
                p(c.x, c.y, r, 0.56, 0.84),
                p(c.x, c.y, r, 0.0, 0.38),
                p(c.x, c.y, r, -0.56, 0.84),
            ];
            closed(painter, pts, thin);
        }
        Icon::Appearance => {
            painter.circle_stroke(c, r * 0.86, thin);
            painter.circle_filled(p(c.x, c.y, r, -0.32, -0.22), r * 0.15, color);
            painter.circle_filled(p(c.x, c.y, r, 0.12, -0.40), r * 0.15, color);
            painter.circle_filled(p(c.x, c.y, r, 0.38, -0.02), r * 0.15, color);
            painter.circle_filled(p(c.x, c.y, r, 0.08, 0.42), r * 0.20, color);
        }
        Icon::Extensions => {
            let s = r * 0.96;
            let gap = r * 0.24;
            let half = (s - gap) * 0.5;
            let cells = [
                (-half - gap * 0.5, -half - gap * 0.5, false),
                (half + gap * 0.5, -half - gap * 0.5, true),
                (-half - gap * 0.5, half + gap * 0.5, true),
                (half + gap * 0.5, half + gap * 0.5, false),
            ];
            for (dx, dy, filled) in cells {
                let cell = Rect::from_center_size(Pos2::new(c.x + dx, c.y + dy), Vec2::splat(half * 2.0));
                if filled {
                    painter.rect_filled(cell, 2.5, color);
                } else {
                    painter.rect_stroke(cell, 2.5, thin, StrokeKind::Inside);
                }
            }
        }
        Icon::Settings => {
            let xs = [-0.40, 0.36, -0.06];
            for (i, y) in [-0.66f32, 0.0, 0.66].into_iter().enumerate() {
                line(painter, p(c.x, c.y, r, -0.84, y), p(c.x, c.y, r, 0.84, y), thin);
                let knob = p(c.x, c.y, r, xs[i], y);
                painter.circle_filled(knob, (sw * 1.55).max(2.0), color);
            }
        }
        Icon::Search => {
            let center = Pos2::new(c.x - r * 0.12, c.y - r * 0.12);
            painter.circle_stroke(center, r * 0.60, stroke);
            let from = Pos2::new(center.x + r * 0.42, center.y + r * 0.42);
            let to = Pos2::new(center.x + r * 1.06, center.y + r * 1.06);
            line(painter, from, to, stroke);
        }
        Icon::Lock | Icon::Unlock => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.28), Vec2::new(r * 1.24, r * 0.92));
            painter.rect_filled(body, 2.5, with_alpha(color, 34));
            painter.rect_stroke(body, 2.5, thin, StrokeKind::Inside);
            let arc_shift = if icon == Icon::Unlock { r * 0.14 } else { 0.0 };
            let arc_c = Pos2::new(c.x + arc_shift, c.y - r * 0.22);
            let mut pts = Vec::with_capacity(17);
            for i in 0..=16 {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 16.0);
                pts.push(Pos2::new(arc_c.x + a.cos() * r * 0.40, arc_c.y + a.sin() * r * 0.48));
            }
            polyline(painter, pts, thin);
            if icon == Icon::Lock {
                line(painter, Pos2::new(c.x - r * 0.40, c.y - r * 0.22), Pos2::new(c.x - r * 0.40, c.y - r * 0.08), thin);
            }
            line(painter, Pos2::new(c.x + r * 0.40 + arc_shift, c.y - r * 0.22), Pos2::new(c.x + r * 0.40 + arc_shift, c.y - r * 0.08), thin);
        }
        Icon::Globe => {
            painter.circle_stroke(c, r * 0.88, thin);
            line(painter, Pos2::new(c.x - r * 0.88, c.y), Pos2::new(c.x + r * 0.88, c.y), thin);
            let mut pts = Vec::with_capacity(25);
            for i in 0..=24 {
                let a = std::f32::consts::TAU * (i as f32 / 24.0);
                pts.push(Pos2::new(c.x + a.cos() * r * 0.44, c.y + a.sin() * r * 0.88));
            }
            polyline(painter, pts, Stroke::new(sw * 0.72, color));
        }
        Icon::Star | Icon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let radius = if i % 2 == 0 { r * 0.98 } else { r * 0.44 };
                pts.push(Pos2::new(c.x + a.cos() * radius, c.y + a.sin() * radius));
            }
            if icon == Icon::StarFilled {
                for i in 0..10 {
                    let next = (i + 1) % 10;
                    painter.add(Shape::convex_polygon(vec![c, pts[i], pts[next]], color, Stroke::NONE));
                }
            } else {
                closed(painter, pts, thin);
            }
        }
        Icon::Check => {
            polyline(
                painter,
                vec![p(c.x, c.y, r, -0.60, 0.04), p(c.x, c.y, r, -0.10, 0.52), p(c.x, c.y, r, 0.70, -0.48)],
                stroke,
            );
        }
        Icon::ChevronDown => {
            polyline(
                painter,
                vec![p(c.x, c.y, r, -0.50, -0.24), p(c.x, c.y, r, 0.0, 0.28), p(c.x, c.y, r, 0.50, -0.24)],
                stroke,
            );
        }
        Icon::Clock => {
            painter.circle_stroke(c, r * 0.86, thin);
            polyline(
                painter,
                vec![Pos2::new(c.x, c.y - r * 0.46), Pos2::new(c.x, c.y), Pos2::new(c.x + r * 0.34, c.y + r * 0.22)],
                thin,
            );
        }
        Icon::Bolt => {
            let pts = vec![
                p(c.x, c.y, r, 0.22, -0.92),
                p(c.x, c.y, r, -0.48, 0.08),
                p(c.x, c.y, r, -0.02, 0.08),
                p(c.x, c.y, r, -0.22, 0.92),
                p(c.x, c.y, r, 0.48, -0.10),
                p(c.x, c.y, r, 0.02, -0.10),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Folder => {
            let pts = vec![
                p(c.x, c.y, r, -0.82, -0.56),
                p(c.x, c.y, r, -0.20, -0.56),
                p(c.x, c.y, r, -0.02, -0.30),
                p(c.x, c.y, r, 0.82, -0.30),
                p(c.x, c.y, r, 0.82, 0.62),
                p(c.x, c.y, r, -0.82, 0.62),
            ];
            closed(painter, pts, thin);
        }
        Icon::Play => {
            let pts = vec![p(c.x, c.y, r, -0.40, -0.60), p(c.x, c.y, r, 0.64, 0.0), p(c.x, c.y, r, -0.40, 0.60)];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Spark => {
            draw_four_point_spark(painter, c, r * 0.95, color);
        }
    }
}

fn shield_points(c: Pos2, r: f32) -> Vec<Pos2> {
    [
        (0.0, -0.94),
        (0.80, -0.66),
        (0.80, 0.02),
        (0.66, 0.44),
        (0.36, 0.78),
        (0.0, 0.96),
        (-0.36, 0.78),
        (-0.66, 0.44),
        (-0.80, 0.02),
        (-0.80, -0.66),
    ]
    .into_iter()
    .map(|(x, y)| p(c.x, c.y, r, x, y))
    .collect()
}
