use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke};

/// Custom geometric vector icons drawn with `egui::Painter` so the interface looks
/// crisp at every DPI without copying any third-party icon assets.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Logo,
    Home,
    Import,
    Export,
    Cube,
    Slice,
    Move,
    Rotate,
    Scale,
    Center,
    Arrange,
    Support,
    Shield,
    Undo,
    Redo,
    Search,
    SunMoon,
    Play,
    Pause,
    Grid,
    Wireframe,
    FitView,
    Eye,
    Trash,
    Plus,
    ChevronDown,
    ChevronRight,
    Layers,
    Thermometer,
    Printer,
    WinMin,
    WinMax,
    WinRestore,
    WinClose,
    AutoOrient,
    SidebarLeft,
    SidebarRight,
    Duplicate,
    Reset,
    Ruler,
    Help,
    StarFilled,
    StarOutline,
    Settings,
}

pub fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let st = Stroke::new((rect.width() * 0.10).clamp(1.2, 2.0), color);

    match icon {
        Icon::Logo => {
            // Isometric layered prism emblem (FerriSlicer mark)
            let top = pos2(c.x, c.y - r);
            let left = pos2(c.x - r * 0.88, c.y - r * 0.35);
            let right = pos2(c.x + r * 0.88, c.y - r * 0.35);
            let mid = pos2(c.x, c.y + r * 0.2);
            let bot = pos2(c.x, c.y + r);
            let bl = pos2(c.x - r * 0.88, c.y + r * 0.45);
            let br = pos2(c.x + r * 0.88, c.y + r * 0.45);

            // Outer isometric hex
            painter.add(egui::Shape::convex_polygon(
                vec![top, right, mid, left],
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 190),
                Stroke::NONE,
            ));
            painter.line_segment([left, bl], st);
            painter.line_segment([right, br], st);
            painter.line_segment([bl, bot], st);
            painter.line_segment([br, bot], st);
            painter.line_segment([mid, bot], st);
            // Horizontal slice lines across lower half
            let s_l = pos2(c.x - r * 0.88, c.y + r * 0.08);
            let s_m = pos2(c.x, c.y + r * 0.58);
            let s_r = pos2(c.x + r * 0.88, c.y + r * 0.08);
            painter.line_segment([s_l, s_m], Stroke::new(1.3_f32, color));
            painter.line_segment([s_m, s_r], Stroke::new(1.3_f32, color));
        }
        Icon::Home => {
            let peak = pos2(c.x, c.y - r * 0.9);
            let rl = pos2(c.x - r * 0.92, c.y - r * 0.05);
            let rr = pos2(c.x + r * 0.92, c.y - r * 0.05);
            let wl = pos2(c.x - r * 0.65, c.y - r * 0.12);
            let wr = pos2(c.x + r * 0.65, c.y - r * 0.12);
            let bl = pos2(c.x - r * 0.65, c.y + r * 0.85);
            let br = pos2(c.x + r * 0.65, c.y + r * 0.85);
            painter.line_segment([rl, peak], st);
            painter.line_segment([peak, rr], st);
            painter.line_segment([wl, bl], st);
            painter.line_segment([wr, br], st);
            painter.line_segment([bl, br], st);
            // Doorway
            painter.rect_stroke(
                Rect::from_min_max(pos2(c.x - r * 0.22, c.y + r * 0.22), pos2(c.x + r * 0.22, c.y + r * 0.85)),
                0.5,
                st,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Import => {
            // Folder/tray with downward arrow
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r * 0.3)], st);
            painter.line_segment([pos2(c.x - r * 0.45, c.y - r * 0.1), pos2(c.x, c.y + r * 0.35)], st);
            painter.line_segment([pos2(c.x + r * 0.45, c.y - r * 0.1), pos2(c.x, c.y + r * 0.35)], st);
            let tray = [
                pos2(c.x - r * 0.85, c.y + r * 0.35),
                pos2(c.x - r * 0.85, c.y + r * 0.85),
                pos2(c.x + r * 0.85, c.y + r * 0.85),
                pos2(c.x + r * 0.85, c.y + r * 0.35),
            ];
            for w in tray.windows(2) {
                painter.line_segment([w[0], w[1]], st);
            }
        }
        Icon::Export => {
            painter.line_segment([pos2(c.x, c.y + r * 0.3), pos2(c.x, c.y - r)], st);
            painter.line_segment([pos2(c.x - r * 0.45, c.y - r * 0.55), pos2(c.x, c.y - r)], st);
            painter.line_segment([pos2(c.x + r * 0.45, c.y - r * 0.55), pos2(c.x, c.y - r)], st);
            let tray = [
                pos2(c.x - r * 0.85, c.y + r * 0.35),
                pos2(c.x - r * 0.85, c.y + r * 0.85),
                pos2(c.x + r * 0.85, c.y + r * 0.85),
                pos2(c.x + r * 0.85, c.y + r * 0.35),
            ];
            for w in tray.windows(2) {
                painter.line_segment([w[0], w[1]], st);
            }
        }
        Icon::Cube => {
            let top = pos2(c.x, c.y - r);
            let tl = pos2(c.x - r * 0.85, c.y - r * 0.42);
            let tr = pos2(c.x + r * 0.85, c.y - r * 0.42);
            let mid = pos2(c.x, c.y + r * 0.12);
            let bl = pos2(c.x - r * 0.85, c.y + r * 0.45);
            let br = pos2(c.x + r * 0.85, c.y + r * 0.45);
            let bot = pos2(c.x, c.y + r);
            for (a, b) in [
                (top, tr),
                (tr, br),
                (br, bot),
                (bot, bl),
                (bl, tl),
                (tl, top),
                (tl, mid),
                (tr, mid),
                (mid, bot),
            ] {
                painter.line_segment([a, b], st);
            }
        }
        Icon::Slice | Icon::Layers => {
            for dy in [-r * 0.55, 0.0, r * 0.55] {
                let p0 = pos2(c.x, c.y + dy - r * 0.35);
                let p1 = pos2(c.x + r * 0.9, c.y + dy);
                let p2 = pos2(c.x, c.y + dy + r * 0.35);
                let p3 = pos2(c.x - r * 0.9, c.y + dy);
                painter.line_segment([p0, p1], st);
                painter.line_segment([p1, p2], st);
                painter.line_segment([p2, p3], st);
                painter.line_segment([p3, p0], st);
            }
        }
        Icon::Move => {
            painter.line_segment([pos2(c.x - r, c.y), pos2(c.x + r, c.y)], st);
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r)], st);
            let d = r * 0.32;
            for (tip, a, b) in [
                (pos2(c.x, c.y - r), vec2(-d, d), vec2(d, d)),
                (pos2(c.x, c.y + r), vec2(-d, -d), vec2(d, -d)),
                (pos2(c.x - r, c.y), vec2(d, -d), vec2(d, d)),
                (pos2(c.x + r, c.y), vec2(-d, -d), vec2(-d, d)),
            ] {
                painter.line_segment([tip, tip + a], st);
                painter.line_segment([tip, tip + b], st);
            }
        }
        Icon::Rotate => {
            let steps = 14;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let a = -0.6 + (i as f32 / steps as f32) * 4.9;
                pts.push(pos2(c.x + r * 0.8 * a.cos(), c.y + r * 0.8 * a.sin()));
            }
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], st);
            }
            if let Some(&tip) = pts.last() {
                painter.line_segment([tip, tip + vec2(r * 0.38, -r * 0.1)], st);
                painter.line_segment([tip, tip + vec2(r * 0.05, -r * 0.42)], st);
            }
        }
        Icon::Scale => {
            let box_r = Rect::from_center_size(c + vec2(-r * 0.2, r * 0.2), vec2(r * 1.1, r * 1.1));
            painter.rect_stroke(box_r, 1.0, st, egui::StrokeKind::Inside);
            let tip = pos2(c.x + r * 0.9, c.y - r * 0.9);
            painter.line_segment([c, tip], st);
            painter.line_segment([tip, tip + vec2(-r * 0.45, 0.0)], st);
            painter.line_segment([tip, tip + vec2(0.0, r * 0.45)], st);
        }
        Icon::Center => {
            painter.circle_stroke(c, r * 0.55, st);
            painter.line_segment([pos2(c.x - r, c.y), pos2(c.x - r * 0.3, c.y)], st);
            painter.line_segment([pos2(c.x + r * 0.3, c.y), pos2(c.x + r, c.y)], st);
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y - r * 0.3)], st);
            painter.line_segment([pos2(c.x, c.y + r * 0.3), pos2(c.x, c.y + r)], st);
        }
        Icon::Arrange => {
            let s = r * 0.72;
            let o = r * 0.46;
            for (dx, dy) in [(-o, -o), (o, -o), (-o, o), (o, o)] {
                painter.rect_stroke(
                    Rect::from_center_size(c + vec2(dx, dy), vec2(s, s)),
                    1.0,
                    st,
                    egui::StrokeKind::Inside,
                );
            }
        }
        Icon::Support => {
            // Overhang beam supported by twin pillars
            painter.line_segment([pos2(c.x - r, c.y - r * 0.55), pos2(c.x + r, c.y - r * 0.55)], st);
            painter.line_segment([pos2(c.x - r * 0.5, c.y - r * 0.55), pos2(c.x - r * 0.5, c.y + r * 0.8)], st);
            painter.line_segment([pos2(c.x + r * 0.5, c.y - r * 0.55), pos2(c.x + r * 0.5, c.y + r * 0.8)], st);
            painter.line_segment([pos2(c.x - r * 0.5, c.y + r * 0.1), pos2(c.x + r * 0.5, c.y - r * 0.25)], st);
            painter.line_segment([pos2(c.x - r * 0.85, c.y + r * 0.8), pos2(c.x + r * 0.85, c.y + r * 0.8)], st);
        }
        Icon::Shield => {
            let pts = [
                pos2(c.x, c.y - r * 0.95),
                pos2(c.x + r * 0.8, c.y - r * 0.55),
                pos2(c.x + r * 0.65, c.y + r * 0.35),
                pos2(c.x, c.y + r * 0.95),
                pos2(c.x - r * 0.65, c.y + r * 0.35),
                pos2(c.x - r * 0.8, c.y - r * 0.55),
            ];
            for i in 0..pts.len() {
                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], st);
            }
            // Checkmark inside
            painter.line_segment([pos2(c.x - r * 0.3, c.y + r * 0.02), pos2(c.x - r * 0.05, c.y + r * 0.3)], st);
            painter.line_segment([pos2(c.x - r * 0.05, c.y + r * 0.3), pos2(c.x + r * 0.36, c.y - r * 0.25)], st);
        }
        Icon::Undo => {
            painter.line_segment([pos2(c.x - r * 0.8, c.y - r * 0.15), pos2(c.x + r * 0.55, c.y - r * 0.15)], st);
            painter.line_segment([pos2(c.x + r * 0.55, c.y - r * 0.15), pos2(c.x + r * 0.55, c.y + r * 0.55)], st);
            painter.line_segment([pos2(c.x - r * 0.8, c.y - r * 0.15), pos2(c.x - r * 0.35, c.y - r * 0.55)], st);
            painter.line_segment([pos2(c.x - r * 0.8, c.y - r * 0.15), pos2(c.x - r * 0.35, c.y + r * 0.25)], st);
        }
        Icon::Redo => {
            painter.line_segment([pos2(c.x + r * 0.8, c.y - r * 0.15), pos2(c.x - r * 0.55, c.y - r * 0.15)], st);
            painter.line_segment([pos2(c.x - r * 0.55, c.y - r * 0.15), pos2(c.x - r * 0.55, c.y + r * 0.55)], st);
            painter.line_segment([pos2(c.x + r * 0.8, c.y - r * 0.15), pos2(c.x + r * 0.35, c.y - r * 0.55)], st);
            painter.line_segment([pos2(c.x + r * 0.8, c.y - r * 0.15), pos2(c.x + r * 0.35, c.y + r * 0.25)], st);
        }
        Icon::Search => {
            let lc = c + vec2(-r * 0.18, -r * 0.18);
            painter.circle_stroke(lc, r * 0.58, st);
            painter.line_segment([lc + vec2(r * 0.42, r * 0.42), c + vec2(r * 0.85, r * 0.85)], st);
        }
        Icon::SunMoon => {
            painter.circle_stroke(c, r * 0.55, st);
            painter.circle_filled(pos2(c.x + r * 0.2, c.y), r * 0.28, color);
        }
        Icon::Play => {
            let pts = vec![
                pos2(c.x - r * 0.5, c.y - r * 0.72),
                pos2(c.x + r * 0.75, c.y),
                pos2(c.x - r * 0.5, c.y + r * 0.72),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Pause => {
            let w = r * 0.38;
            painter.rect_filled(
                Rect::from_center_size(pos2(c.x - r * 0.36, c.y), vec2(w, r * 1.4)),
                1.0,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(pos2(c.x + r * 0.36, c.y), vec2(w, r * 1.4)),
                1.0,
                color,
            );
        }
        Icon::Grid => {
            let b = Rect::from_center_size(c, vec2(r * 1.7, r * 1.7));
            painter.rect_stroke(b, 1.0, st, egui::StrokeKind::Inside);
            painter.line_segment([pos2(c.x, b.top()), pos2(c.x, b.bottom())], st);
            painter.line_segment([pos2(b.left(), c.y), pos2(b.right(), c.y)], st);
        }
        Icon::Wireframe => {
            let b = Rect::from_center_size(c, vec2(r * 1.65, r * 1.65));
            painter.rect_stroke(b, 1.0, st, egui::StrokeKind::Inside);
            painter.line_segment([b.left_top(), b.right_bottom()], st);
            painter.line_segment([b.right_top(), b.left_bottom()], st);
        }
        Icon::FitView => {
            let o = r * 0.85;
            let k = r * 0.42;
            for (corner, dx, dy) in [
                (pos2(c.x - o, c.y - o), k, k),
                (pos2(c.x + o, c.y - o), -k, k),
                (pos2(c.x - o, c.y + o), k, -k),
                (pos2(c.x + o, c.y + o), -k, -k),
            ] {
                painter.line_segment([corner, pos2(corner.x + dx, corner.y)], st);
                painter.line_segment([corner, pos2(corner.x, corner.y + dy)], st);
            }
            painter.circle_filled(c, r * 0.2, color);
        }
        Icon::Eye => {
            let l = pos2(c.x - r * 0.9, c.y);
            let r_pt = pos2(c.x + r * 0.9, c.y);
            let t = pos2(c.x, c.y - r * 0.55);
            let b = pos2(c.x, c.y + r * 0.55);
            painter.line_segment([l, t], st);
            painter.line_segment([t, r_pt], st);
            painter.line_segment([r_pt, b], st);
            painter.line_segment([b, l], st);
            painter.circle_filled(c, r * 0.28, color);
        }
        Icon::Trash => {
            painter.line_segment([pos2(c.x - r * 0.75, c.y - r * 0.5), pos2(c.x + r * 0.75, c.y - r * 0.5)], st);
            painter.rect_stroke(
                Rect::from_min_max(pos2(c.x - r * 0.55, c.y - r * 0.5), pos2(c.x + r * 0.55, c.y + r * 0.85)),
                1.0,
                st,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([pos2(c.x - r * 0.25, c.y - r * 0.8), pos2(c.x + r * 0.25, c.y - r * 0.8)], st);
        }
        Icon::Plus => {
            painter.line_segment([pos2(c.x - r * 0.75, c.y), pos2(c.x + r * 0.75, c.y)], st);
            painter.line_segment([pos2(c.x, c.y - r * 0.75), pos2(c.x, c.y + r * 0.75)], st);
        }
        Icon::ChevronDown => {
            painter.line_segment([pos2(c.x - r * 0.55, c.y - r * 0.25), pos2(c.x, c.y + r * 0.35)], st);
            painter.line_segment([pos2(c.x, c.y + r * 0.35), pos2(c.x + r * 0.55, c.y - r * 0.25)], st);
        }
        Icon::ChevronRight => {
            painter.line_segment([pos2(c.x - r * 0.25, c.y - r * 0.55), pos2(c.x + r * 0.35, c.y)], st);
            painter.line_segment([pos2(c.x + r * 0.35, c.y), pos2(c.x - r * 0.25, c.y + r * 0.55)], st);
        }
        Icon::Thermometer => {
            painter.line_segment([pos2(c.x, c.y - r * 0.85), pos2(c.x, c.y + r * 0.3)], st);
            painter.circle_filled(pos2(c.x, c.y + r * 0.55), r * 0.36, color);
        }
        Icon::Printer => {
            let body = Rect::from_center_size(c, vec2(r * 1.65, r * 1.55));
            painter.rect_stroke(body, 1.5, st, egui::StrokeKind::Inside);
            painter.line_segment([pos2(body.left(), c.y - r * 0.2), pos2(body.right(), c.y - r * 0.2)], st);
            painter.line_segment([pos2(c.x, c.y - r * 0.2), pos2(c.x, c.y + r * 0.2)], st);
            painter.line_segment([pos2(body.left() + r * 0.3, body.bottom() - r * 0.25), pos2(body.right() - r * 0.3, body.bottom() - r * 0.25)], st);
        }
        Icon::WinMin => {
            painter.line_segment([pos2(c.x - r * 0.72, c.y + r * 0.15), pos2(c.x + r * 0.72, c.y + r * 0.15)], st);
        }
        Icon::WinMax => {
            let b = Rect::from_center_size(c, vec2(r * 1.38, r * 1.38));
            painter.rect_stroke(b, 1.0, st, egui::StrokeKind::Inside);
        }
        Icon::AutoOrient => {
            // Flat build-plate base line + rotated block + downward snap arrow
            let y_base = c.y + r * 0.72;
            painter.line_segment([pos2(c.x - r * 0.9, y_base), pos2(c.x + r * 0.9, y_base)], st);
            let box_r = Rect::from_min_max(
                pos2(c.x - r * 0.55, c.y - r * 0.15),
                pos2(c.x + r * 0.55, y_base - r * 0.12),
            );
            painter.rect_stroke(box_r, 1.0, st, egui::StrokeKind::Inside);
            // Downward arrow from top onto the box
            painter.line_segment([pos2(c.x, c.y - r * 0.92), pos2(c.x, c.y - r * 0.30)], st);
            painter.line_segment([pos2(c.x - r * 0.28, c.y - r * 0.52), pos2(c.x, c.y - r * 0.26)], st);
            painter.line_segment([pos2(c.x + r * 0.28, c.y - r * 0.52), pos2(c.x, c.y - r * 0.26)], st);
        }
        Icon::SidebarLeft => {
            let b = Rect::from_center_size(c, vec2(r * 1.75, r * 1.45));
            painter.rect_stroke(b, 1.5, st, egui::StrokeKind::Inside);
            let div_x = b.left() + b.width() * 0.36;
            painter.line_segment([pos2(div_x, b.top()), pos2(div_x, b.bottom())], st);
        }
        Icon::SidebarRight => {
            let b = Rect::from_center_size(c, vec2(r * 1.75, r * 1.45));
            painter.rect_stroke(b, 1.5, st, egui::StrokeKind::Inside);
            let div_x = b.right() - b.width() * 0.36;
            painter.line_segment([pos2(div_x, b.top()), pos2(div_x, b.bottom())], st);
        }
        Icon::Duplicate => {
            let back = Rect::from_min_max(
                pos2(c.x - r * 0.78, c.y - r * 0.78),
                pos2(c.x + r * 0.28, c.y + r * 0.28),
            );
            let front = Rect::from_min_max(
                pos2(c.x - r * 0.25, c.y - r * 0.25),
                pos2(c.x + r * 0.80, c.y + r * 0.80),
            );
            painter.rect_stroke(back, 1.0, st, egui::StrokeKind::Inside);
            painter.rect_stroke(front, 1.0, st, egui::StrokeKind::Inside);
        }
        Icon::Reset => {
            // Counter-clockwise arc with arrowhead
            let n = 10;
            let start_a = -0.35_f32;
            let end_a = std::f32::consts::PI * 1.55;
            let mut prev = pos2(c.x + r * 0.72 * start_a.cos(), c.y + r * 0.72 * start_a.sin());
            for i in 1..=n {
                let a = start_a + (end_a - start_a) * (i as f32 / n as f32);
                let pt = pos2(c.x + r * 0.72 * a.cos(), c.y + r * 0.72 * a.sin());
                painter.line_segment([prev, pt], st);
                prev = pt;
            }
            // Arrow tip at top-left
            painter.line_segment([prev, pos2(prev.x - r * 0.32, prev.y + r * 0.12)], st);
            painter.line_segment([prev, pos2(prev.x + r * 0.08, prev.y + r * 0.36)], st);
        }
        Icon::Ruler => {
            let b = Rect::from_center_size(c, vec2(r * 1.8, r * 0.78));
            painter.rect_stroke(b, 1.0, st, egui::StrokeKind::Inside);
            for i in 1..=4 {
                let tx = b.left() + b.width() * (i as f32 / 5.0);
                let th = if i % 2 == 0 { b.height() * 0.55 } else { b.height() * 0.35 };
                painter.line_segment([pos2(tx, b.top()), pos2(tx, b.top() + th)], st);
            }
        }
        Icon::Help => {
            painter.circle_stroke(c, r * 0.86, st);
            painter.text(
                pos2(c.x, c.y + 0.5),
                egui::Align2::CENTER_CENTER,
                "?",
                egui::FontId::proportional((rect.width() * 0.62).clamp(9.0, 14.0)),
                color,
            );
        }
        Icon::StarFilled | Icon::StarOutline => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { r * 0.92 } else { r * 0.42 };
                pts.push(pos2(c.x + rad * angle.cos(), c.y + rad * angle.sin()));
            }
            if matches!(icon, Icon::StarFilled) {
                // Draw 5 triangles from center to star hull for clean concave star fill
                for i in 0..10 {
                    let a = pts[i];
                    let b = pts[(i + 1) % 10];
                    painter.add(egui::Shape::convex_polygon(
                        vec![c, a, b],
                        color,
                        Stroke::NONE,
                    ));
                }
            } else {
                for i in 0..10 {
                    painter.line_segment([pts[i], pts[(i + 1) % 10]], st);
                }
            }
        }
        Icon::Settings => {
            // Crisp 8-tooth engineering gear icon
            painter.circle_stroke(c, r * 0.56, st);
            painter.circle_stroke(c, r * 0.22, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let p0 = pos2(c.x + r * 0.60 * a.cos(), c.y + r * 0.60 * a.sin());
                let p1 = pos2(c.x + r * 0.92 * a.cos(), c.y + r * 0.92 * a.sin());
                painter.line_segment([p0, p1], st);
            }
        }
        Icon::WinRestore => {
            let front = Rect::from_center_size(c + vec2(-r * 0.16, r * 0.16), vec2(r * 1.12, r * 1.12));
            painter.rect_stroke(front, 1.0, st, egui::StrokeKind::Inside);
            // Back overlapping corner
            let bl = pos2(front.left() + r * 0.32, front.top() - r * 0.32);
            let br = pos2(front.right() + r * 0.32, front.top() - r * 0.32);
            let bb = pos2(front.right() + r * 0.32, front.bottom() - r * 0.32);
            painter.line_segment([pos2(bl.x, front.top()), bl], st);
            painter.line_segment([bl, br], st);
            painter.line_segment([br, bb], st);
            painter.line_segment([bb, pos2(front.right(), bb.y)], st);
        }
        Icon::WinClose => {
            let d = r * 0.66;
            painter.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], st);
            painter.line_segment([pos2(c.x + d, c.y - d), pos2(c.x - d, c.y + d)], st);
        }
    }
}

/// Helper to draw an icon cleanly inside a square `egui::Ui` allocation.
pub fn paint_inline_icon(ui: &mut egui::Ui, size: f32, icon: Icon, color: Color32) -> Pos2 {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    draw_icon(ui.painter(), rect, icon, color);
    rect.center()
}
