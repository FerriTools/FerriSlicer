use animateicons_egui::{compiled_icon, paint_compiled_icon, Icon as AiIcon};
use egui::{pos2, vec2, Color32, Context, Id, Painter, Rect, Stroke};

/// Application icon catalog powered by `animateicons-rs` (`animateicons-egui`),
/// with bespoke geometric marks for the FerriSlicer prism logo and filled favorite star.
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
    Database,
}

impl Icon {
    /// Maps each FerriSlicer icon to its corresponding animated vector icon in `animateicons-rs`.
    fn to_animateicon(self) -> Option<AiIcon> {
        Some(match self {
            Self::Logo | Self::StarFilled => return None,
            Self::Home => AiIcon::LuHouse,
            Self::Import => AiIcon::LuUpload,
            Self::Export => AiIcon::LuDownload,
            Self::Cube => AiIcon::LuBox,
            Self::Slice | Self::Layers => AiIcon::LuLayers,
            Self::Move => AiIcon::LuMove,
            Self::Rotate => AiIcon::LuRotateCw,
            Self::Scale => AiIcon::LuMaximize2,
            Self::Center => AiIcon::LuScan,
            Self::Arrange => AiIcon::LuLayoutGrid,
            Self::Support => AiIcon::LuColumns3,
            Self::Shield => AiIcon::LuShieldCheck,
            Self::Undo => AiIcon::LuUndo,
            Self::Redo => AiIcon::LuRedo,
            Self::Search => AiIcon::LuSearch,
            Self::SunMoon => AiIcon::LuSunMoon,
            Self::Play => AiIcon::LuPlay,
            Self::Pause => AiIcon::LuPause,
            Self::Grid => AiIcon::LuGrid3x3,
            Self::Wireframe => AiIcon::LuBoxes,
            Self::FitView => AiIcon::LuMaximize,
            Self::Eye => AiIcon::LuEye,
            Self::Trash => AiIcon::LuTrash2,
            Self::Plus => AiIcon::LuPlus,
            Self::ChevronDown => AiIcon::LuChevronDown,
            Self::ChevronRight => AiIcon::LuChevronRight,
            Self::Thermometer => AiIcon::LuThermometer,
            Self::Printer => AiIcon::LuPrinter,
            Self::WinMin => AiIcon::LuMinus,
            Self::WinMax => AiIcon::LuMaximize2,
            Self::WinRestore => AiIcon::LuCopy,
            Self::WinClose => AiIcon::LuX,
            Self::AutoOrient => AiIcon::LuArrowDownToLine,
            Self::SidebarLeft => AiIcon::LuPanelLeft,
            Self::SidebarRight => AiIcon::LuPanelRight,
            Self::Duplicate => AiIcon::LuCopyPlus,
            Self::Reset => AiIcon::LuRotateCcw,
            Self::Ruler => AiIcon::LuRuler,
            Self::Help => AiIcon::LuCircleQuestionMark,
            Self::StarOutline => AiIcon::LuStar,
            Self::Settings => AiIcon::LuSettings,
            Self::Database => AiIcon::LuDatabase,
        })
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct HoverAnimState {
    playing: bool,
    start_time: f64,
    was_hovered: bool,
}

/// Draws an icon with smooth hover-triggered keyframe animation from `animateicons-rs`.
pub fn draw_animated_icon(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    id: Id,
    icon: Icon,
    hovered: bool,
    color: Color32,
) {
    if let Some(ai_icon) = icon.to_animateicon() {
        if let Some(compiled) = compiled_icon(ai_icon) {
            let now = ctx.input(|i| i.time);
            let state_id = id.with("ferrislicer_ai_anim");
            let total_dur = f64::from(compiled.total_duration.max(0.25));
            let mut state = ctx.data_mut(|d| {
                d.get_temp::<HoverAnimState>(state_id).unwrap_or_default()
            });

            if hovered && !state.was_hovered {
                state.playing = true;
                state.start_time = now;
            }
            state.was_hovered = hovered;

            let (active, elapsed) = if state.playing {
                let t = now - state.start_time;
                if t < total_dur {
                    ctx.request_repaint();
                    (true, t as f32)
                } else {
                    state.playing = false;
                    (false, 0.0_f32)
                }
            } else {
                (false, 0.0_f32)
            };

            ctx.data_mut(|d| d.insert_temp(state_id, state));
            paint_compiled_icon(painter, rect, &compiled, active, elapsed, 1.0, color, 1.0);
            return;
        }
    }
    draw_custom_icon(painter, rect, icon, color);
}

/// Draws the resting pose of an icon (powered by `animateicons-rs` for all standard UI icons).
pub fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    if let Some(ai_icon) = icon.to_animateicon() {
        if let Some(compiled) = compiled_icon(ai_icon) {
            paint_compiled_icon(painter, rect, &compiled, false, 0.0, 1.0, color, 1.0);
            return;
        }
    }
    draw_custom_icon(painter, rect, icon, color);
}

fn draw_custom_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let st = Stroke::new((rect.width() * 0.10).clamp(1.2, 2.0), color);

    match icon {
        Icon::Logo => {
            // Isometric layered prism emblem (FerriSlicer brand mark)
            let top = pos2(c.x, c.y - r);
            let left = pos2(c.x - r * 0.88, c.y - r * 0.35);
            let right = pos2(c.x + r * 0.88, c.y - r * 0.35);
            let mid = pos2(c.x, c.y + r * 0.2);
            let bot = pos2(c.x, c.y + r);
            let bl = pos2(c.x - r * 0.88, c.y + r * 0.45);
            let br = pos2(c.x + r * 0.88, c.y + r * 0.45);

            painter.line_segment([top, right], st);
            painter.line_segment([right, br], st);
            painter.line_segment([br, bot], st);
            painter.line_segment([bot, bl], st);
            painter.line_segment([bl, left], st);
            painter.line_segment([left, top], st);
            // Sliced horizontal layers inside prism
            painter.line_segment([left, mid], st);
            painter.line_segment([mid, right], st);
            painter.line_segment([mid, bot], st);
            painter.line_segment(
                [pos2(c.x - r * 0.62, c.y + r * 0.08), pos2(c.x, c.y + r * 0.45)],
                Stroke::new(st.width * 0.85, color.gamma_multiply(0.7)),
            );
            painter.line_segment(
                [pos2(c.x, c.y + r * 0.45), pos2(c.x + r * 0.62, c.y + r * 0.08)],
                Stroke::new(st.width * 0.85, color.gamma_multiply(0.7)),
            );
        }
        Icon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { r * 0.92 } else { r * 0.42 };
                pts.push(pos2(c.x + rad * angle.cos(), c.y + rad * angle.sin()));
            }
            for i in 0..10 {
                let a = pts[i];
                let b = pts[(i + 1) % 10];
                painter.add(egui::Shape::convex_polygon(vec![c, a, b], color, Stroke::NONE));
            }
        }
        _ => {
            // Fallback circle if a compiled icon ever fails to load
            painter.circle_stroke(c, r * 0.6, st);
        }
    }
}

/// Allocate an inline icon box and draw it cleanly in horizontal layouts.
pub fn paint_inline_icon(ui: &mut egui::Ui, size: f32, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    draw_icon(ui.painter(), rect, icon, color);
}
