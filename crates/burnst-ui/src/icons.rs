//! Crisp vector icons drawn directly with the egui painter.
//!
//! Drawing them ourselves keeps Burn.st independent from icon fonts and
//! guarantees the same visual weight across every theme and platform.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Back,
    Forward,
    Reload,
    Stop,
    Close,
    Plus,
    Shield,
    Extensions,
    Settings,
    Search,
    Lock,
    Globe,
    Star,
    StarFilled,
    Check,
    ChevronDown,
    Clock,
    Bolt,
    Folder,
    Play,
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

/// Draw `icon` centred inside `rect` with the given colour.
pub fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let sq = rect.width().min(rect.height());
    // Work in a square centred in `rect` so non-square rects never distort icons.
    let center = rect.center();
    let r = sq * 0.36;
    let c = center;
    let sw = (sq * 0.075).clamp(1.25, 2.1);
    let stroke = Stroke::new(sw, color);
    let thin = Stroke::new((sw * 0.9).max(1.0), color);

    match icon {
        Icon::Back => {
            polyline(painter, vec![p(c.x, c.y, r, 0.42, -0.82), p(c.x, c.y, r, -0.42, 0.0), p(c.x, c.y, r, 0.42, 0.82)], stroke);
        }
        Icon::Forward => {
            polyline(painter, vec![p(c.x, c.y, r, -0.42, -0.82), p(c.x, c.y, r, 0.42, 0.0), p(c.x, c.y, r, -0.42, 0.82)], stroke);
        }
        Icon::Reload => {
            let mut points = Vec::new();
            let start = -40f32.to_radians();
            let end = 250f32.to_radians();
            let steps = 22;
            for i in 0..=steps {
                let a = start + (end - start) * (i as f32 / steps as f32);
                points.push(Pos2::new(c.x + a.cos() * r * 0.86, c.y + a.sin() * r * 0.86));
            }
            let tip = *points.last().unwrap();
            let tangent = Vec2::new(-end.sin(), end.cos()).normalized();
            let normal = Vec2::new(tangent.y, -tangent.x);
            let back = tip - tangent * (r * 0.62);
            line(painter, tip, back + normal * (r * 0.42), stroke);
            line(painter, tip, back - normal * (r * 0.42), stroke);
            polyline(painter, points, stroke);
        }
        Icon::Stop => {
            line(painter, p(c.x, c.y, r, -0.62, -0.62), p(c.x, c.y, r, 0.62, 0.62), stroke);
            line(painter, p(c.x, c.y, r, 0.62, -0.62), p(c.x, c.y, r, -0.62, 0.62), stroke);
        }
        Icon::Close => {
            line(painter, p(c.x, c.y, r, -0.56, -0.56), p(c.x, c.y, r, 0.56, 0.56), stroke);
            line(painter, p(c.x, c.y, r, 0.56, -0.56), p(c.x, c.y, r, -0.56, 0.56), stroke);
        }
        Icon::Plus => {
            line(painter, p(c.x, c.y, r, -0.68, 0.0), p(c.x, c.y, r, 0.68, 0.0), stroke);
            line(painter, p(c.x, c.y, r, 0.0, -0.68), p(c.x, c.y, r, 0.0, 0.68), stroke);
        }
        Icon::Shield => {
            closed(painter, shield_points(c, r), stroke);
        }
        Icon::Extensions => {
            let s = r * 0.95;
            let gap = r * 0.22;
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
                    painter.rect_filled(cell, 3u8, color);
                } else {
                    painter.rect_stroke(cell, 3u8, thin, egui::StrokeKind::Inside);
                }
            }
        }
        Icon::Settings => {
            let xs = [-0.42, 0.36, -0.08];
            for (i, y) in [-0.68f32, 0.0, 0.68].into_iter().enumerate() {
                line(painter, p(c.x, c.y, r, -0.86, y), p(c.x, c.y, r, 0.86, y), thin);
                let knob = p(c.x, c.y, r, xs[i], y);
                painter.circle_filled(knob, sw * 1.65, color);
                let inner = if i == 1 { color } else { Color32::TRANSPARENT };
                let _ = inner;
            }
        }
        Icon::Search => {
            let center = Pos2::new(c.x - r * 0.1, c.y - r * 0.1);
            painter.circle_stroke(center, r * 0.62, stroke);
            let from = Pos2::new(center.x + r * 0.44, center.y + r * 0.44);
            let to = Pos2::new(center.x + r * 1.12, center.y + r * 1.12);
            line(painter, from, to, stroke);
        }
        Icon::Lock => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.3), Vec2::new(r * 1.28, r * 0.96));
            painter.rect_stroke(body, 3u8, stroke, egui::StrokeKind::Inside);
            let arc_c = Pos2::new(c.x, c.y - r * 0.2);
            let mut pts = Vec::new();
            for i in 0..=16 {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 16.0);
                pts.push(Pos2::new(arc_c.x + a.cos() * r * 0.42, arc_c.y + a.sin() * r * 0.5));
            }
            polyline(painter, pts, thin);
            line(painter, Pos2::new(c.x - r * 0.42, c.y - r * 0.2), Pos2::new(c.x - r * 0.42, c.y + r * 0.02), thin);
            line(painter, Pos2::new(c.x + r * 0.42, c.y - r * 0.2), Pos2::new(c.x + r * 0.42, c.y + r * 0.02), thin);
        }
        Icon::Globe => {
            painter.circle_stroke(c, r * 0.92, thin);
            line(painter, Pos2::new(c.x - r * 0.92, c.y), Pos2::new(c.x + r * 0.92, c.y), thin);
            for (rx, ry, span) in [(r * 0.46, r * 0.92, std::f32::consts::TAU), (r * 0.92, r * 0.44, std::f32::consts::TAU)] {
                let mut pts = Vec::new();
                for i in 0..=28 {
                    let a = span * (i as f32 / 28.0);
                    pts.push(Pos2::new(c.x + a.cos() * rx, c.y + a.sin() * ry));
                }
                polyline(painter, pts, Stroke::new(sw * 0.75, color));
            }
        }
        Icon::Star | Icon::StarFilled => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let radius = if i % 2 == 0 { r * 1.02 } else { r * 0.46 };
                pts.push(Pos2::new(c.x + a.cos() * radius, c.y + a.sin() * radius));
            }
            if icon == Icon::StarFilled {
                painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            } else {
                let mut outline = pts.clone();
                if let Some(first) = pts.first().copied() {
                    outline.push(first);
                }
                polyline(painter, outline, thin);
            }
        }
        Icon::Check => {
            polyline(painter, vec![p(c.x, c.y, r, -0.62, 0.02), p(c.x, c.y, r, -0.12, 0.52), p(c.x, c.y, r, 0.72, -0.52)], stroke);
        }
        Icon::ChevronDown => {
            polyline(painter, vec![p(c.x, c.y, r, -0.52, -0.26), p(c.x, c.y, r, 0.0, 0.3), p(c.x, c.y, r, 0.52, -0.26)], stroke);
        }
        Icon::Clock => {
            painter.circle_stroke(c, r * 0.86, thin);
            polyline(painter, vec![Pos2::new(c.x, c.y - r * 0.46), Pos2::new(c.x, c.y), Pos2::new(c.x + r * 0.34, c.y + r * 0.22)], thin);
        }
        Icon::Bolt => {
            painter.add(Shape::convex_polygon(
                vec![p(c.x, c.y, r, 0.22, -0.95), p(c.x, c.y, r, -0.5, 0.08), p(c.x, c.y, r, -0.02, 0.08), p(c.x, c.y, r, -0.22, 0.95), p(c.x, c.y, r, 0.5, -0.12), p(c.x, c.y, r, 0.02, -0.12)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Folder => {
            let mut pts = vec![
                p(c.x, c.y, r, -0.84, -0.56),
                p(c.x, c.y, r, -0.2, -0.56),
                p(c.x, c.y, r, -0.02, -0.3),
                p(c.x, c.y, r, 0.84, -0.3),
                p(c.x, c.y, r, 0.84, 0.64),
                p(c.x, c.y, r, -0.84, 0.64),
            ];
            if let Some(first) = pts.first().copied() {
                pts.push(first);
            }
            polyline(painter, pts, thin);
        }
        Icon::Play => {
            let pts = vec![p(c.x, c.y, r, -0.42, -0.62), p(c.x, c.y, r, 0.66, 0.0), p(c.x, c.y, r, -0.42, 0.62)];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
    }
}

fn shield_points(c: Pos2, r: f32) -> Vec<Pos2> {
    [
        (0.0, -0.96),
        (0.82, -0.68),
        (0.82, 0.02),
        (0.7, 0.46),
        (0.38, 0.8),
        (0.0, 0.98),
        (-0.38, 0.8),
        (-0.7, 0.46),
        (-0.82, 0.02),
        (-0.82, -0.68),
    ]
    .into_iter()
    .map(|(x, y)| p(c.x, c.y, r, x, y))
    .collect()
}
