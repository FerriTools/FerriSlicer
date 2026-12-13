use std::collections::hash_map::DefaultHasher;
use std::f32::consts::FRAC_PI_2;
use std::hash::{Hash, Hasher};

use egui::{
    pos2, vec2, Align2, Color32, ColorImage, CornerRadius, FontId, Painter, Pos2, Rect, Sense,
    Shape, Stroke, TextureHandle, TextureOptions, Ui,
};
use rayon::prelude::*;

use crate::icons::{draw_icon, Icon};
use crate::mesh::{Bounds, SceneObject, Vec3};
use crate::slicer::{FeatureKind, SliceResult, FEATURE_COUNT};
use crate::theme::{ThemeTokens, ViewportTheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderStyle {
    Shaded,
    Wireframe,
    XRay,
}

impl RenderStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Shaded => Self::Wireframe,
            Self::Wireframe => Self::XRay,
            Self::XRay => Self::Shaded,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Shaded => "Shaded",
            Self::Wireframe => "Wireframe",
            Self::XRay => "X-Ray",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewColorScheme {
    LineType,
    Speed,
    VolumetricFlow,
    LayerHeight,
}

impl PreviewColorScheme {
    pub const ALL: [Self; 4] = [
        Self::LineType,
        Self::Speed,
        Self::VolumetricFlow,
        Self::LayerHeight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::LineType => "Line Type",
            Self::Speed => "Speed (mm/s)",
            Self::VolumetricFlow => "Flow (mm³/s)",
            Self::LayerHeight => "Layer Height",
        }
    }
}

/// Interactive orbital 3D camera.
#[derive(Debug, Clone)]
pub struct Camera3D {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
    pub orthographic: bool,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            yaw: -0.58,
            pitch: 0.56,
            distance: 385.0,
            target: Vec3::new(0.0, 0.0, 14.0),
            orthographic: false,
        }
    }
}

/// Precomputed per-frame camera projection basis (avoids recomputing sin/cos/cross per vertex).
#[derive(Debug, Clone, Copy)]
pub struct CameraProjector {
    pub eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    center_x: f32,
    center_y: f32,
    scale_x: f32,
    orthographic: bool,
}

impl CameraProjector {
    #[inline(always)]
    pub fn project(&self, p: Vec3) -> Option<(Pos2, f32)> {
        let rx = p.x - self.eye.x;
        let ry = p.y - self.eye.y;
        let rz = p.z - self.eye.z;
        let depth = rx * self.forward.x + ry * self.forward.y + rz * self.forward.z;
        if depth <= 2.0 {
            return None;
        }
        let cx = rx * self.right.x + ry * self.right.y + rz * self.right.z;
        let cy = rx * self.up.x + ry * self.up.y + rz * self.up.z;
        let (sx, sy) = if self.orthographic {
            (cx * self.scale_x, cy * self.scale_x)
        } else {
            let inv_d = self.scale_x / depth;
            (cx * inv_d, cy * inv_d)
        };
        Some((pos2(self.center_x + sx, self.center_y - sy), depth))
    }
}

impl Camera3D {
    pub fn snap_iso(&mut self) {
        self.yaw = -0.68;
        self.pitch = 0.56;
    }

    pub fn snap_top(&mut self) {
        self.yaw = 0.0;
        self.pitch = FRAC_PI_2 - 0.01;
    }

    pub fn snap_front(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.06;
    }

    pub fn snap_right(&mut self) {
        self.yaw = FRAC_PI_2;
        self.pitch = 0.06;
    }

    pub fn fit_bounds(&mut self, b: Bounds) {
        let size = b.size();
        let center = b.center();
        let max_dim = size.x.max(size.y).max(size.z).max(40.0);
        self.target = center;
        self.distance = (max_dim * 2.65).clamp(110.0, 720.0);
    }

    fn basis(&self) -> (Vec3, Vec3, Vec3, Vec3) {
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();

        // Eye position orbiting around target in Z-up engineering space.
        let eye_dir = Vec3::new(sy * cp, -cy * cp, sp);
        let eye = self.target.add(eye_dir.scale(self.distance));
        let forward = self.target.sub(eye).normalized();
        let world_up = Vec3::new(0.0, 0.0, 1.0);
        let right = forward.cross(world_up).normalized();
        let up = right.cross(forward).normalized();
        (eye, right, up, forward)
    }

    /// Precompute a fast projector once per frame for tens of thousands of vertices/segments.
    pub fn projector(&self, rect: Rect) -> CameraProjector {
        let (eye, right, up, forward) = self.basis();
        let scale = rect.height().min(rect.width()) * 0.92;
        let scale_x = if self.orthographic {
            scale / (self.distance * 0.62)
        } else {
            scale * 1.65
        };
        let center = rect.center();
        CameraProjector {
            eye,
            right,
            up,
            forward,
            center_x: center.x,
            center_y: center.y,
            scale_x,
            orthographic: self.orthographic,
        }
    }

    /// Project a 3D world point (mm) into 2D screen space plus camera depth.
    pub fn project(&self, p: Vec3, rect: Rect) -> Option<(Pos2, f32)> {
        self.projector(rect).project(p)
    }
}

/// Cached pixel-exact Z-buffer software rasterizer state (avoids re-rasterizing when idle).
#[derive(Default)]
pub struct RasterCache {
    texture: Option<TextureHandle>,
    last_key: u64,
    z_buf: Vec<f32>,
    pixels: Vec<Color32>,
}

pub struct ViewportSettings {
    pub render_style: RenderStyle,
    pub show_grid: bool,
    pub show_rulers: bool,
    pub show_overhangs: bool,
    pub show_build_cage: bool,
    pub viewport_theme: ViewportTheme,
    pub preview_scheme: PreviewColorScheme,
    pub feature_visible: [bool; FEATURE_COUNT],
    pub current_layer: usize,
    pub current_move_frac: f32,
    pub playing: bool,
    pub raster_cache: RasterCache,
    pub preview_cache: RasterCache,
    pub was_interacting: bool,
}

impl Default for ViewportSettings {
    fn default() -> Self {
        Self {
            render_style: RenderStyle::Shaded,
            show_grid: true,
            show_rulers: true,
            show_overhangs: true,
            show_build_cage: false,
            viewport_theme: ViewportTheme::FollowUi,
            preview_scheme: PreviewColorScheme::LineType,
            feature_visible: [
                true, true, true, true, true, true, true, true, true, true, true, false,
            ],
            current_layer: 0,
            current_move_frac: 1.0,
            playing: false,
            raster_cache: RasterCache::default(),
            preview_cache: RasterCache::default(),
            was_interacting: false,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_viewport(
    ui: &mut Ui,
    tokens: &ThemeTokens,
    camera: &mut Camera3D,
    vp: &mut ViewportSettings,
    objects: &[SceneObject],
    selected_id: Option<usize>,
    plate_size: Vec3,
    printer_label: &str,
    plate_name: &str,
    overhang_threshold_deg: f32,
    preview_mode: bool,
    slice_result: Option<&SliceResult>,
) {
    let rect = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(rect, Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    // 1. Camera Orbit / Pan / Zoom interactions
    if response.dragged_by(egui::PointerButton::Primary)
        || response.dragged_by(egui::PointerButton::Middle)
    {
        let delta = response.drag_delta();
        if ui.input(|i| i.modifiers.shift) {
            pan_camera(camera, delta);
        } else {
            camera.yaw -= delta.x * 0.0085;
            camera.pitch = (camera.pitch + delta.y * 0.0085).clamp(-1.42, 1.54);
        }
    } else if response.dragged_by(egui::PointerButton::Secondary) {
        pan_camera(camera, response.drag_delta());
    }

    let mut scrolled = false;
    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.1 {
            let factor = (1.0 - scroll * 0.0018).clamp(0.72, 1.35);
            camera.distance = (camera.distance * factor).clamp(55.0, 950.0);
            scrolled = true;
        }
    }

    let is_dragging = response.dragged() || scrolled;
    if vp.was_interacting && !is_dragging {
        // Trigger one crisp full-resolution refine frame right after orbit/zoom finishes
        ui.ctx().request_repaint();
    }
    vp.was_interacting = is_dragging;

    // 2. Crisp SolidCraft studio gradient backdrop (drawn via smooth horizontal bands)
    draw_backdrop(&painter, rect, tokens.vp_bg_top, tokens.vp_bg_bottom);

    // 3. Build plate surface, grid, front printer/plate nameplate, side rulers, axes, and optional cage
    draw_build_plate(
        &painter,
        rect,
        camera,
        plate_size,
        printer_label,
        plate_name,
        vp,
        tokens,
    );

    // 4. Render either 3D solid objects (Prepare/Calibration) or Sliced Toolpaths (Preview)
    if preview_mode {
        if let Some(slice) = slice_result {
            draw_sliced_toolpaths(ui.ctx(), &painter, rect, camera, slice, vp, is_dragging, tokens);
        } else {
            draw_scene_objects(
                ui.ctx(),
                &painter,
                rect,
                camera,
                objects,
                selected_id,
                vp,
                overhang_threshold_deg,
                is_dragging,
                tokens,
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Click 'Slice Plate' to generate 3D toolpaths",
                FontId::proportional(15.5),
                tokens.vp_hud_muted,
            );
        }
    } else {
        draw_scene_objects(
            ui.ctx(),
            &painter,
            rect,
            camera,
            objects,
            selected_id,
            vp,
            overhang_threshold_deg,
            is_dragging,
            tokens,
        );
    }

    // 5. SolidCraft Axis View Cube & Quick Orientation Pills (Top-Right)
    draw_axis_view_widget(ui, &painter, rect, camera, tokens);

    // 6. SolidCraft Floating Bottom Navigation Pill Bar (Bottom-Center)
    draw_bottom_nav_bar(ui, rect, camera, vp, objects, tokens);

    // 7. Slicing / Plate Telemetry HUD Card (Bottom-Left)
    draw_telemetry_hud(&painter, rect, slice_result, objects, preview_mode, tokens);

    // 8. Preview Mode Floating Vertical Layer Scrubber (Right Edge of Viewport)
    if preview_mode {
        if let Some(slice) = slice_result {
            if !slice.layers.is_empty() {
                draw_preview_layer_scrubber(ui, rect, slice, vp, tokens);
            }
        }
    }
}

fn pan_camera(camera: &mut Camera3D, delta: egui::Vec2) {
    let (_, right, up, _) = camera.basis();
    let speed = camera.distance * 0.0016;
    camera.target = camera
        .target
        .sub(right.scale(delta.x * speed))
        .add(up.scale(delta.y * speed));
}

fn draw_backdrop(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let bands = 14usize;
    let h = rect.height() / bands as f32;
    for i in 0..bands {
        let t = i as f32 / (bands - 1) as f32;
        let c = lerp_color(top, bottom, t);
        let y0 = rect.top() + i as f32 * h;
        let r = Rect::from_min_max(pos2(rect.left(), y0), pos2(rect.right(), y0 + h + 1.0));
        painter.rect_filled(r, 0.0, c);
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_build_plate(
    painter: &Painter,
    rect: Rect,
    camera: &Camera3D,
    plate_size: Vec3,
    printer_label: &str,
    plate_name: &str,
    vp: &ViewportSettings,
    tokens: &ThemeTokens,
) {
    let hx = plate_size.x * 0.5;
    let hy = plate_size.y * 0.5;

    let corners = [
        Vec3::new(-hx, -hy, 0.0),
        Vec3::new(hx, -hy, 0.0),
        Vec3::new(hx, hy, 0.0),
        Vec3::new(-hx, hy, 0.0),
    ];

    let projected: Vec<Pos2> = corners
        .iter()
        .filter_map(|&p| camera.project(p, rect).map(|(pt, _)| pt))
        .collect();

    if projected.len() == 4 {
        painter.add(Shape::convex_polygon(
            projected.clone(),
            tokens.vp_plate_fill,
            Stroke::new(1.5_f32, tokens.vp_plate_border),
        ));
    }

    if vp.show_grid {
        let step = 10.0_f32;
        let mut x = -hx + step;
        while x < hx - 0.1 {
            let major = (x.abs() % 50.0) < 0.5 || x.abs() < 0.5;
            let stroke = Stroke::new(
                if major { 1.0 } else { 0.7_f32 },
                if major {
                    tokens.vp_grid_major
                } else {
                    tokens.vp_grid_minor
                },
            );
            if let (Some((a, _)), Some((b, _))) = (
                camera.project(Vec3::new(x, -hy, 0.0), rect),
                camera.project(Vec3::new(x, hy, 0.0), rect),
            ) {
                painter.line_segment([a, b], stroke);
            }
            x += step;
        }
        let mut y = -hy + step;
        while y < hy - 0.1 {
            let major = (y.abs() % 50.0) < 0.5 || y.abs() < 0.5;
            let stroke = Stroke::new(
                if major { 1.0 } else { 0.7_f32 },
                if major {
                    tokens.vp_grid_major
                } else {
                    tokens.vp_grid_minor
                },
            );
            if let (Some((a, _)), Some((b, _))) = (
                camera.project(Vec3::new(-hx, y, 0.0), rect),
                camera.project(Vec3::new(hx, y, 0.0), rect),
            ) {
                painter.line_segment([a, b], stroke);
            }
            y += step;
        }
    }

    // 3D physical build-plate side rims & front nameplate skirt/apron (attached flush to the bed)
    let proj = camera.projector(rect);
    let skirt_fill = Color32::from_rgb(
        (tokens.vp_plate_fill.r() as f32 * 0.78) as u8,
        (tokens.vp_plate_fill.g() as f32 * 0.78) as u8,
        (tokens.vp_plate_fill.b() as f32 * 0.84) as u8,
    );
    let side_fill = Color32::from_rgb(
        (tokens.vp_plate_fill.r() as f32 * 0.65) as u8,
        (tokens.vp_plate_fill.g() as f32 * 0.65) as u8,
        (tokens.vp_plate_fill.b() as f32 * 0.72) as u8,
    );
    let rim_h = 5.5_f32;
    let skirt_h = 13.5_f32;
    let skirt_flare = 2.8_f32;

    // Left, Right & Back subtle bed thickness rims (only drawn when facing the camera)
    let side_quads: [([Vec3; 4], Vec3); 3] = [
        (
            [
                Vec3::new(-hx, -hy, 0.0),
                Vec3::new(-hx, hy, 0.0),
                Vec3::new(-hx, hy, -rim_h),
                Vec3::new(-hx, -hy, -rim_h),
            ],
            Vec3::new(-1.0, 0.0, 0.0),
        ),
        (
            [
                Vec3::new(hx, -hy, 0.0),
                Vec3::new(hx, hy, 0.0),
                Vec3::new(hx, hy, -rim_h),
                Vec3::new(hx, -hy, -rim_h),
            ],
            Vec3::new(1.0, 0.0, 0.0),
        ),
        (
            [
                Vec3::new(-hx, hy, 0.0),
                Vec3::new(hx, hy, 0.0),
                Vec3::new(hx, hy, -rim_h),
                Vec3::new(-hx, hy, -rim_h),
            ],
            Vec3::new(0.0, 1.0, 0.0),
        ),
    ];
    for (quad, normal) in &side_quads {
        let center = Vec3::new(
            (quad[0].x + quad[2].x) * 0.5,
            (quad[0].y + quad[2].y) * 0.5,
            -rim_h * 0.5,
        );
        if proj.eye.sub(center).dot(*normal) > 0.0 {
            let pts: Vec<Pos2> = quad.iter().filter_map(|&p| proj.project(p).map(|(pt, _)| pt)).collect();
            if pts.len() == 4 {
                painter.add(Shape::convex_polygon(
                    pts,
                    side_fill,
                    Stroke::new(1.0_f32, tokens.vp_plate_border),
                ));
            }
        }
    }

    // Front build-plate skirt/apron panel (y = -hy, angled slightly forward like a machined bed lip)
    let front_skirt_pts_3d = [
        Vec3::new(-hx, -hy, 0.0),
        Vec3::new(hx, -hy, 0.0),
        Vec3::new(hx, -hy - skirt_flare, -skirt_h),
        Vec3::new(-hx, -hy - skirt_flare, -skirt_h),
    ];
    let front_facing = proj
        .eye
        .sub(Vec3::new(0.0, -hy, -skirt_h * 0.5))
        .dot(Vec3::new(0.0, -1.0, 0.15))
        > -20.0;
    if front_facing {
        let skirt_pts: Vec<Pos2> = front_skirt_pts_3d
            .iter()
            .filter_map(|&p| proj.project(p).map(|(pt, _)| pt))
            .collect();
        if skirt_pts.len() == 4 {
            painter.add(Shape::convex_polygon(
                skirt_pts.clone(),
                skirt_fill,
                Stroke::new(1.2_f32, tokens.vp_plate_border),
            ));
            // Crisp accent top seam along the front lip
            painter.line_segment([skirt_pts[0], skirt_pts[1]], Stroke::new(2.2_f32, tokens.accent));

            // Printed silkscreen-style printer + plate label aligned directly along the front skirt
            if let (Some((pl, _)), Some((pr, _)), Some((pc, _))) = (
                proj.project(Vec3::new(-hx * 0.65, -hy - skirt_flare * 0.5, -skirt_h * 0.5)),
                proj.project(Vec3::new(hx * 0.65, -hy - skirt_flare * 0.5, -skirt_h * 0.5)),
                proj.project(Vec3::new(0.0, -hy - skirt_flare * 0.5, -skirt_h * 0.5)),
            ) {
                let plate_clean = plate_name.trim();
                let banner_text = if plate_clean.is_empty() {
                    format!("{}  •  {:.0}×{:.0} mm", printer_label, plate_size.x, plate_size.y)
                } else {
                    format!(
                        "{}  •  {}  •  {:.0}×{:.0} mm",
                        printer_label, plate_clean, plate_size.x, plate_size.y
                    )
                };
                let mut angle = (pr.y - pl.y).atan2(pr.x - pl.x);
                if angle > std::f32::consts::FRAC_PI_2 {
                    angle -= std::f32::consts::PI;
                } else if angle < -std::f32::consts::FRAC_PI_2 {
                    angle += std::f32::consts::PI;
                }
                let skirt_span = pl.distance(pr);
                if skirt_span > 70.0 {
                    let font_size = (skirt_span / 32.0).clamp(8.5, 11.5);
                    let galley = painter.layout_no_wrap(
                        banner_text,
                        FontId::monospace(font_size),
                        tokens.vp_hud_text,
                    );
                    let half = galley.size() * 0.5;
                    let (sin_a, cos_a) = angle.sin_cos();
                    let offset_x = half.x * cos_a - half.y * sin_a;
                    let offset_y = half.x * sin_a + half.y * cos_a;
                    let text_pos = pos2(pc.x - offset_x, pc.y - offset_y);
                    let mut shape = egui::epaint::TextShape::new(text_pos, galley, tokens.vp_hud_text);
                    shape.angle = angle;
                    painter.add(Shape::Text(shape));
                }
            }
        }
    }

    // Optional millimeter side rulers along Left (Y), Right (Y), and Front (X) plate edges
    if vp.show_rulers {
        let tick_major_stroke = Stroke::new(1.2_f32, tokens.vp_hud_text);
        let tick_minor_stroke = Stroke::new(0.8_f32, tokens.vp_grid_major);
        let ruler_font = FontId::monospace(10.5);

        // Left & Right Y rulers (0 .. plate_size.y)
        let mut mm_y = 0.0_f32;
        while mm_y <= plate_size.y + 0.1 {
            let y = -hy + mm_y;
            let is_major = (mm_y % 50.0).abs() < 0.5 || (plate_size.y - mm_y).abs() < 0.5;
            let tick_len = if is_major { 5.5_f32 } else { 2.6_f32 };
            let st = if is_major { tick_major_stroke } else { tick_minor_stroke };

            // Left edge ticks + labels
            if let (Some((a, _)), Some((b, _))) = (
                proj.project(Vec3::new(-hx, y, 0.0)),
                proj.project(Vec3::new(-hx - tick_len, y, 0.0)),
            ) {
                painter.line_segment([a, b], st);
            }
            if is_major {
                if let Some((lbl_pos, _)) = proj.project(Vec3::new(-hx - 12.5, y, 0.0)) {
                    painter.text(
                        lbl_pos,
                        Align2::RIGHT_CENTER,
                        format!("{:.0}", mm_y),
                        ruler_font.clone(),
                        tokens.vp_hud_muted,
                    );
                }
            }

            // Right edge matching ticks
            if let (Some((a, _)), Some((b, _))) = (
                proj.project(Vec3::new(hx, y, 0.0)),
                proj.project(Vec3::new(hx + tick_len, y, 0.0)),
            ) {
                painter.line_segment([a, b], st);
            }
            if is_major {
                if let Some((lbl_pos, _)) = proj.project(Vec3::new(hx + 11.0, y, 0.0)) {
                    painter.text(
                        lbl_pos,
                        Align2::LEFT_CENTER,
                        format!("{:.0}", mm_y),
                        ruler_font.clone(),
                        tokens.vp_hud_muted,
                    );
                }
            }
            mm_y += 10.0;
        }

        // Front X ruler (0 .. plate_size.x)
        let mut mm_x = 0.0_f32;
        while mm_x <= plate_size.x + 0.1 {
            let x = -hx + mm_x;
            let is_major = (mm_x % 50.0).abs() < 0.5 || (plate_size.x - mm_x).abs() < 0.5;
            let tick_len = if is_major { 4.8_f32 } else { 2.2_f32 };
            let st = if is_major { tick_major_stroke } else { tick_minor_stroke };
            if let (Some((a, _)), Some((b, _))) = (
                proj.project(Vec3::new(x, -hy, 0.0)),
                proj.project(Vec3::new(x, -hy - tick_len, 0.0)),
            ) {
                painter.line_segment([a, b], st);
            }
            // Skip center label near the front nameplate so they never overlap
            let near_center = (x).abs() < hx * 0.42;
            if is_major && !near_center {
                if let Some((lbl_pos, _)) = proj.project(Vec3::new(x, -hy - 10.5, 0.0)) {
                    painter.text(
                        lbl_pos,
                        Align2::CENTER_CENTER,
                        format!("{:.0}", mm_x),
                        ruler_font.clone(),
                        tokens.vp_hud_muted,
                    );
                }
            }
            mm_x += 10.0;
        }
    }

    // Optional build volume wireframe cage
    if vp.show_build_cage {
        let z = plate_size.z;
        let top = [
            Vec3::new(-hx, -hy, z),
            Vec3::new(hx, -hy, z),
            Vec3::new(hx, hy, z),
            Vec3::new(-hx, hy, z),
        ];
        let cage_stroke = Stroke::new(0.9_f32, tokens.vp_grid_major);
        for i in 0..4 {
            if let (Some((a, _)), Some((b, _))) = (
                camera.project(corners[i], rect),
                camera.project(top[i], rect),
            ) {
                painter.line_segment([a, b], cage_stroke);
            }
            if let (Some((a, _)), Some((b, _))) = (
                camera.project(top[i], rect),
                camera.project(top[(i + 1) % 4], rect),
            ) {
                painter.line_segment([a, b], cage_stroke);
            }
        }
    }

    // Origin RGB CAD axes triad at front-left corner of plate
    let origin = Vec3::new(-hx + 8.0, -hy + 8.0, 0.5);
    let len = 24.0;
    for (dir, color, label) in [
        (Vec3::new(len, 0.0, 0.0), Color32::from_rgb(239, 83, 80), "X"),
        (Vec3::new(0.0, len, 0.0), Color32::from_rgb(46, 204, 113), "Y"),
        (Vec3::new(0.0, 0.0, len), Color32::from_rgb(68, 138, 255), "Z"),
    ] {
        if let (Some((a, _)), Some((b, _))) = (
            camera.project(origin, rect),
            camera.project(origin.add(dir), rect),
        ) {
            painter.line_segment([a, b], Stroke::new(1.8_f32, color));
            painter.text(b + vec2(4.0, -4.0), Align2::LEFT_CENTER, label, FontId::monospace(11.5), color);
        }
    }
}

fn compute_raster_key(
    w: usize,
    h: usize,
    camera: &Camera3D,
    objects: &[SceneObject],
    vp: &ViewportSettings,
    overhang_threshold_deg: f32,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    w.hash(&mut hasher);
    h.hash(&mut hasher);
    camera.yaw.to_bits().hash(&mut hasher);
    camera.pitch.to_bits().hash(&mut hasher);
    camera.distance.to_bits().hash(&mut hasher);
    camera.target.x.to_bits().hash(&mut hasher);
    camera.target.y.to_bits().hash(&mut hasher);
    camera.target.z.to_bits().hash(&mut hasher);
    camera.orthographic.hash(&mut hasher);
    (vp.render_style as u8).hash(&mut hasher);
    vp.show_overhangs.hash(&mut hasher);
    overhang_threshold_deg.to_bits().hash(&mut hasher);
    objects.len().hash(&mut hasher);
    for o in objects {
        o.id.hash(&mut hasher);
        o.visible.hash(&mut hasher);
        o.color.hash(&mut hasher);
        o.mesh.triangles.len().hash(&mut hasher);
        o.transform.position.x.to_bits().hash(&mut hasher);
        o.transform.position.y.to_bits().hash(&mut hasher);
        o.transform.position.z.to_bits().hash(&mut hasher);
        o.transform.rotation_deg.x.to_bits().hash(&mut hasher);
        o.transform.rotation_deg.y.to_bits().hash(&mut hasher);
        o.transform.rotation_deg.z.to_bits().hash(&mut hasher);
        o.transform.scale.x.to_bits().hash(&mut hasher);
        o.transform.scale.y.to_bits().hash(&mut hasher);
        o.transform.scale.z.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

#[allow(clippy::too_many_arguments)]
fn draw_scene_objects(
    ctx: &egui::Context,
    painter: &Painter,
    rect: Rect,
    camera: &Camera3D,
    objects: &[SceneObject],
    selected_id: Option<usize>,
    vp: &mut ViewportSettings,
    overhang_threshold_deg: f32,
    is_dragging: bool,
    tokens: &ThemeTokens,
) {
    let (eye, _, _, _) = camera.basis();
    let light_key = Vec3::new(-0.48, -0.58, 0.82).normalized();
    let light_rim = Vec3::new(0.62, 0.52, 0.28).normalized();

    if vp.render_style == RenderStyle::Shaded && is_dragging {
        // Ultra-fast GPU hardware path while orbiting/panning/zooming:
        // zero per-pixel CPU loop, zero texture upload, native crisp resolution (120 FPS).
        let proj = camera.projector(rect);
        let overhang_cos = -(overhang_threshold_deg.clamp(1.0, 89.0).to_radians().cos());
        let show_overhangs = vp.show_overhangs;

        struct GpuTri {
            p0: Pos2,
            p1: Pos2,
            p2: Pos2,
            depth: f32,
            color: Color32,
        }

        let mut tris_out: Vec<GpuTri> = Vec::new();
        for obj in objects.iter().filter(|o| o.visible) {
            let fast = obj.transform.to_fast();
            let obj_color = obj.color;
            let batch: Vec<GpuTri> = obj
                .mesh
                .triangles
                .par_iter()
                .filter_map(|t| {
                    let v0 = fast.apply_point(t.v0);
                    let v1 = fast.apply_point(t.v1);
                    let v2 = fast.apply_point(t.v2);
                    let normal = v1.sub(v0).cross(v2.sub(v0)).normalized();
                    let cx = (v0.x + v1.x + v2.x) * (1.0 / 3.0);
                    let cy = (v0.y + v1.y + v2.y) * (1.0 / 3.0);
                    let cz = (v0.z + v1.z + v2.z) * (1.0 / 3.0);
                    let view_dir = Vec3::new(eye.x - cx, eye.y - cy, eye.z - cz).normalized();
                    if normal.dot(view_dir) < -0.02 {
                        return None;
                    }
                    let (p0, d0) = proj.project(v0)?;
                    let (mut p1, d1) = proj.project(v1)?;
                    let (mut p2, d2) = proj.project(v2)?;
                    let cross = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
                    if cross.abs() < 0.05 {
                        return None;
                    }
                    if cross < 0.0 {
                        std::mem::swap(&mut p1, &mut p2);
                    }
                    let key_dot = normal.dot(light_key).max(0.0);
                    let rim_dot = normal.dot(light_rim).max(0.0);
                    let shade = (0.28 + 0.56 * key_dot + 0.16 * rim_dot).clamp(0.20, 1.04);
                    let base = if show_overhangs && normal.z < overhang_cos {
                        [245u8, 158u8, 11u8]
                    } else {
                        obj_color
                    };
                    let color = Color32::from_rgb(
                        (base[0] as f32 * shade).min(255.0) as u8,
                        (base[1] as f32 * shade).min(255.0) as u8,
                        (base[2] as f32 * shade).min(255.0) as u8,
                    );
                    Some(GpuTri {
                        p0,
                        p1,
                        p2,
                        depth: (d0 + d1 + d2) * (1.0 / 3.0),
                        color,
                    })
                })
                .collect();
            tris_out.extend(batch);
        }

        tris_out.sort_unstable_by(|a, b| {
            b.depth
                .partial_cmp(&a.depth)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut gpu_mesh = egui::Mesh::default();
        gpu_mesh.vertices.reserve(tris_out.len() * 3);
        gpu_mesh.indices.reserve(tris_out.len() * 3);
        for t in &tris_out {
            let base = gpu_mesh.vertices.len() as u32;
            gpu_mesh.colored_vertex(t.p0, t.color);
            gpu_mesh.colored_vertex(t.p1, t.color);
            gpu_mesh.colored_vertex(t.p2, t.color);
            gpu_mesh.add_triangle(base, base + 1, base + 2);
        }
        painter.add(Shape::mesh(gpu_mesh));
    } else if vp.render_style == RenderStyle::Shaded {
        // Idle crisp pixel-exact Z-buffered software rasterizer (cached: 0.0 ms on repeat frames).
        let w = (rect.width().round() as usize).clamp(64, 1440);
        let h = (rect.height().round() as usize).clamp(64, 1000);
        let key = compute_raster_key(w, h, camera, objects, vp, overhang_threshold_deg);

        if vp.raster_cache.texture.is_none() || vp.raster_cache.last_key != key {
            let pixel_count = w * h;
            vp.raster_cache.z_buf.clear();
            vp.raster_cache.z_buf.resize(pixel_count, f32::INFINITY);
            vp.raster_cache.pixels.clear();
            vp.raster_cache.pixels.resize(pixel_count, Color32::TRANSPARENT);

            let raster_rect = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
            let proj = camera.projector(raster_rect);
            let wf = w as f32;
            let hf = h as f32;
            let overhang_cos = -(overhang_threshold_deg.clamp(1.0, 89.0).to_radians().cos());
            let show_overhangs = vp.show_overhangs;

            struct RasterTri {
                p0: Pos2,
                p1: Pos2,
                p2: Pos2,
                d0: f32,
                d1: f32,
                d2: f32,
                area: f32,
                color: Color32,
                min_x: usize,
                max_x: usize,
                min_y: usize,
                max_y: usize,
            }

            let mut projected: Vec<RasterTri> = Vec::new();
            for obj in objects.iter().filter(|o| o.visible) {
                let fast = obj.transform.to_fast();
                let obj_color = obj.color;
                let obj_tris: Vec<RasterTri> = obj
                    .mesh
                    .triangles
                    .par_iter()
                    .filter_map(|t| {
                        let v0 = fast.apply_point(t.v0);
                        let v1 = fast.apply_point(t.v1);
                        let v2 = fast.apply_point(t.v2);
                        let normal = v1.sub(v0).cross(v2.sub(v0)).normalized();
                        let cx = (v0.x + v1.x + v2.x) * (1.0 / 3.0);
                        let cy = (v0.y + v1.y + v2.y) * (1.0 / 3.0);
                        let cz = (v0.z + v1.z + v2.z) * (1.0 / 3.0);
                        let view_dir = Vec3::new(eye.x - cx, eye.y - cy, eye.z - cz).normalized();
                        if normal.dot(view_dir) < -0.02 {
                            return None;
                        }
                        let (p0, d0) = proj.project(v0)?;
                        let (p1, d1) = proj.project(v1)?;
                        let (p2, d2) = proj.project(v2)?;

                        let min_x_f = p0.x.min(p1.x).min(p2.x);
                        let max_x_f = p0.x.max(p1.x).max(p2.x);
                        let min_y_f = p0.y.min(p1.y).min(p2.y);
                        let max_y_f = p0.y.max(p1.y).max(p2.y);
                        if max_x_f < 0.0 || min_x_f >= wf || max_y_f < 0.0 || min_y_f >= hf {
                            return None;
                        }
                        let area =
                            (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
                        if area.abs() < 1e-4 {
                            return None;
                        }

                        let key_dot = normal.dot(light_key).max(0.0);
                        let rim_dot = normal.dot(light_rim).max(0.0);
                        let half_vec = light_key.add(view_dir).normalized();
                        let spec = normal.dot(half_vec).max(0.0).powi(18) * 0.22;
                        let shade = (0.28 + 0.56 * key_dot + 0.16 * rim_dot).clamp(0.20, 1.04);
                        let base = if show_overhangs && normal.z < overhang_cos {
                            [245u8, 158u8, 11u8]
                        } else {
                            obj_color
                        };
                        let spec_add = spec * 255.0;
                        let color = Color32::from_rgb(
                            (base[0] as f32 * shade + spec_add).min(255.0) as u8,
                            (base[1] as f32 * shade + spec_add).min(255.0) as u8,
                            (base[2] as f32 * shade + spec_add).min(255.0) as u8,
                        );

                        Some(RasterTri {
                            p0,
                            p1,
                            p2,
                            d0,
                            d1,
                            d2,
                            area,
                            color,
                            min_x: min_x_f.floor().max(0.0) as usize,
                            max_x: (max_x_f.ceil() as usize).min(w - 1),
                            min_y: min_y_f.floor().max(0.0) as usize,
                            max_y: (max_y_f.ceil() as usize).min(h - 1),
                        })
                    })
                    .collect();
                projected.extend(obj_tris);
            }

            let z_buf = &mut vp.raster_cache.z_buf;
            let pixels = &mut vp.raster_cache.pixels;
            for rt in &projected {
                let p0 = rt.p0;
                let p1 = rt.p1;
                let p2 = rt.p2;
                let inv_area = 1.0 / rt.area;
                let sign = if rt.area > 0.0 { 1.0_f32 } else { -1.0_f32 };
                let a12 = p1.y - p2.y;
                let b12 = p2.x - p1.x;
                let a20 = p2.y - p0.y;
                let b20 = p0.x - p2.x;
                let a01 = p0.y - p1.y;
                let b01 = p1.x - p0.x;

                let start_x = rt.min_x as f32 + 0.5;
                let start_y = rt.min_y as f32 + 0.5;
                let mut w0_row =
                    (p2.x - p1.x) * (start_y - p1.y) - (p2.y - p1.y) * (start_x - p1.x);
                let mut w1_row =
                    (p0.x - p2.x) * (start_y - p2.y) - (p0.y - p2.y) * (start_x - p2.x);
                let mut w2_row =
                    (p1.x - p0.x) * (start_y - p0.y) - (p1.y - p0.y) * (start_x - p0.x);

                for py in rt.min_y..=rt.max_y {
                    let mut w0 = w0_row;
                    let mut w1 = w1_row;
                    let mut w2 = w2_row;
                    let row_off = py * w;
                    for px in rt.min_x..=rt.max_x {
                        if (w0 * sign) >= -1e-4 && (w1 * sign) >= -1e-4 && (w2 * sign) >= -1e-4 {
                            let depth = (w0 * rt.d0 + w1 * rt.d1 + w2 * rt.d2) * inv_area;
                            let idx = row_off + px;
                            if depth < z_buf[idx] {
                                z_buf[idx] = depth;
                                pixels[idx] = rt.color;
                            }
                        }
                        w0 += a12;
                        w1 += a20;
                        w2 += a01;
                    }
                    w0_row += b12;
                    w1_row += b20;
                    w2_row += b01;
                }
            }

            let image = ColorImage {
                size: [w, h],
                pixels: vp.raster_cache.pixels.clone(),
            };
            match &mut vp.raster_cache.texture {
                Some(tex) => tex.set(image, TextureOptions::LINEAR),
                None => {
                    vp.raster_cache.texture = Some(ctx.load_texture(
                        "viewport_3d_zbuffer",
                        image,
                        TextureOptions::LINEAR,
                    ));
                }
            }
            vp.raster_cache.last_key = key;
        }

        if let Some(tex) = &vp.raster_cache.texture {
            painter.image(
                tex.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    } else {
        // Wireframe and X-Ray vector modes (also render every triangle with zero stride holes)
        struct DrawTri {
            pts: [Pos2; 3],
            depth: f32,
            fill: Color32,
            edge: Color32,
        }

        let mut draw_list: Vec<DrawTri> = Vec::new();
        for obj in objects.iter().filter(|o| o.visible) {
            let tris = obj.world_triangles();
            for tri in &tris {
                let (Some((p0, d0)), Some((mut p1, d1)), Some((mut p2, d2))) = (
                    camera.project(tri.v0, rect),
                    camera.project(tri.v1, rect),
                    camera.project(tri.v2, rect),
                ) else {
                    continue;
                };
                let cross2d = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
                if cross2d.abs() < 0.25 {
                    continue;
                }
                if cross2d < 0.0 {
                    std::mem::swap(&mut p1, &mut p2);
                }
                let depth = (d0 + d1 + d2) / 3.0;
                let key_dot = tri.normal.dot(light_key).max(0.0);
                let rim_dot = tri.normal.dot(light_rim).max(0.0);
                let shade = (0.30 + 0.56 * key_dot + 0.16 * rim_dot).clamp(0.22, 1.05);
                let base = if vp.show_overhangs && tri.is_overhang(overhang_threshold_deg) {
                    [245u8, 158u8, 11u8]
                } else {
                    obj.color
                };
                let r = (base[0] as f32 * shade).min(255.0) as u8;
                let g = (base[1] as f32 * shade).min(255.0) as u8;
                let b = (base[2] as f32 * shade).min(255.0) as u8;
                let alpha = if vp.render_style == RenderStyle::XRay { 90 } else { 24 };
                draw_list.push(DrawTri {
                    pts: [p0, p1, p2],
                    depth,
                    fill: Color32::from_rgba_unmultiplied(r, g, b, alpha),
                    edge: Color32::from_rgba_unmultiplied(r, g, b, 185),
                });
            }
        }

        if vp.render_style == RenderStyle::Wireframe {
            for t in &draw_list {
                let st = Stroke::new(0.8_f32, t.edge);
                painter.line_segment([t.pts[0], t.pts[1]], st);
                painter.line_segment([t.pts[1], t.pts[2]], st);
                painter.line_segment([t.pts[2], t.pts[0]], st);
            }
        } else {
            draw_list.sort_by(|a, b| {
                b.depth
                    .partial_cmp(&a.depth)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let mut gpu_mesh = egui::Mesh::default();
            gpu_mesh.vertices.reserve(draw_list.len() * 3);
            gpu_mesh.indices.reserve(draw_list.len() * 3);
            for t in &draw_list {
                let base = gpu_mesh.vertices.len() as u32;
                gpu_mesh.colored_vertex(t.pts[0], t.fill);
                gpu_mesh.colored_vertex(t.pts[1], t.fill);
                gpu_mesh.colored_vertex(t.pts[2], t.fill);
                gpu_mesh.add_triangle(base, base + 1, base + 2);
            }
            painter.add(Shape::mesh(gpu_mesh));
        }
    }

    // Selection bounding box & technical dimension tags for selected object
    if let Some(sel) = objects.iter().find(|o| Some(o.id) == selected_id && o.visible) {
        let b = sel.world_bounds();
        let size = b.size();
        if size.x > 0.1 {
            draw_selection_bbox(painter, rect, camera, b, tokens);
        }
    }
}

fn draw_selection_bbox(
    painter: &Painter,
    rect: Rect,
    camera: &Camera3D,
    b: Bounds,
    tokens: &ThemeTokens,
) {
    let corners = [
        Vec3::new(b.min.x, b.min.y, b.min.z),
        Vec3::new(b.max.x, b.min.y, b.min.z),
        Vec3::new(b.max.x, b.max.y, b.min.z),
        Vec3::new(b.min.x, b.max.y, b.min.z),
        Vec3::new(b.min.x, b.min.y, b.max.z),
        Vec3::new(b.max.x, b.min.y, b.max.z),
        Vec3::new(b.max.x, b.max.y, b.max.z),
        Vec3::new(b.min.x, b.max.y, b.max.z),
    ];
    let edges = [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    let accent_dim = Color32::from_rgba_unmultiplied(
        tokens.accent.r(),
        tokens.accent.g(),
        tokens.accent.b(),
        140,
    );
    for (i, j) in edges {
        if let (Some((p0, _)), Some((p1, _))) = (
            camera.project(corners[i], rect),
            camera.project(corners[j], rect),
        ) {
            painter.line_segment([p0, p1], Stroke::new(1.0_f32, accent_dim));
        }
    }

    let size = b.size();
    if let Some((top_pt, _)) = camera.project(
        Vec3::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5, b.max.z + 7.0),
        rect,
    ) {
        let label = format!("{:.1} × {:.1} × {:.1} mm", size.x, size.y, size.z);
        let bg_rect = Rect::from_center_size(top_pt, vec2(156.0, 20.0));
        painter.rect_filled(bg_rect, CornerRadius::same(4), tokens.vp_hud_bg);
        painter.rect_stroke(
            bg_rect,
            CornerRadius::same(4),
            Stroke::new(1.0_f32, tokens.border_subtle),
            egui::StrokeKind::Inside,
        );
        painter.text(
            top_pt,
            Align2::CENTER_CENTER,
            label,
            FontId::monospace(12.0),
            tokens.vp_hud_text,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_preview_key(
    w: usize,
    h: usize,
    camera: &Camera3D,
    slice: &SliceResult,
    max_layer: usize,
    vp: &ViewportSettings,
    is_dragging: bool,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    w.hash(&mut hasher);
    h.hash(&mut hasher);
    camera.yaw.to_bits().hash(&mut hasher);
    camera.pitch.to_bits().hash(&mut hasher);
    camera.distance.to_bits().hash(&mut hasher);
    camera.target.x.to_bits().hash(&mut hasher);
    camera.target.y.to_bits().hash(&mut hasher);
    camera.target.z.to_bits().hash(&mut hasher);
    camera.orthographic.hash(&mut hasher);
    slice.layers.len().hash(&mut hasher);
    slice.total_gcode_lines.hash(&mut hasher);
    slice.total_filament_mm.to_bits().hash(&mut hasher);
    max_layer.hash(&mut hasher);
    vp.current_move_frac.to_bits().hash(&mut hasher);
    (vp.preview_scheme as u8).hash(&mut hasher);
    vp.feature_visible.hash(&mut hasher);
    is_dragging.hash(&mut hasher);
    hasher.finish()
}

/// Fast edge-function Z-buffered triangle rasterizer for volumetric 3D toolpath beads.
#[inline]
#[allow(clippy::too_many_arguments)]
fn rasterize_tri_z(
    pixels: &mut [Color32],
    z_buf: &mut [f32],
    w: usize,
    h: usize,
    p0: Pos2,
    d0: f32,
    mut p1: Pos2,
    mut d1: f32,
    mut p2: Pos2,
    mut d2: f32,
    color: Color32,
) {
    let mut area = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
    if area.abs() < 1e-4 {
        return;
    }
    if area < 0.0 {
        std::mem::swap(&mut p1, &mut p2);
        std::mem::swap(&mut d1, &mut d2);
        area = -area;
    }
    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as i32;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min((w as f32) - 1.0) as i32;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as i32;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min((h as f32) - 1.0) as i32;
    if min_x > max_x || min_y > max_y {
        return;
    }
    let inv_area = 1.0 / area;
    let e12_dx = p2.x - p1.x;
    let e12_dy = p2.y - p1.y;
    let e20_dx = p0.x - p2.x;
    let e20_dy = p0.y - p2.y;
    let e01_dx = p1.x - p0.x;
    let e01_dy = p1.y - p0.y;

    for iy in min_y..=max_y {
        let py = iy as f32 + 0.5;
        let row_off = iy as usize * w;
        for ix in min_x..=max_x {
            let px = ix as f32 + 0.5;
            let w0 = e12_dx * (py - p1.y) - e12_dy * (px - p1.x);
            if w0 < -1e-4 {
                continue;
            }
            let w1 = e20_dx * (py - p2.y) - e20_dy * (px - p2.x);
            if w1 < -1e-4 {
                continue;
            }
            let w2 = e01_dx * (py - p0.y) - e01_dy * (px - p0.x);
            if w2 < -1e-4 {
                continue;
            }
            let depth = (w0 * d0 + w1 * d1 + w2 * d2) * inv_area;
            let idx = row_off + ix as usize;
            if depth < z_buf[idx] {
                z_buf[idx] = depth;
                pixels[idx] = color;
            }
        }
    }
}

#[inline]
fn shade_rgb(base: Color32, factor: f32) -> Color32 {
    let f = factor.clamp(0.18, 1.15);
    Color32::from_rgb(
        ((base.r() as f32 * f).round()).clamp(0.0, 255.0) as u8,
        ((base.g() as f32 * f).round()).clamp(0.0, 255.0) as u8,
        ((base.b() as f32 * f).round()).clamp(0.0, 255.0) as u8,
    )
}

/// Rasterize one solid 3D extrusion bead (top ribbon + camera-facing shaded vertical wall)
/// into the cached Z-buffer so outer walls cleanly occlude interior walls/infill like OrcaSlicer.
#[inline]
#[allow(clippy::too_many_arguments)]
fn rasterize_extrusion_bead_z(
    pixels: &mut [Color32],
    z_buf: &mut [f32],
    w: usize,
    h: usize,
    proj: &CameraProjector,
    from: crate::slicer::Pt2,
    to: crate::slicer::Pt2,
    z_top: f32,
    layer_height: f32,
    seg_width: f32,
    base_color: Color32,
    layer_idx: usize,
    depth_bias: f32,
) {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-6 {
        return;
    }
    let inv_len = 1.0 / len_sq.sqrt();
    let tx = dx * inv_len;
    let ty = dy * inv_len;
    let px = -ty;
    let py = tx;

    // Slight overlap (0.54w, 1.08h) guarantees watertight solid plastic walls with zero pinholes
    let hw = (seg_width * 0.54).clamp(0.18, 0.48);
    let z_bot = (z_top - layer_height * 1.08).max(0.0);

    let mid = Vec3::new(
        (from.x + to.x) * 0.5,
        (from.y + to.y) * 0.5,
        (z_top + z_bot) * 0.5,
    );
    let vx = proj.eye.x - mid.x;
    let vy = proj.eye.y - mid.y;
    let side_sign = if vx * px + vy * py >= 0.0 { 1.0_f32 } else { -1.0_f32 };
    let sx = px * side_sign * hw;
    let sy = py * side_sign * hw;

    // Project 4 top corners + 2 bottom corners on the camera-facing side
    let (Some((a_out, da_out)), Some((a_in, da_in)), Some((b_out, db_out)), Some((b_in, db_in))) = (
        proj.project(Vec3::new(from.x + sx, from.y + sy, z_top)),
        proj.project(Vec3::new(from.x - sx, from.y - sy, z_top)),
        proj.project(Vec3::new(to.x + sx, to.y + sy, z_top)),
        proj.project(Vec3::new(to.x - sx, to.y - sy, z_top)),
    ) else {
        return;
    };
    let (Some((mut a_bot, da_bot)), Some((mut b_bot, db_bot))) = (
        proj.project(Vec3::new(from.x + sx, from.y + sy, z_bot)),
        proj.project(Vec3::new(to.x + sx, to.y + sy, z_bot)),
    ) else {
        return;
    };

    // Quick viewport frustum reject
    let wf = w as f32;
    let hf = h as f32;
    if (a_out.x < -4.0 && b_out.x < -4.0 && a_in.x < -4.0 && b_in.x < -4.0)
        || (a_out.x > wf + 4.0 && b_out.x > wf + 4.0 && a_in.x > wf + 4.0 && b_in.x > wf + 4.0)
        || (a_out.y < -4.0 && b_out.y < -4.0 && a_bot.y < -4.0 && b_bot.y < -4.0)
        || (a_out.y > hf + 4.0 && b_out.y > hf + 4.0 && a_bot.y > hf + 4.0 && b_bot.y > hf + 4.0)
    {
        return;
    }

    // Studio 3-point directional lighting (key upper-front-left + soft fill + subtle layer groove)
    let layer_mod = if layer_idx % 2 == 0 { 1.02_f32 } else { 0.96_f32 };
    let nx = px * side_sign;
    let ny = py * side_sign;
    let nz = 0.24_f32;
    let n_inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
    let nx = nx * n_inv;
    let ny = ny * n_inv;
    let nz = nz * n_inv;

    let key = (nx * 0.42 - ny * 0.56 + nz * 0.71).max(0.0);
    let fill = (-nx * 0.64 + ny * 0.46 + nz * 0.61).max(0.0);
    let side_color = shade_rgb(base_color, (0.36 + 0.54 * key + 0.18 * fill) * layer_mod);
    let top_color = shade_rgb(base_color, 0.94 * layer_mod);

    // Guarantee minimum 1.35px vertical screen height on side wall so zoomed-out layers stay solid
    if (a_bot.y - a_out.y).abs() < 1.35 {
        a_bot.y = a_out.y + 1.35;
    }
    if (b_bot.y - b_out.y).abs() < 1.35 {
        b_bot.y = b_out.y + 1.35;
    }

    // 1. Camera-facing vertical side wall (2 tris)
    rasterize_tri_z(
        pixels,
        z_buf,
        w,
        h,
        a_out,
        da_out + depth_bias,
        b_out,
        db_out + depth_bias,
        b_bot,
        db_bot + depth_bias,
        side_color,
    );
    rasterize_tri_z(
        pixels,
        z_buf,
        w,
        h,
        a_out,
        da_out + depth_bias,
        b_bot,
        db_bot + depth_bias,
        a_bot,
        da_bot + depth_bias,
        side_color,
    );

    // 2. Top horizontal extrusion surface (2 tris)
    rasterize_tri_z(
        pixels,
        z_buf,
        w,
        h,
        a_out,
        da_out + depth_bias,
        a_in,
        da_in + depth_bias,
        b_in,
        db_in + depth_bias,
        top_color,
    );
    rasterize_tri_z(
        pixels,
        z_buf,
        w,
        h,
        a_out,
        da_out + depth_bias,
        b_in,
        db_in + depth_bias,
        b_out,
        db_out + depth_bias,
        top_color,
    );
}

/// Fast Z-buffered line rasterizer into the cached Preview texture buffer.
#[inline]
#[allow(clippy::too_many_arguments)]
fn rasterize_line_z(
    pixels: &mut [Color32],
    z_buf: &mut [f32],
    w: usize,
    h: usize,
    p0: Pos2,
    d0: f32,
    p1: Pos2,
    d1: f32,
    color: Color32,
    thick: bool,
) {
    let wf = w as f32;
    let hf = h as f32;
    if (p0.x < 0.0 && p1.x < 0.0)
        || (p0.x >= wf && p1.x >= wf)
        || (p0.y < 0.0 && p1.y < 0.0)
        || (p0.y >= hf && p1.y >= hf)
    {
        return;
    }
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let steps = dx.abs().max(dy.abs()).ceil().clamp(1.0, 2000.0) as i32;
    let inv_steps = 1.0 / steps as f32;
    let sx = dx * inv_steps;
    let sy = dy * inv_steps;
    let sd = (d1 - d0) * inv_steps;
    let mut x = p0.x;
    let mut y = p0.y;
    let mut d = d0;
    let wi = w as i32;
    let hi = h as i32;

    for _ in 0..=steps {
        let ix = x as i32;
        let iy = y as i32;
        if ix >= 0 && ix < wi && iy >= 0 && iy < hi {
            let idx = iy as usize * w + ix as usize;
            if d < z_buf[idx] {
                z_buf[idx] = d;
                pixels[idx] = color;
            }
            if thick {
                if ix + 1 < wi {
                    let idx2 = idx + 1;
                    if d < z_buf[idx2] {
                        z_buf[idx2] = d;
                        pixels[idx2] = color;
                    }
                }
                if iy + 1 < hi {
                    let idx3 = idx + w;
                    if d < z_buf[idx3] {
                        z_buf[idx3] = d;
                        pixels[idx3] = color;
                    }
                }
            }
        }
        x += sx;
        y += sy;
        d += sd;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_sliced_toolpaths(
    ctx: &egui::Context,
    painter: &Painter,
    rect: Rect,
    camera: &Camera3D,
    slice: &SliceResult,
    vp: &mut ViewportSettings,
    is_dragging: bool,
    tokens: &ThemeTokens,
) {
    if slice.layers.is_empty() {
        return;
    }
    let max_layer = vp.current_layer.min(slice.layers.len() - 1);
    let max_speed = slice.peak_speed_mm_s.max(50.0);
    let max_flow = slice.peak_flow_mm3_s.max(5.0);

    // Ultra-fast GPU batched quad-mesh path while actively orbiting/zooming Preview (120 FPS, zero texture upload)
    if is_dragging {
        let proj = camera.projector(rect);
        let total_segs: usize = slice.layers[..=max_layer]
            .iter()
            .map(|l| l.segments.len())
            .sum();
        let stride = if total_segs > 90_000 {
            4
        } else if total_segs > 45_000 {
            3
        } else if total_segs > 20_000 {
            2
        } else {
            1
        };

        let mut gpu_mesh = egui::Mesh::default();
        let push_quad = |mesh: &mut egui::Mesh, p0: Pos2, p1: Pos2, half_w: f32, c: Color32| {
            let dx = p1.x - p0.x;
            let dy = p1.y - p0.y;
            let len_sq = dx * dx + dy * dy;
            if len_sq < 0.09 {
                return;
            }
            let inv_len = half_w / len_sq.sqrt();
            let nx = -dy * inv_len;
            let ny = dx * inv_len;
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(pos2(p0.x + nx, p0.y + ny), c);
            mesh.colored_vertex(pos2(p0.x - nx, p0.y - ny), c);
            mesh.colored_vertex(pos2(p1.x - nx, p1.y - ny), c);
            mesh.colored_vertex(pos2(p1.x + nx, p1.y + ny), c);
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        };

        for li in (0..max_layer).step_by(stride) {
            let layer = &slice.layers[li];
            let lz = layer.z;
            for seg in &layer.segments {
                // During active orbit, draw outer shell/surface/support on lower layers so interior
                // walls/infill don't bleed through and orbiting stays 120 FPS.
                if matches!(
                    seg.kind,
                    FeatureKind::Travel
                        | FeatureKind::InnerWall
                        | FeatureKind::SparseInfill
                        | FeatureKind::SolidInfill
                ) || !is_feature_visible(seg.kind, &vp.feature_visible)
                {
                    continue;
                }
                let (Some((p0, _)), Some((p1, _))) = (
                    proj.project(Vec3::new(seg.from.x, seg.from.y, lz)),
                    proj.project(Vec3::new(seg.to.x, seg.to.y, lz)),
                ) else {
                    continue;
                };
                let base = segment_color(
                    seg.kind,
                    seg.speed_mm_s,
                    seg.flow_mm3_s,
                    layer.layer_height,
                    vp.preview_scheme,
                    max_speed,
                    max_flow,
                );
                let dx = seg.to.x - seg.from.x;
                let dy = seg.to.y - seg.from.y;
                let len = (dx * dx + dy * dy).sqrt().max(1e-4);
                let nx = -dy / len;
                let ny = dx / len;
                let shade = 0.55 + 0.40 * (nx * 0.42 - ny * 0.56).abs();
                let c = shade_rgb(base, shade);
                push_quad(&mut gpu_mesh, p0, p1, 1.05, c);
            }
        }

        let active_layer = &slice.layers[max_layer];
        let seg_limit = ((active_layer.segments.len() as f32
            * vp.current_move_frac.clamp(0.02, 1.0))
        .ceil() as usize)
            .min(active_layer.segments.len());
        let az = active_layer.z;
        for seg in active_layer.segments.iter().take(seg_limit) {
            if !is_feature_visible(seg.kind, &vp.feature_visible) {
                continue;
            }
            let (Some((p0, _)), Some((p1, _))) = (
                proj.project(Vec3::new(seg.from.x, seg.from.y, az)),
                proj.project(Vec3::new(seg.to.x, seg.to.y, az)),
            ) else {
                continue;
            };
            let c = segment_color(
                seg.kind,
                seg.speed_mm_s,
                seg.flow_mm3_s,
                active_layer.layer_height,
                vp.preview_scheme,
                max_speed,
                max_flow,
            );
            let hw = if seg.kind == FeatureKind::Travel { 0.45 } else { 1.15 };
            push_quad(&mut gpu_mesh, p0, p1, hw, c);
        }

        painter.add(Shape::mesh(gpu_mesh));
    } else {
    // Idle cached offscreen Z-buffered Preview renderer: 0.0 ms on repeat frames, true 3D occlusion!
    let w = (rect.width().round() as usize).clamp(64, 1440);
    let h = (rect.height().round() as usize).clamp(64, 1000);
    let key = compute_preview_key(w, h, camera, slice, max_layer, vp, false);

    if vp.preview_cache.texture.is_none() || vp.preview_cache.last_key != key {
        let pixel_count = w * h;
        vp.preview_cache.z_buf.clear();
        vp.preview_cache.z_buf.resize(pixel_count, f32::INFINITY);
        vp.preview_cache.pixels.clear();
        vp.preview_cache.pixels.resize(pixel_count, Color32::TRANSPARENT);

        let raster_rect = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
        let proj = camera.projector(raster_rect);
        let z_buf = &mut vp.preview_cache.z_buf;
        let pixels = &mut vp.preview_cache.pixels;

        // Render EVERY layer (stride = 1) as solid volumetric 3D beads when idle!
        for li in 0..max_layer {
            let layer = &slice.layers[li];
            let lz = layer.z;
            let lh = layer.layer_height.max(0.06);
            for seg in &layer.segments {
                if seg.kind == FeatureKind::Travel
                    || !is_feature_visible(seg.kind, &vp.feature_visible)
                {
                    continue;
                }
                let base = segment_color(
                    seg.kind,
                    seg.speed_mm_s,
                    seg.flow_mm3_s,
                    lh,
                    vp.preview_scheme,
                    max_speed,
                    max_flow,
                );
                let seg_w = (seg.flow_mm3_s / (seg.speed_mm_s.max(1.0) * lh)).clamp(0.36, 0.85);
                // Slight depth bias on interior features so they never z-fight through OuterWall
                let depth_bias = match seg.kind {
                    FeatureKind::InnerWall
                    | FeatureKind::SparseInfill
                    | FeatureKind::SolidInfill => 0.25,
                    _ => 0.0,
                };
                rasterize_extrusion_bead_z(
                    pixels,
                    z_buf,
                    w,
                    h,
                    &proj,
                    seg.from,
                    seg.to,
                    lz,
                    lh,
                    seg_w,
                    base,
                    li,
                    depth_bias,
                );
            }
        }

        // Active top cut layer up to current_move_frac (solid volumetric beads with crisp top bias)
        let active_layer = &slice.layers[max_layer];
        let seg_limit = ((active_layer.segments.len() as f32
            * vp.current_move_frac.clamp(0.02, 1.0))
        .ceil() as usize)
            .min(active_layer.segments.len());
        let az = active_layer.z;
        let alh = active_layer.layer_height.max(0.06);

        for seg in active_layer.segments.iter().take(seg_limit) {
            if !is_feature_visible(seg.kind, &vp.feature_visible) {
                continue;
            }
            let c = segment_color(
                seg.kind,
                seg.speed_mm_s,
                seg.flow_mm3_s,
                alh,
                vp.preview_scheme,
                max_speed,
                max_flow,
            );
            if seg.kind == FeatureKind::Travel {
                if let (Some((p0, d0)), Some((p1, d1))) = (
                    proj.project(Vec3::new(seg.from.x, seg.from.y, az)),
                    proj.project(Vec3::new(seg.to.x, seg.to.y, az)),
                ) {
                    rasterize_line_z(pixels, z_buf, w, h, p0, d0 - 0.20, p1, d1 - 0.20, c, false);
                }
            } else {
                let seg_w = (seg.flow_mm3_s / (seg.speed_mm_s.max(1.0) * alh)).clamp(0.36, 0.85);
                rasterize_extrusion_bead_z(
                    pixels,
                    z_buf,
                    w,
                    h,
                    &proj,
                    seg.from,
                    seg.to,
                    az,
                    alh,
                    seg_w,
                    c,
                    max_layer,
                    -0.18,
                );
            }
        }

        let image = ColorImage {
            size: [w, h],
            pixels: vp.preview_cache.pixels.clone(),
        };
        match &mut vp.preview_cache.texture {
            Some(tex) => tex.set(image, TextureOptions::LINEAR),
            None => {
                vp.preview_cache.texture = Some(ctx.load_texture(
                    "viewport_preview_toolpaths",
                    image,
                    TextureOptions::LINEAR,
                ));
            }
        }
        vp.preview_cache.last_key = key;
    }

    if let Some(tex) = &vp.preview_cache.texture {
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    }

    // Glowing brass/cobalt printhead nozzle marker at current active segment tip
    let active_layer = &slice.layers[max_layer];
    let seg_limit = ((active_layer.segments.len() as f32
        * vp.current_move_frac.clamp(0.02, 1.0))
    .ceil() as usize)
        .min(active_layer.segments.len());
    if let Some(last_seg) = active_layer
        .segments
        .iter()
        .take(seg_limit)
        .rev()
        .find(|s| is_feature_visible(s.kind, &vp.feature_visible))
    {
        if let Some((tip, _)) =
            camera.project(Vec3::new(last_seg.to.x, last_seg.to.y, active_layer.z), rect)
        {
            let cone_top_l = pos2(tip.x - 6.0, tip.y - 16.0);
            let cone_top_r = pos2(tip.x + 6.0, tip.y - 16.0);
            painter.add(Shape::convex_polygon(
                vec![tip, cone_top_l, cone_top_r],
                Color32::from_rgb(245, 190, 66),
                Stroke::new(1.2_f32, tokens.bg_app),
            ));
            painter.circle_stroke(tip, 5.5, Stroke::new(1.5_f32, tokens.accent));
        }
    }
}

fn is_feature_visible(k: FeatureKind, vis: &[bool; FEATURE_COUNT]) -> bool {
    vis[k.index()]
}

fn segment_color(
    kind: FeatureKind,
    speed: f32,
    flow: f32,
    lh: f32,
    scheme: PreviewColorScheme,
    max_speed: f32,
    max_flow: f32,
) -> Color32 {
    if kind == FeatureKind::Travel {
        let rgb = kind.color_rgb();
        return Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 145);
    }
    match scheme {
        PreviewColorScheme::LineType => {
            let rgb = kind.color_rgb();
            Color32::from_rgb(rgb[0], rgb[1], rgb[2])
        }
        PreviewColorScheme::Speed => heatmap_color((speed / max_speed).clamp(0.0, 1.0)),
        PreviewColorScheme::VolumetricFlow => heatmap_color((flow / max_flow).clamp(0.0, 1.0)),
        PreviewColorScheme::LayerHeight => heatmap_color(((lh - 0.08) / 0.24).clamp(0.0, 1.0)),
    }
}

fn heatmap_color(t: f32) -> Color32 {
    if t < 0.33 {
        lerp_color(Color32::from_rgb(37, 99, 235), Color32::from_rgb(34, 197, 94), t * 3.0)
    } else if t < 0.66 {
        lerp_color(Color32::from_rgb(34, 197, 94), Color32::from_rgb(250, 204, 21), (t - 0.33) * 3.0)
    } else {
        lerp_color(Color32::from_rgb(250, 204, 21), Color32::from_rgb(239, 68, 68), (t - 0.66) * 3.0)
    }
}

/// SolidCraft-style Axis View orientation gizmo + snap pills in the top-right corner.
fn draw_axis_view_widget(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    camera: &mut Camera3D,
    tokens: &ThemeTokens,
) {
    let widget_rect = Rect::from_min_size(pos2(rect.right() - 142.0, rect.top() + 12.0), vec2(130.0, 96.0));
    painter.rect_filled(widget_rect, CornerRadius::same(8), tokens.vp_hud_bg);
    painter.rect_stroke(
        widget_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, tokens.border_subtle),
        egui::StrokeKind::Inside,
    );

    // 3D projected orientation axes inside upper half of widget
    let center = pos2(widget_rect.center().x, widget_rect.top() + 34.0);
    let (_, right, up, _) = camera.basis();
    let arm = 21.0;
    for (axis, color, lbl) in [
        (Vec3::new(1.0, 0.0, 0.0), Color32::from_rgb(239, 83, 80), "X"),
        (Vec3::new(0.0, 1.0, 0.0), Color32::from_rgb(46, 204, 113), "Y"),
        (Vec3::new(0.0, 0.0, 1.0), Color32::from_rgb(68, 138, 255), "Z"),
    ] {
        let sx = axis.dot(right) * arm;
        let sy = -axis.dot(up) * arm;
        let tip = pos2(center.x + sx, center.y + sy);
        painter.line_segment([center, tip], Stroke::new(2.0_f32, color));
        painter.circle_filled(tip, 6.0, color);
        painter.text(tip, Align2::CENTER_CENTER, lbl, FontId::monospace(10.0), Color32::WHITE);
    }
    painter.circle_filled(center, 2.5, tokens.vp_hud_text);

    // Compact clickable orientation snap buttons at bottom of widget
    let btn_rect = Rect::from_min_max(
        pos2(widget_rect.left() + 6.0, widget_rect.bottom() - 26.0),
        pos2(widget_rect.right() - 6.0, widget_rect.bottom() - 5.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(btn_rect));
    child.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.spacing_mut().button_padding = vec2(4.0, 2.0);
        if ui.small_button("Iso").clicked() {
            camera.snap_iso();
        }
        if ui.small_button("Top").clicked() {
            camera.snap_top();
        }
        if ui.small_button("Fnt").clicked() {
            camera.snap_front();
        }
        if ui.small_button("Rgt").clicked() {
            camera.snap_right();
        }
    });
}

/// SolidCraft-style floating bottom navigation pill bar inside the viewport.
fn draw_bottom_nav_bar(
    ui: &mut Ui,
    rect: Rect,
    camera: &mut Camera3D,
    vp: &mut ViewportSettings,
    objects: &[SceneObject],
    tokens: &ThemeTokens,
) {
    let bar_w: f32 = 456.0;
    let bar_h: f32 = 32.0;
    let bar_rect = Rect::from_center_size(
        pos2(rect.center().x, rect.bottom() - 24.0),
        vec2(bar_w.min(rect.width() - 24.0), bar_h),
    );
    let painter = ui.painter();
    painter.rect_filled(bar_rect, CornerRadius::same(16), tokens.vp_hud_bg);
    painter.rect_stroke(
        bar_rect,
        CornerRadius::same(16),
        Stroke::new(1.0_f32, tokens.border_subtle),
        egui::StrokeKind::Inside,
    );

    let inner = bar_rect.shrink2(vec2(10.0, 4.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    child.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if nav_pill_btn(
            ui,
            if camera.orthographic { "Ortho" } else { "Persp" },
            camera.orthographic,
            tokens,
        ) {
            camera.orthographic = !camera.orthographic;
        }
        if nav_pill_btn(ui, "Fit", false, tokens) {
            let mut b = Bounds::empty();
            for o in objects.iter().filter(|o| o.visible) {
                let ob = o.world_bounds();
                b.expand(ob.min);
                b.expand(ob.max);
            }
            if b.min.is_finite() {
                camera.fit_bounds(b);
            } else {
                camera.target = Vec3::new(0.0, 0.0, 20.0);
                camera.distance = 270.0;
            }
        }
        if nav_pill_btn(ui, vp.render_style.label(), vp.render_style != RenderStyle::Shaded, tokens) {
            vp.render_style = vp.render_style.next();
        }
        if nav_pill_btn(ui, "Grid", vp.show_grid, tokens) {
            vp.show_grid = !vp.show_grid;
        }
        if nav_pill_btn(ui, "Rulers", vp.show_rulers, tokens) {
            vp.show_rulers = !vp.show_rulers;
        }
        if nav_pill_btn(ui, "Overhang", vp.show_overhangs, tokens) {
            vp.show_overhangs = !vp.show_overhangs;
        }
        if nav_pill_btn(ui, vp.viewport_theme.label(), vp.viewport_theme != ViewportTheme::FollowUi, tokens) {
            vp.viewport_theme = vp.viewport_theme.next();
        }
    });
}

fn nav_pill_btn(ui: &mut Ui, label: &str, active: bool, tokens: &ThemeTokens) -> bool {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(12.5)
            .color(if active {
                tokens.accent_text
            } else {
                tokens.vp_hud_text
            }),
    )
    .fill(if active {
        tokens.accent
    } else {
        Color32::TRANSPARENT
    })
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(10));
    ui.add(btn).clicked()
}

/// Sleek top-left HUD card showing live slicing speed, print time, filament, and cost.
fn draw_telemetry_hud(
    painter: &Painter,
    rect: Rect,
    slice: Option<&SliceResult>,
    objects: &[SceneObject],
    preview_mode: bool,
    tokens: &ThemeTokens,
) {
    let hud_w = 222.0;
    let hud_h = if slice.is_some() { 104.0 } else { 58.0 };
    let hud_rect = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.top() + 12.0),
        vec2(hud_w, hud_h),
    );
    painter.rect_filled(hud_rect, CornerRadius::same(8), tokens.vp_hud_bg);
    painter.rect_stroke(
        hud_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, tokens.border_subtle),
        egui::StrokeKind::Inside,
    );

    let x = hud_rect.left() + 12.0;
    let mut y = hud_rect.top() + 12.0;

    if let Some(s) = slice {
        let title = if preview_mode {
            "TOOLPATH PREVIEW"
        } else {
            "SLICE READY"
        };
        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            title,
            FontId::monospace(11.0),
            tokens.success,
        );
        painter.text(
            pos2(hud_rect.right() - 12.0, y),
            Align2::RIGHT_TOP,
            format!("{:.1} ms ({}T)", s.slice_duration_ms, s.threads_used),
            FontId::monospace(11.0),
            tokens.accent,
        );
        y += 18.0;

        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            SliceResult::format_duration(s.total_time_s),
            FontId::proportional(19.0),
            tokens.vp_hud_text,
        );
        painter.text(
            pos2(hud_rect.right() - 12.0, y + 4.0),
            Align2::RIGHT_TOP,
            format!("{} layers", s.layers.len()),
            FontId::monospace(12.0),
            tokens.vp_hud_muted,
        );
        y += 27.0;

        painter.line_segment(
            [pos2(x, y), pos2(hud_rect.right() - 12.0, y)],
            Stroke::new(1.0_f32, tokens.border_subtle),
        );
        y += 8.0;

        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            format!(
                "Filament: {:.1} g  ({:.2} m)",
                s.total_filament_g,
                s.total_filament_mm / 1000.0
            ),
            FontId::proportional(12.5),
            tokens.vp_hud_text,
        );
        y += 16.0;
        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            format!(
                "Cost: ${:.2}  •  Peak {:.1} mm³/s",
                s.estimated_cost, s.peak_flow_mm3_s
            ),
            FontId::proportional(12.0),
            tokens.vp_hud_muted,
        );
    } else {
        let total_tris: usize = objects.iter().map(|o| o.mesh.triangles.len()).sum();
        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            "BUILD PLATE",
            FontId::monospace(11.0),
            tokens.accent,
        );
        y += 17.0;
        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            format!("{} objects  •  {} tris", objects.len(), total_tris),
            FontId::proportional(13.5),
            tokens.vp_hud_text,
        );
    }
}

/// Floating Preview layer scrubber along the right margin of the 3D viewport.
fn draw_preview_layer_scrubber(
    ui: &mut Ui,
    rect: Rect,
    slice: &SliceResult,
    vp: &mut ViewportSettings,
    tokens: &ThemeTokens,
) {
    let max_idx = slice.layers.len().saturating_sub(1);
    vp.current_layer = vp.current_layer.min(max_idx);

    let panel_rect = Rect::from_min_max(
        pos2(rect.right() - 62.0, rect.top() + 118.0),
        pos2(rect.right() - 12.0, rect.bottom() - 66.0),
    );
    if panel_rect.height() < 110.0 {
        return;
    }

    let active_z = slice.layers[vp.current_layer].z;
    {
        let painter = ui.painter();
        painter.rect_filled(panel_rect, CornerRadius::same(8), tokens.vp_hud_bg);
        painter.rect_stroke(
            panel_rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, tokens.border_subtle),
            egui::StrokeKind::Inside,
        );
        painter.text(
            pos2(panel_rect.center().x, panel_rect.top() + 14.0),
            Align2::CENTER_CENTER,
            format!("L{}", vp.current_layer + 1),
            FontId::monospace(12.5),
            tokens.accent,
        );
        painter.text(
            pos2(panel_rect.center().x, panel_rect.top() + 28.0),
            Align2::CENTER_CENTER,
            format!("{active_z:.1}m"),
            FontId::monospace(10.5),
            tokens.vp_hud_muted,
        );
    }

    let slider_rect = Rect::from_min_max(
        pos2(panel_rect.left() + 8.0, panel_rect.top() + 40.0),
        pos2(panel_rect.right() - 8.0, panel_rect.bottom() - 34.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(slider_rect));
    child.vertical_centered(|ui| {
        ui.spacing_mut().slider_width = (slider_rect.height() - 8.0).max(40.0);
        ui.add(
            egui::Slider::new(&mut vp.current_layer, 0..=max_idx)
                .vertical()
                .show_value(false),
        );
    });

    // Play / Pause animation toggle at bottom of scrubber
    let play_rect = Rect::from_center_size(
        pos2(panel_rect.center().x, panel_rect.bottom() - 18.0),
        vec2(26.0, 22.0),
    );
    let resp = ui.allocate_rect(play_rect, Sense::click());
    if resp.clicked() {
        vp.playing = !vp.playing;
    }
    let btn_fill = if vp.playing {
        tokens.accent
    } else {
        tokens.bg_card
    };
    let painter = ui.painter();
    painter.rect_filled(play_rect, CornerRadius::same(5), btn_fill);
    draw_icon(
        painter,
        play_rect.shrink(4.0),
        if vp.playing { Icon::Pause } else { Icon::Play },
        if vp.playing {
            tokens.accent_text
        } else {
            tokens.vp_hud_text
        },
    );
}

/// Render a crisp pixel-exact Z-buffered isometric CAD preview thumbnail for Start-screen sample cards.
pub fn render_mesh_thumbnail(
    mesh: &crate::mesh::Mesh,
    w: usize,
    h: usize,
    base_rgb: [u8; 3],
    bg_rgb: [u8; 3],
    grid_rgb: [u8; 3],
) -> ColorImage {
    let mut z_buf = vec![f32::INFINITY; w * h];
    let mut pixels = vec![Color32::from_rgb(bg_rgb[0], bg_rgb[1], bg_rgb[2]); w * h];

    // Subtle isometric drafting grid on background (matching SolidCraft sample cards)
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let d1 = (x as i32 + (y as i32) * 2).rem_euclid(26);
            let d2 = (x as i32 - (y as i32) * 2).rem_euclid(26);
            if d1 == 0 || d2 == 0 {
                pixels[row + x] = Color32::from_rgb(grid_rgb[0], grid_rgb[1], grid_rgb[2]);
            }
        }
    }

    let size = mesh.bounds.size();
    let max_dim = size.x.max(size.y).max(size.z).max(15.0);
    let mut cam = Camera3D {
        yaw: -0.68,
        pitch: 0.48,
        distance: max_dim * 2.15,
        target: mesh.bounds.center(),
        orthographic: false,
    };
    cam.target.z = mesh.bounds.center().z * 0.96;

    let (eye, _, _, _) = cam.basis();
    let light_key = Vec3::new(-0.48, -0.58, 0.82).normalized();
    let light_rim = Vec3::new(0.62, 0.52, 0.30).normalized();
    let raster_rect = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
    let wf = w as f32;
    let hf = h as f32;

    for tri in &mesh.triangles {
        let center = tri.centroid();
        let view_dir = eye.sub(center).normalized();
        if tri.normal.dot(view_dir) < -0.02 {
            continue;
        }
        let (Some((p0, d0)), Some((p1, d1)), Some((p2, d2))) = (
            cam.project(tri.v0, raster_rect),
            cam.project(tri.v1, raster_rect),
            cam.project(tri.v2, raster_rect),
        ) else {
            continue;
        };
        let min_x_f = p0.x.min(p1.x).min(p2.x);
        let max_x_f = p0.x.max(p1.x).max(p2.x);
        let min_y_f = p0.y.min(p1.y).min(p2.y);
        let max_y_f = p0.y.max(p1.y).max(p2.y);
        if max_x_f < 0.0 || min_x_f >= wf || max_y_f < 0.0 || min_y_f >= hf {
            continue;
        }
        let area = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
        if area.abs() < 1e-4 {
            continue;
        }
        let inv_area = 1.0 / area;

        let key_dot = tri.normal.dot(light_key).max(0.0);
        let rim_dot = tri.normal.dot(light_rim).max(0.0);
        let half_vec = light_key.add(view_dir).normalized();
        let spec = tri.normal.dot(half_vec).max(0.0).powi(18) * 0.25;
        let shade = (0.28 + 0.58 * key_dot + 0.16 * rim_dot).clamp(0.22, 1.04);
        let spec_add = spec * 255.0;

        let color = Color32::from_rgb(
            (base_rgb[0] as f32 * shade + spec_add).min(255.0) as u8,
            (base_rgb[1] as f32 * shade + spec_add).min(255.0) as u8,
            (base_rgb[2] as f32 * shade + spec_add).min(255.0) as u8,
        );

        let min_x = min_x_f.floor().max(0.0) as usize;
        let max_x = (max_x_f.ceil() as usize).min(w - 1);
        let min_y = min_y_f.floor().max(0.0) as usize;
        let max_y = (max_y_f.ceil() as usize).min(h - 1);

        let a12 = p1.y - p2.y;
        let b12 = p2.x - p1.x;
        let a20 = p2.y - p0.y;
        let b20 = p0.x - p2.x;
        let a01 = p0.y - p1.y;
        let b01 = p1.x - p0.x;

        let start_x = min_x as f32 + 0.5;
        let start_y = min_y as f32 + 0.5;
        let mut w0_row = (p2.x - p1.x) * (start_y - p1.y) - (p2.y - p1.y) * (start_x - p1.x);
        let mut w1_row = (p0.x - p2.x) * (start_y - p2.y) - (p0.y - p2.y) * (start_x - p2.x);
        let mut w2_row = (p1.x - p0.x) * (start_y - p0.y) - (p1.y - p0.y) * (start_x - p0.x);

        let sign = if area > 0.0 { 1.0_f32 } else { -1.0_f32 };
        for py in min_y..=max_y {
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let row_off = py * w;
            for px in min_x..=max_x {
                if (w0 * sign) >= -1e-4 && (w1 * sign) >= -1e-4 && (w2 * sign) >= -1e-4 {
                    let depth = (w0 * d0 + w1 * d1 + w2 * d2) * inv_area;
                    let idx = row_off + px;
                    if depth < z_buf[idx] {
                        z_buf[idx] = depth;
                        pixels[idx] = color;
                    }
                }
                w0 += a12;
                w1 += a20;
                w2 += a01;
            }
            w0_row += b12;
            w1_row += b20;
            w2_row += b01;
        }
    }

    ColorImage {
        size: [w, h],
        pixels,
    }
}

/// Render embedded PNG thumbnails for all visible objects on the build plate at the exact
/// resolutions supported by `printer`'s firmware/screen (Klipper, Bambu, Prusa, Marlin).
pub fn render_plate_gcode_thumbnails(
    objects: &[SceneObject],
    printer: &crate::profiles::PrinterProfile,
) -> Vec<crate::slicer::GcodeThumbnail> {
    let mut combined_tris = Vec::new();
    let mut color = [79u8, 156u8, 249u8];
    for obj in objects.iter().filter(|o| o.visible) {
        color = obj.color;
        combined_tris.extend(obj.world_triangles());
    }
    let Ok(mesh) = crate::mesh::Mesh::from_triangles(combined_tris) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    let is_colpic = matches!(
        printer.thumbnail_format,
        crate::profiles::ThumbnailFormat::ColPic
    );
    let (bg_top, bg_bot) = if is_colpic {
        ([0, 0, 0], [0, 0, 0])
    } else {
        ([20, 26, 38], [30, 38, 54])
    };
    for &(w, h) in printer.best_thumbnail_sizes() {
        let img = render_mesh_thumbnail(&mesh, w as usize, h as usize, color, bg_top, bg_bot);
        let mut rgba = Vec::with_capacity(img.pixels.len() * 4);
        for c in &img.pixels {
            rgba.extend_from_slice(&c.to_srgba_unmultiplied());
        }
        if let Some(png_bytes) = crate::slicer::encode_rgba_to_png(w, h, &rgba) {
            out.push(crate::slicer::GcodeThumbnail {
                width: w,
                height: h,
                png_bytes,
                rgba,
            });
        }
    }
    out
}
