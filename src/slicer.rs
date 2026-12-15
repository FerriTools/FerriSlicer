use std::f32::consts::PI;
use std::fmt::Write as FmtWrite;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use rayon::prelude::*;

use crate::mesh::{Bounds, SceneObject, Triangle};
use crate::profiles::{
    AdhesionType, BrimType, CalibrationHook, CounterboreBridging, DraftShieldMode, FilamentProfile,
    FuzzySkinMode, FuzzySkinNoise, GcodeFlavor, InfillPattern, IroningPattern, LabelObjectsMode,
    PrinterProfile, ProcessProfile, ScarfSeamMode, SeamPosition, SkirtType, SlicingMode,
    SupportInterfacePattern, SupportIroningPattern, SupportPattern, SupportStyle, ThumbnailFormat,
    WallGenerator, WallOrder,
};
use crate::support::SupportPlan;

/// 2D point in build-plate coordinates (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt2 {
    pub x: f32,
    pub y: f32,
}

impl Pt2 {
    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn dist(self, o: Self) -> f32 {
        let dx = self.x - o.x;
        let dy = self.y - o.y;
        (dx * dx + dy * dy).sqrt()
    }

    #[inline]
    pub fn dist_sq(self, o: Self) -> f32 {
        let dx = self.x - o.x;
        let dy = self.y - o.y;
        dx * dx + dy * dy
    }
}

/// Total number of `FeatureKind` categories.
pub const FEATURE_COUNT: usize = 12;

/// Classification of a toolpath segment (matches OrcaSlicer Preview feature colors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureKind {
    OuterWall,
    InnerWall,
    OverhangWall,
    SparseInfill,
    SolidInfill,
    TopSurface,
    BottomSurface,
    Bridge,
    SkirtBrim,
    Support,
    SupportInterface,
    Travel,
}

impl FeatureKind {
    pub const ALL: [Self; FEATURE_COUNT] = [
        Self::OuterWall,
        Self::InnerWall,
        Self::OverhangWall,
        Self::SparseInfill,
        Self::SolidInfill,
        Self::TopSurface,
        Self::BottomSurface,
        Self::Bridge,
        Self::SkirtBrim,
        Self::Support,
        Self::SupportInterface,
        Self::Travel,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::OuterWall => 0,
            Self::InnerWall => 1,
            Self::OverhangWall => 2,
            Self::SparseInfill => 3,
            Self::SolidInfill => 4,
            Self::TopSurface => 5,
            Self::BottomSurface => 6,
            Self::Bridge => 7,
            Self::SkirtBrim => 8,
            Self::Support => 9,
            Self::SupportInterface => 10,
            Self::Travel => 11,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OuterWall => "Outer wall",
            Self::InnerWall => "Inner wall",
            Self::OverhangWall => "Overhang wall",
            Self::SparseInfill => "Sparse infill",
            Self::SolidInfill => "Internal solid",
            Self::TopSurface => "Top surface",
            Self::BottomSurface => "Bottom surface",
            Self::Bridge => "Bridge",
            Self::SkirtBrim => "Skirt / Brim",
            Self::Support => "Support",
            Self::SupportInterface => "Support interface",
            Self::Travel => "Travel",
        }
    }

    pub fn gcode_type(self) -> &'static str {
        match self {
            Self::OuterWall => "Outer wall",
            Self::InnerWall => "Inner wall",
            Self::OverhangWall => "Overhang wall",
            Self::SparseInfill => "Sparse infill",
            Self::SolidInfill => "Internal solid infill",
            Self::TopSurface => "Top surface",
            Self::BottomSurface => "Bottom surface",
            Self::Bridge => "Bridge",
            Self::SkirtBrim => "Skirt",
            Self::Support => "Support",
            Self::SupportInterface => "Support interface",
            Self::Travel => "Travel",
        }
    }

    /// Clean high-contrast engineering color for Preview rendering.
    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            Self::OuterWall => [238, 108, 28],        // Rich OrcaSlicer orange
            Self::InnerWall => [248, 198, 24],        // Warm yellow
            Self::OverhangWall => [37, 99, 235],      // Royal blue (OrcaSlicer overhang)
            Self::SparseInfill => [214, 58, 52],      // Deep signal red
            Self::SolidInfill => [156, 78, 236],      // Violet
            Self::TopSurface => [224, 54, 48],        // OrcaSlicer crimson top surface
            Self::BottomSurface => [124, 106, 224],   // Indigo bottom surface
            Self::Bridge => [59, 130, 246],           // Bridge blue
            Self::SkirtBrim => [34, 197, 94],         // Emerald green
            Self::Support => [16, 185, 129],          // Teal support
            Self::SupportInterface => [52, 211, 153], // Bright mint support interface
            Self::Travel => [96, 165, 250],           // Light cobalt travel
        }
    }

    pub fn is_extrusion(self) -> bool {
        self != Self::Travel
    }
}

/// A single linear toolhead movement within a sliced layer.
#[derive(Debug, Clone, Copy)]
pub struct ToolpathSegment {
    pub from: Pt2,
    pub to: Pt2,
    pub kind: FeatureKind,
    pub speed_mm_s: f32,
    pub flow_mm3_s: f32,
    pub e_delta_mm: f32,
    pub time_s: f32,
    /// When true, travel stays inside infill and suppresses retraction (`reduce_infill_retraction`).
    pub no_retract: bool,
}

/// One complete horizontal slice at height `z`.
#[derive(Debug, Clone)]
pub struct SlicedLayer {
    pub index: usize,
    pub z: f32,
    pub layer_height: f32,
    pub segments: Vec<ToolpathSegment>,
    pub layer_time_s: f32,
    pub filament_mm: f32,
    pub custom_gcode_note: Option<String>,
}

/// Breakdown of time & filament per feature category.
#[derive(Debug, Clone, Copy, Default)]
pub struct FeatureStats {
    pub time_s: f32,
    pub filament_mm: f32,
    pub segment_count: usize,
}

/// Complete output of a multi-threaded slice job.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SliceResult {
    pub layers: Vec<SlicedLayer>,
    pub slice_duration_ms: f64,
    pub threads_used: usize,
    pub total_time_s: f32,
    pub total_filament_mm: f32,
    pub total_filament_g: f32,
    pub estimated_cost: f32,
    pub peak_flow_mm3_s: f32,
    pub peak_speed_mm_s: f32,
    pub feature_stats: [FeatureStats; FEATURE_COUNT],
    pub gcode_preview_lines: Vec<String>,
    pub total_gcode_lines: usize,
    pub warnings: Vec<String>,
}

impl SliceResult {
    pub fn format_duration(seconds: f32) -> String {
        let total = seconds.max(0.0).round() as u64;
        let h = total / 3600;
        let m = (total % 3600) / 60;
        let s = total % 60;
        if h > 0 {
            format!("{h}h {m:02}m {s:02}s")
        } else if m > 0 {
            format!("{m}m {s:02}s")
        } else {
            format!("{s}s")
        }
    }
}

/// Shared lock-free progress and cancellation handle for background slicing.
#[derive(Debug, Clone)]
pub struct SliceProgress {
    pub completed_layers: Arc<AtomicUsize>,
    pub total_layers: Arc<AtomicUsize>,
    /// 0 = Preparing mesh, 1 = Generating supports, 2 = Slicing layers, 3 = Finalizing
    pub stage: Arc<AtomicU8>,
    pub cancel: Arc<AtomicBool>,
}

impl SliceProgress {
    pub fn new() -> Self {
        Self {
            completed_layers: Arc::new(AtomicUsize::new(0)),
            total_layers: Arc::new(AtomicUsize::new(0)),
            stage: Arc::new(AtomicU8::new(0)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn stage_label(&self) -> &'static str {
        match self.stage.load(Ordering::Relaxed) {
            0 => "Preparing geometry...",
            1 => "Generating supports...",
            2 => "Slicing layers...",
            _ => "Finalizing toolpaths...",
        }
    }

    pub fn fraction(&self) -> f32 {
        let stage = self.stage.load(Ordering::Relaxed);
        let total = self.total_layers.load(Ordering::Relaxed);
        let done = self.completed_layers.load(Ordering::Relaxed);
        match stage {
            0 => 0.04,
            1 => 0.12,
            2 => {
                if total == 0 {
                    0.15
                } else {
                    0.15 + 0.80 * (done as f32 / total as f32).clamp(0.0, 1.0)
                }
            }
            _ => 0.97,
        }
    }
}

/// Execute a full parallel slice across all visible objects on the build plate.
pub fn slice_plate(
    objects: &[SceneObject],
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    calibration: &CalibrationHook,
) -> SliceResult {
    let progress = SliceProgress::new();
    slice_plate_with_progress(objects, printer, filament, process, calibration, &progress)
        .unwrap_or_else(|| SliceResult {
            layers: Vec::new(),
            slice_duration_ms: 0.0,
            threads_used: rayon::current_num_threads(),
            total_time_s: 0.0,
            total_filament_mm: 0.0,
            total_filament_g: 0.0,
            estimated_cost: 0.0,
            peak_flow_mm3_s: 0.0,
            peak_speed_mm_s: 0.0,
            feature_stats: [FeatureStats::default(); FEATURE_COUNT],
            gcode_preview_lines: vec!["; Cancelled".to_string()],
            total_gcode_lines: 1,
            warnings: Vec::new(),
        })
}

/// Execute a parallel slice with live progress reporting and cooperative cancellation.
/// Returns `None` if cancelled via `progress.cancel`.
pub fn slice_plate_with_progress(
    objects: &[SceneObject],
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    calibration: &CalibrationHook,
    progress: &SliceProgress,
) -> Option<SliceResult> {
    let start = Instant::now();
    let mut warnings = Vec::new();
    progress.stage.store(0, Ordering::Relaxed);

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    // Gather all world-space triangles and compute overall Z bounds.
    let mut all_tris: Vec<Triangle> = Vec::new();
    let mut bounds = Bounds::empty();
    for obj in objects.iter().filter(|o| o.visible) {
        if progress.cancel.load(Ordering::Relaxed) {
            return None;
        }
        let tris = obj.world_triangles();
        for t in &tris {
            bounds.expand(t.v0);
            bounds.expand(t.v1);
            bounds.expand(t.v2);
        }
        all_tris.extend(tris);
    }

    let half_x = printer.build_volume.x * 0.5;
    let half_y = printer.build_volume.y * 0.5;
    if bounds.min.is_finite()
        && (bounds.min.x < -half_x - 0.1
            || bounds.max.x > half_x + 0.1
            || bounds.min.y < -half_y - 0.1
            || bounds.max.y > half_y + 0.1
            || bounds.max.z > printer.build_volume.z + 0.1)
    {
        warnings.push("Object exceeds printer build volume!".to_string());
    }

    if all_tris.is_empty() || !bounds.max.z.is_finite() || bounds.max.z <= 0.01 {
        return Some(SliceResult {
            layers: Vec::new(),
            slice_duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            threads_used: rayon::current_num_threads(),
            total_time_s: 0.0,
            total_filament_mm: 0.0,
            total_filament_g: 0.0,
            estimated_cost: 0.0,
            peak_flow_mm3_s: 0.0,
            peak_speed_mm_s: 0.0,
            feature_stats: [FeatureStats::default(); FEATURE_COUNT],
            gcode_preview_lines: vec!["; No visible objects on plate".to_string()],
            total_gcode_lines: 1,
            warnings,
        });
    }

    // Build layer Z heights cleanly:
    // - `print_z` is the physical nozzle height (top of layer: `first_h` for layer 0, then `+ layer_h`).
    // - `slice_z` is the mid-layer intersection plane (`print_z - lh * 0.5`).
    let first_h = process.first_layer_height.clamp(0.05, 0.6);
    let layer_h = process.layer_height.clamp(0.04, 0.6);

    // If multi-layer Raft is configured (`raft_layers > 0`), lift all model geometry above
    // the sacrificial raft platform + `raft_contact_z` gap.
    if process.raft_layers > 0 {
        let raft_z_offset = first_h
            + (process.raft_layers.saturating_sub(1) as f32) * layer_h
            + process.raft_contact_z.clamp(0.0, 0.5);
        for t in &mut all_tris {
            t.v0.z += raft_z_offset;
            t.v1.z += raft_z_offset;
            t.v2.z += raft_z_offset;
        }
        bounds.min.z += raft_z_offset;
        bounds.max.z += raft_z_offset;
    }
    let mut layer_specs: Vec<(usize, f32, f32, f32)> = Vec::new();
    let mut print_z = first_h;
    let mut idx = 0usize;
    while (print_z - layer_h * 0.5) < bounds.max.z && idx < 4000 {
        let h = if idx == 0 { first_h } else { layer_h };
        let slice_z = (print_z - h * 0.5).max(0.01);
        layer_specs.push((idx, slice_z, print_z, h));
        print_z += layer_h;
        idx += 1;
    }
    let total_layers = layer_specs.len();
    progress.total_layers.store(total_layers, Ordering::Relaxed);

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    // Precompute per-triangle Z min/max for fast rejection in parallel layer slicing.
    let tri_z_bounds: Vec<(f32, f32)> = all_tris
        .iter()
        .map(|t| {
            let zmin = t.v0.z.min(t.v1.z).min(t.v2.z);
            let zmax = t.v0.z.max(t.v1.z).max(t.v2.z);
            (zmin, zmax)
        })
        .collect();

    // Pass 1 (parallel): Extract & stitch 2D contours for all layers so supports, bridges,
    // overhangs, and intermediate top/bottom shells can inspect neighboring layers accurately.
    let res_tol = process.resolution_mm.clamp(0.002, 0.08);
    let all_contours: Vec<Vec<Vec<Pt2>>> = layer_specs
        .par_iter()
        .map(|&(_layer_idx, slice_z, _print_z, _lh)| {
            if progress.cancel.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let mut raw_segs: Vec<(Pt2, Pt2)> = Vec::new();
            for (tri, &(zmin, zmax)) in all_tris.iter().zip(tri_z_bounds.iter()) {
                if slice_z < zmin || slice_z > zmax || (zmax - zmin) < 1e-6 {
                    continue;
                }
                if let Some(seg) = intersect_triangle_z(tri, slice_z) {
                    if seg.0.dist_sq(seg.1) > 1e-8 {
                        raw_segs.push(seg);
                    }
                }
            }
            let mut stitched = stitch_contours(&raw_segs, res_tol);
            if process.slicing_mode == SlicingMode::CloseHoles {
                stitched.retain(|p| signed_area_2d(p) >= 0.0);
            }
            stitched
        })
        .collect();

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    let layer_print_zs: Vec<f32> = layer_specs.iter().map(|&(_, _, pz, _)| pz).collect();

    progress.stage.store(1, Ordering::Relaxed);
    let support_plan = SupportPlan::build_with_layers(
        &all_tris,
        &bounds,
        &all_contours,
        &layer_print_zs,
        process,
        layer_h,
    );

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    let fil_area = PI * (filament.diameter_mm * 0.5).powi(2);

    progress.stage.store(2, Ordering::Relaxed);
    // Pass 2 (parallel): Generate walls, top/bottom shells, bridges, infill, and supports.
    let layers: Vec<SlicedLayer> = layer_specs
        .par_iter()
        .map(|&(layer_idx, _slice_z, print_z, lh)| {
            if progress.cancel.load(Ordering::Relaxed) {
                return SlicedLayer {
                    index: layer_idx,
                    z: print_z,
                    layer_height: lh,
                    segments: Vec::new(),
                    layer_time_s: 0.0,
                    filament_mm: 0.0,
                    custom_gcode_note: None,
                };
            }
            let layer = slice_single_layer(
                layer_idx,
                total_layers,
                print_z,
                lh,
                &bounds,
                &all_contours,
                &support_plan,
                printer,
                filament,
                process,
                calibration,
                fil_area,
            );
            progress.completed_layers.fetch_add(1, Ordering::Relaxed);
            layer
        })
        .collect();

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    progress.stage.store(3, Ordering::Relaxed);

    // Aggregate statistics across all layers.
    let mut total_time_s = 0.0_f32;
    let mut total_filament_mm = 0.0_f32;
    let mut peak_flow = 0.0_f32;
    let mut peak_speed = 0.0_f32;
    let mut feature_stats = [FeatureStats::default(); FEATURE_COUNT];

    for layer in &layers {
        total_time_s += layer.layer_time_s;
        total_filament_mm += layer.filament_mm;
        for seg in &layer.segments {
            let fi = seg.kind.index();
            feature_stats[fi].time_s += seg.time_s;
            feature_stats[fi].filament_mm += seg.e_delta_mm;
            feature_stats[fi].segment_count += 1;
            if seg.kind.is_extrusion() {
                peak_flow = peak_flow.max(seg.flow_mm3_s);
                peak_speed = peak_speed.max(seg.speed_mm_s);
            }
        }
    }

    let total_filament_g = (total_filament_mm * fil_area / 1000.0) * filament.density_g_cm3;
    let estimated_cost = (total_filament_g / 1000.0) * filament.cost_per_kg;

    if support_plan.has_overhangs && !process.enable_support {
        warnings.push("Overhangs detected — consider enabling supports.".to_string());
    }
    if filament.abrasive && !printer.nozzle_type.handles_abrasive() {
        warnings.push(format!(
            "Abrasive filament ({}) on {} nozzle — Hardened Steel recommended.",
            filament.display_name(),
            printer.nozzle_type.label()
        ));
    }
    if filament.needs_enclosure && !printer.enclosed {
        warnings.push(format!(
            "{} recommends an enclosed chamber ({} is open-frame).",
            filament.material, printer.name
        ));
    }

    let mut result = SliceResult {
        layers,
        slice_duration_ms: start.elapsed().as_secs_f64() * 1000.0,
        threads_used: rayon::current_num_threads(),
        total_time_s,
        total_filament_mm,
        total_filament_g,
        estimated_cost,
        peak_flow_mm3_s: peak_flow,
        peak_speed_mm_s: peak_speed,
        feature_stats,
        gcode_preview_lines: Vec::new(),
        total_gcode_lines: 0,
        warnings,
    };

    // Build compact header + first-layer G-code preview snippet for the inspector.
    let preview = generate_gcode_snippet(&result, printer, filament, process, 0, 120);
    let est_lines: usize = result.layers.iter().map(|l| l.segments.len() + 6).sum::<usize>() + 48;
    result.gcode_preview_lines = preview;
    result.total_gcode_lines = est_lines;
    Some(result)
}

/// Procedural Fuzzy Skin displacement along outward 2D edge normals.
fn apply_fuzzy_skin(
    poly: &[Pt2],
    thickness: f32,
    point_dist: f32,
    noise: FuzzySkinNoise,
    z: f32,
) -> Vec<Pt2> {
    let n = poly.len();
    if n < 3 || thickness < 0.01 {
        return poly.to_vec();
    }
    let step = point_dist.clamp(0.2, 4.0);
    let amp = thickness.clamp(0.02, 1.5);
    let mut out = Vec::with_capacity(n * 2);

    let eval_noise = |x: f32, y: f32, z: f32| -> f32 {
        match noise {
            FuzzySkinNoise::Classic => {
                let h = ((x * 12.9898 + y * 78.233 + z * 37.719).sin() * 43_758.547).fract();
                (h * 2.0 - 1.0).clamp(-1.0, 1.0)
            }
            FuzzySkinNoise::Perlin => {
                let v = (x * 0.9 + z * 0.7).sin() * (y * 0.9 - z * 0.5).cos()
                    + 0.5 * (x * 2.1 - y * 1.7 + z * 1.3).sin();
                (v / 1.5).clamp(-1.0, 1.0)
            }
            FuzzySkinNoise::Billow => {
                let v = ((x * 1.1 + z * 0.8).sin() * (y * 1.1 + z * 0.6).cos()).abs();
                v * 2.0 - 1.0
            }
            FuzzySkinNoise::Ridged => {
                let v = 1.0 - ((x * 1.1 + z * 0.8).sin() * (y * 1.1 - z * 0.6).cos()).abs();
                v * 2.0 - 1.0
            }
        }
    };

    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            continue;
        }
        let nx = dy / len;
        let ny = -dx / len;
        let sub = ((len / step).ceil() as usize).clamp(1, 64);
        for s in 0..sub {
            let t = s as f32 / sub as f32;
            let px = a.x + dx * t;
            let py = a.y + dy * t;
            let disp = eval_noise(px, py, z) * amp;
            out.push(Pt2::new(px + nx * disp, py + ny * disp));
        }
    }
    if out.len() >= 3 {
        out
    } else {
        poly.to_vec()
    }
}

fn rotate_for_seam(
    poly: &[Pt2],
    seam: SeamPosition,
    cursor: Pt2,
    layer_idx: usize,
    stagger_step: usize,
) -> Vec<Pt2> {
    let n = poly.len();
    if n < 3 {
        return poly.to_vec();
    }
    let base_idx = match seam {
        SeamPosition::Aligned => {
            // Consistent back-left corner alignment (max y, then min x)
            poly.iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    (a.y - a.x * 0.15)
                        .partial_cmp(&(b.y - b.x * 0.15))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
                .unwrap_or(0)
        }
        SeamPosition::Back => poly
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
            .unwrap_or(0),
        SeamPosition::Nearest => poly
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.dist_sq(cursor)
                    .partial_cmp(&b.dist_sq(cursor))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
            .unwrap_or(0),
        SeamPosition::Random => (layer_idx.wrapping_mul(2_654_435_761)) % n,
    };
    let start_idx = (base_idx + stagger_step * (n / 4).max(1)) % n;
    let mut out = Vec::with_capacity(n);
    out.extend_from_slice(&poly[start_idx..]);
    out.extend_from_slice(&poly[..start_idx]);
    out
}

/// Route a travel move along the interior of an outer contour when `avoid_crossing_wall` is enabled
/// and the straight line crosses outside the model silhouette.
fn route_travel_avoid_wall(
    from: Pt2,
    to: Pt2,
    contours: &[Vec<Pt2>],
    max_detour: f32,
) -> Option<Vec<Pt2>> {
    let direct = from.dist(to);
    if direct < 1.5 {
        return None;
    }
    // Check if straight line stays inside model contours (sample 3 interior points)
    let mut crosses_out = false;
    for &t in &[0.25_f32, 0.5, 0.75] {
        let p = Pt2::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        if !point_in_contours(p, contours) {
            crosses_out = true;
            break;
        }
    }
    if !crosses_out {
        return None;
    }
    // Find an outer CCW contour containing or near both endpoints
    let outer = contours
        .iter()
        .filter(|c| signed_area_2d(c) > 4.0)
        .min_by(|a, b| {
            let da = a.iter().map(|p| p.dist_sq(from)).fold(f32::INFINITY, f32::min);
            let db = b.iter().map(|p| p.dist_sq(from)).fold(f32::INFINITY, f32::min);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })?;
    let inset = offset_polygon(outer, -0.8);
    let ring = if inset.len() >= 4 { &inset } else { outer };
    let n = ring.len();
    let i_from = ring
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.dist_sq(from)
                .partial_cmp(&b.dist_sq(from))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)?;
    let i_to = ring
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.dist_sq(to)
                .partial_cmp(&b.dist_sq(to))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)?;
    if i_from == i_to {
        return None;
    }

    // Compare forward vs backward walk around `ring`
    let mut fwd = Vec::new();
    let mut fwd_len = 0.0_f32;
    let mut idx = i_from;
    fwd.push(ring[idx]);
    while idx != i_to {
        let next = (idx + 1) % n;
        fwd_len += ring[idx].dist(ring[next]);
        idx = next;
        fwd.push(ring[idx]);
    }

    let mut bwd = Vec::new();
    let mut bwd_len = 0.0_f32;
    idx = i_from;
    bwd.push(ring[idx]);
    while idx != i_to {
        let prev = (idx + n - 1) % n;
        bwd_len += ring[idx].dist(ring[prev]);
        idx = prev;
        bwd.push(ring[idx]);
    }

    let (best_path, best_len) = if fwd_len <= bwd_len {
        (fwd, fwd_len)
    } else {
        (bwd, bwd_len)
    };
    if max_detour > 0.1 && best_len > direct + max_detour {
        return None;
    }
    let mut full = Vec::with_capacity(best_path.len() + 2);
    full.push(from);
    full.extend(best_path);
    full.push(to);
    Some(full)
}

#[allow(clippy::too_many_arguments)]
fn slice_single_layer(
    layer_idx: usize,
    total_layers: usize,
    z: f32,
    lh: f32,
    model_bounds: &Bounds,
    all_contours: &[Vec<Vec<Pt2>>],
    support_plan: &SupportPlan,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    calibration: &CalibrationHook,
    fil_area: f32,
) -> SlicedLayer {
    let contours = all_contours
        .get(layer_idx)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let prev_contours = layer_idx
        .checked_sub(1)
        .and_then(|i| all_contours.get(i))
        .map(Vec::as_slice);
    let next_contours = all_contours.get(layer_idx + 1).map(Vec::as_slice);

    // 1. Determine calibration volumetric/temp/PA note for this layer.
    let mut vol_cap = filament.max_volumetric_speed;
    let custom_gcode_note = match calibration {
        CalibrationHook::None => None,
        CalibrationHook::TempTower {
            start_temp,
            end_temp,
            step_temp,
            band_height_mm,
        } => {
            let band = ((z - 1.4).max(0.0) / band_height_mm.max(1.0)).floor() as i32;
            let dir = if *end_temp >= *start_temp { 1.0 } else { -1.0 };
            let target = (start_temp + dir * band as f32 * step_temp.abs())
                .clamp(start_temp.min(*end_temp), start_temp.max(*end_temp));
            Some(format!("M104 S{target:.0} ; Temp Tower band {band}"))
        }
        CalibrationHook::PressureAdvance {
            start_pa,
            end_pa,
            step_pa,
            band_height_mm,
        } => {
            let band = (z / band_height_mm.max(1.0)).floor() as i32;
            let pa = (start_pa + band as f32 * step_pa.max(0.001)).min(*end_pa);
            match printer.gcode_flavor {
                GcodeFlavor::Klipper => Some(format!(
                    "SET_PRESSURE_ADVANCE ADVANCE={pa:.4} ; PA band {band}"
                )),
                _ => Some(format!("M900 K{pa:.4} ; PA band {band}")),
            }
        }
        CalibrationHook::Retraction {
            start_mm,
            end_mm,
            step_mm,
            band_height_mm,
        } => {
            let band = ((z - 1.6).max(0.0) / band_height_mm.max(1.0)).floor() as i32;
            let retr = (start_mm + band as f32 * step_mm.max(0.05)).min(*end_mm);
            Some(format!("; Retraction calibration = {retr:.2} mm"))
        }
        CalibrationHook::VolumetricSpeed {
            start_mm3_s,
            end_mm3_s,
            band_height_mm,
        } => {
            let band = ((z - 1.2).max(0.0) / band_height_mm.max(1.0)).floor() as i32;
            let target_vol = (start_mm3_s + band as f32 * 2.0).min(*end_mm3_s);
            vol_cap = target_vol;
            Some(format!("; Volumetric flow cap = {target_vol:.1} mm^3/s"))
        }
    };

    let mut segments: Vec<ToolpathSegment> = Vec::new();
    let mut cursor = Pt2::new(0.0, 0.0);
    let mut has_cursor = false;

    let mut push_path = |pts: &[Pt2], closed: bool, kind: FeatureKind, line_w: f32| {
        if pts.len() < 2 {
            return;
        }
        if has_cursor && cursor.dist_sq(pts[0]) > 0.04 {
            let target = pts[0];
            let mid = Pt2::new((cursor.x + target.x) * 0.5, (cursor.y + target.y) * 0.5);
            let inside_infill = process.reduce_infill_retraction
                && matches!(
                    kind,
                    FeatureKind::SparseInfill
                        | FeatureKind::SolidInfill
                        | FeatureKind::TopSurface
                        | FeatureKind::BottomSurface
                        | FeatureKind::InnerWall
                )
                && point_in_contours(cursor, contours)
                && point_in_contours(target, contours)
                && point_in_contours(mid, contours);

            if process.avoid_crossing_wall {
                if let Some(detour) = route_travel_avoid_wall(
                    cursor,
                    target,
                    contours,
                    process.avoid_crossing_wall_max_detour,
                ) {
                    for pair in detour.windows(2) {
                        if pair[0].dist_sq(pair[1]) > 1e-4 {
                            let mut seg = make_segment(
                                pair[0],
                                pair[1],
                                FeatureKind::Travel,
                                0.0,
                                lh,
                                printer,
                                filament,
                                process,
                                layer_idx == 0,
                                vol_cap,
                                fil_area,
                            );
                            seg.no_retract = inside_infill;
                            segments.push(seg);
                        }
                    }
                } else {
                    let mut travel_seg = make_segment(
                        cursor,
                        target,
                        FeatureKind::Travel,
                        0.0,
                        lh,
                        printer,
                        filament,
                        process,
                        layer_idx == 0,
                        vol_cap,
                        fil_area,
                    );
                    travel_seg.no_retract = inside_infill;
                    segments.push(travel_seg);
                }
            } else {
                let mut travel_seg = make_segment(
                    cursor,
                    target,
                    FeatureKind::Travel,
                    0.0,
                    lh,
                    printer,
                    filament,
                    process,
                    layer_idx == 0,
                    vol_cap,
                    fil_area,
                );
                travel_seg.no_retract = inside_infill;
                segments.push(travel_seg);
            }
        }
        let seg_start_idx = segments.len();
        let overhang_thresh_sq = (line_w * 0.45) * (line_w * 0.45);
        for pair in pts.windows(2) {
            if pair[0].dist_sq(pair[1]) > 1e-5 {
                let seg_kind = if kind == FeatureKind::OuterWall
                    && layer_idx > 0
                    && process.detect_overhang_wall
                {
                    if let Some(prev) = prev_contours {
                        let mid = Pt2::new(
                            (pair[0].x + pair[1].x) * 0.5,
                            (pair[0].y + pair[1].y) * 0.5,
                        );
                        if !point_in_contours(mid, prev)
                            && min_dist_sq_to_contours(mid, prev) > overhang_thresh_sq
                        {
                            FeatureKind::OverhangWall
                        } else {
                            kind
                        }
                    } else {
                        kind
                    }
                } else {
                    kind
                };
                segments.push(make_segment(
                    pair[0],
                    pair[1],
                    seg_kind,
                    line_w,
                    lh,
                    printer,
                    filament,
                    process,
                    layer_idx == 0,
                    vol_cap,
                    fil_area,
                ));
            }
        }
        if closed && pts.len() >= 3 {
            let last = *pts.last().unwrap_or(&pts[0]);
            let mut close_end = pts[0];
            let close_len = last.dist(close_end);
            // Apply seam_gap_pct pressure-relief gap on closed wall loops
            if matches!(kind, FeatureKind::OuterWall | FeatureKind::InnerWall)
                && process.seam_gap_pct > 0.1
                && close_len > 0.05
            {
                let gap = ((process.seam_gap_pct / 100.0).clamp(0.0, 0.5) * line_w)
                    .min(close_len * 0.45);
                let frac = (close_len - gap) / close_len;
                close_end = Pt2::new(
                    last.x + (close_end.x - last.x) * frac,
                    last.y + (close_end.y - last.y) * frac,
                );
            }
            if last.dist_sq(close_end) > 1e-5 {
                let seg_kind = if kind == FeatureKind::OuterWall
                    && layer_idx > 0
                    && process.detect_overhang_wall
                {
                    if let Some(prev) = prev_contours {
                        let mid = Pt2::new(
                            (last.x + close_end.x) * 0.5,
                            (last.y + close_end.y) * 0.5,
                        );
                        if !point_in_contours(mid, prev)
                            && min_dist_sq_to_contours(mid, prev) > overhang_thresh_sq
                        {
                            FeatureKind::OverhangWall
                        } else {
                            kind
                        }
                    } else {
                        kind
                    }
                } else {
                    kind
                };
                segments.push(make_segment(
                    last,
                    close_end,
                    seg_kind,
                    line_w,
                    lh,
                    printer,
                    filament,
                    process,
                    layer_idx == 0,
                    vol_cap,
                    fil_area,
                ));
            }
            cursor = close_end;
            // Scarf Joint Seam ramp (`scarf_seam`, `scarf_length`, `scarf_angle_threshold`,
            // `scarf_steps`, `scarf_speed`, `scarf_flow_ratio`) on OuterWall loops.
            if kind == FeatureKind::OuterWall
                && process.scarf_seam != ScarfSeamMode::None
                && process.scarf_length > 0.5
                && pts.len() >= 3
            {
                let p_prev = pts[pts.len() - 1];
                let p_cur = pts[0];
                let p_next = pts[1];
                let v1 = Pt2::new(p_cur.x - p_prev.x, p_cur.y - p_prev.y);
                let v2 = Pt2::new(p_next.x - p_cur.x, p_next.y - p_cur.y);
                let l1 = (v1.x * v1.x + v1.y * v1.y).sqrt();
                let l2 = (v2.x * v2.x + v2.y * v2.y).sqrt();
                let corner_deg = if l1 > 1e-4 && l2 > 1e-4 {
                    let cos_a = ((v1.x * v2.x + v1.y * v2.y) / (l1 * l2)).clamp(-1.0, 1.0);
                    180.0 - cos_a.acos().to_degrees()
                } else {
                    180.0
                };
                if process.scarf_angle_threshold <= 1.0
                    || corner_deg >= process.scarf_angle_threshold
                {
                    let steps = process.scarf_steps.clamp(2, 30);
                    let scarf_spd_mult = (process.scarf_speed / 100.0).clamp(0.2, 1.0);
                    let scarf_flow = process.scarf_flow_ratio.clamp(0.4, 1.3);
                    let mut remaining = process.scarf_length.clamp(0.5, 40.0);
                    let mut step_idx = 0usize;
                    let mut p_a = pts[0];
                    for &p_b in pts.iter().skip(1) {
                        if remaining <= 0.05 || step_idx >= steps {
                            break;
                        }
                        let seg_len = p_a.dist(p_b);
                        if seg_len < 1e-4 {
                            p_a = p_b;
                            continue;
                        }
                        let take = seg_len.min(remaining);
                        let sub_n = ((take / (process.scarf_length / steps as f32).max(0.25))
                            .ceil() as usize)
                            .clamp(1, steps - step_idx);
                        for k in 0..sub_n {
                            let f0 = (k as f32 / sub_n as f32) * (take / seg_len);
                            let f1 = ((k + 1) as f32 / sub_n as f32) * (take / seg_len);
                            let sa = Pt2::new(p_a.x + (p_b.x - p_a.x) * f0, p_a.y + (p_b.y - p_a.y) * f0);
                            let sb = Pt2::new(p_a.x + (p_b.x - p_a.x) * f1, p_a.y + (p_b.y - p_a.y) * f1);
                            let ramp = 1.0 - ((step_idx as f32 + 0.5) / steps as f32) * 0.85;
                            let mut s = make_segment(
                                sa,
                                sb,
                                FeatureKind::OuterWall,
                                (line_w * scarf_flow * ramp).max(0.05),
                                lh,
                                printer,
                                filament,
                                process,
                                layer_idx == 0,
                                vol_cap,
                                fil_area,
                            );
                            s.speed_mm_s = (s.speed_mm_s * scarf_spd_mult).max(5.0);
                            s.time_s = sa.dist(sb) / s.speed_mm_s;
                            segments.push(s);
                            cursor = sb;
                            step_idx += 1;
                            if step_idx >= steps {
                                break;
                            }
                        }
                        remaining -= take;
                        p_a = p_b;
                    }
                }
            }

            // Small perimeter slowdown when loop perimeter <= small_perimeter_threshold
            if kind == FeatureKind::OuterWall
                && process.small_perimeter_threshold > 0.1
                && process.small_perimeter_speed_pct < 99.5
            {
                let perim_len: f32 = segments[seg_start_idx..]
                    .iter()
                    .filter(|s| s.kind.is_extrusion())
                    .map(|s| s.from.dist(s.to))
                    .sum();
                if perim_len > 0.05 && perim_len <= process.small_perimeter_threshold {
                    let mult = (process.small_perimeter_speed_pct / 100.0).clamp(0.15, 1.0);
                    for seg in &mut segments[seg_start_idx..] {
                        if seg.kind.is_extrusion() {
                            let new_spd = (seg.speed_mm_s * mult).max(5.0);
                            let ratio = seg.speed_mm_s / new_spd;
                            seg.speed_mm_s = new_spd;
                            seg.flow_mm3_s /= ratio;
                            seg.time_s *= ratio;
                        }
                    }
                }
            }
        } else {
            cursor = *pts.last().unwrap_or(&pts[0]);
        }
        has_cursor = true;
    };

    // 2. Layer 0 Adhesion (Skirt / AutoBrim / Brim / BrimEars / Raft), multi-layer Skirt, Draft Shield & Prime Tower.
    let first_lw = process.first_layer_line_width.max(0.25);
    let skirt_layers = process.skirt_height.max(1);
    if layer_idx > 0
        && layer_idx < skirt_layers
        && process.adhesion == AdhesionType::Skirt
        && process.skirt_loops > 0
    {
        if let Some(base_c) = all_contours.first().filter(|c| !c.is_empty()) {
            let (min_x, max_x, min_y, max_y) = contours_bbox(base_c);
            for loop_i in 0..process.skirt_loops.min(8) {
                let pad = process.skirt_distance.max(0.5) + loop_i as f32 * (first_lw + 0.05);
                let rect = [
                    Pt2::new(min_x - pad, min_y - pad),
                    Pt2::new(max_x + pad, min_y - pad),
                    Pt2::new(max_x + pad, max_y + pad),
                    Pt2::new(min_x - pad, max_y + pad),
                ];
                push_path(&rect, true, FeatureKind::SkirtBrim, process.line_width);
            }
        }
    }

    // Protective Draft Shield wall around model bounding box (Disabled / Limited / Enabled)
    let emit_draft_shield = match process.draft_shield {
        DraftShieldMode::Disabled => false,
        DraftShieldMode::Limited => layer_idx < 10,
        DraftShieldMode::Enabled => true,
    };
    if emit_draft_shield && !contours.is_empty() {
        let pad = process.skirt_distance.max(3.5);
        let rect = [
            Pt2::new(model_bounds.min.x - pad, model_bounds.min.y - pad),
            Pt2::new(model_bounds.max.x + pad, model_bounds.min.y - pad),
            Pt2::new(model_bounds.max.x + pad, model_bounds.max.y + pad),
            Pt2::new(model_bounds.min.x - pad, model_bounds.max.y + pad),
        ];
        push_path(&rect, true, FeatureKind::SkirtBrim, process.line_width);
    }

    // Multimaterial Wipe / Prime Tower (respecting rotation, stabilizing cone angle,
    // flush_multiplier, flush_into_objects, and wipe_tower_max_purge_speed).
    if process.prime_tower && (!process.wipe_tower_no_sparse_layers || layer_idx == 0) {
        let flush_scale = process.flush_multiplier.clamp(0.1, 3.0)
            * if process.flush_into_objects { 0.65 } else { 1.0 };
        let eff_vol = (process.prime_volume * flush_scale).max(4.0);
        let tw = process.prime_tower_width.clamp(12.0, 80.0);
        let td = (eff_vol / (tw * lh.max(0.05))).clamp(6.0, 36.0);
        let cone_expand = if process.wipe_tower_cone_angle > 0.5 {
            ((model_bounds.max.z - z).max(0.0)
                * process.wipe_tower_cone_angle.clamp(0.0, 45.0).to_radians().tan())
            .min(18.0)
        } else {
            0.0
        };
        let eff_tw = tw + cone_expand * 2.0;
        let eff_td = td + cone_expand * 2.0;
        let half_x = (printer.build_volume.x * 0.5 - eff_tw * 0.5 - 4.0).max(0.0);
        let half_y = (printer.build_volume.y * 0.5 - eff_td * 0.5 - 4.0).max(0.0);
        let cx = (process.wipe_tower_x - printer.build_volume.x * 0.5).clamp(-half_x, half_x);
        let cy = (process.wipe_tower_y - printer.build_volume.y * 0.5).clamp(-half_y, half_y);
        let rot = process.wipe_tower_rotation_angle.to_radians();
        let (cr, sr) = (rot.cos(), rot.sin());
        let rot_pt = |dx: f32, dy: f32| -> Pt2 {
            Pt2::new(cx + dx * cr - dy * sr, cy + dx * sr + dy * cr)
        };
        let tower_rect = [
            rot_pt(-eff_tw * 0.5, -eff_td * 0.5),
            rot_pt(eff_tw * 0.5, -eff_td * 0.5),
            rot_pt(eff_tw * 0.5, eff_td * 0.5),
            rot_pt(-eff_tw * 0.5, eff_td * 0.5),
        ];
        if layer_idx == 0 && process.wipe_tower_brim_width > 0.2 {
            let brim_loops = (process.wipe_tower_brim_width / first_lw)
                .ceil()
                .clamp(1.0, 10.0) as usize;
            for bi in 1..=brim_loops {
                let off = bi as f32 * first_lw;
                let br = [
                    rot_pt(-eff_tw * 0.5 - off, -eff_td * 0.5 - off),
                    rot_pt(eff_tw * 0.5 + off, -eff_td * 0.5 - off),
                    rot_pt(eff_tw * 0.5 + off, eff_td * 0.5 + off),
                    rot_pt(-eff_tw * 0.5 - off, eff_td * 0.5 + off),
                ];
                push_path(&br, true, FeatureKind::SkirtBrim, first_lw);
            }
        }
        push_path(&tower_rect, true, FeatureKind::SkirtBrim, process.line_width);
        let purge_ang =
            process.wipe_tower_rotation_angle + if layer_idx.is_multiple_of(2) { 0.0 } else { 90.0 };
        let purge_lines = hatch_polygons(
            &[tower_rect.to_vec()],
            &[],
            process.line_width * 1.4,
            purge_ang,
        );
        for (a, b) in purge_lines {
            push_path(&[a, b], false, FeatureKind::SolidInfill, process.line_width);
        }
    }

    if layer_idx == 0 && !contours.is_empty() {
        let (min_x, max_x, min_y, max_y) = contours_bbox(contours);
        let footprint_min = (max_x - min_x).min(max_y - min_y).max(1.0);
        let needs_auto_brim = (model_bounds.size().z / footprint_min) > 1.15;
        let effective_adhesion = if process.adhesion == AdhesionType::AutoBrim {
            if needs_auto_brim {
                AdhesionType::Brim
            } else {
                AdhesionType::None
            }
        } else {
            process.adhesion
        };

        match effective_adhesion {
            AdhesionType::Skirt => {
                let mut total_skirt_len = 0.0_f32;
                let base_loops = process.skirt_loops.min(12);
                let max_loops = if process.min_skirt_length > 1.0 { 16 } else { base_loops };
                let mut loop_i = 0usize;
                while loop_i < max_loops
                    && (loop_i < base_loops || total_skirt_len < process.min_skirt_length)
                {
                    let pad = process.skirt_distance.max(0.5) + loop_i as f32 * (first_lw + 0.05);
                    if process.skirt_type == SkirtType::PerObject {
                        for poly in contours {
                            if signed_area_2d(poly) > 0.0 {
                                let exp = offset_polygon(poly, pad);
                                if exp.len() >= 3 {
                                    for w in exp.windows(2) {
                                        total_skirt_len += w[0].dist(w[1]);
                                    }
                                    total_skirt_len += exp[exp.len() - 1].dist(exp[0]);
                                    push_path(&exp, true, FeatureKind::SkirtBrim, first_lw);
                                }
                            }
                        }
                    } else {
                        let rect = [
                            Pt2::new(min_x - pad, min_y - pad),
                            Pt2::new(max_x + pad, min_y - pad),
                            Pt2::new(max_x + pad, max_y + pad),
                            Pt2::new(min_x - pad, max_y + pad),
                        ];
                        total_skirt_len += 2.0 * ((max_x - min_x + 2.0 * pad) + (max_y - min_y + 2.0 * pad));
                        push_path(&rect, true, FeatureKind::SkirtBrim, first_lw);
                    }
                    loop_i += 1;
                }
            }
            AdhesionType::Brim | AdhesionType::BrimInnerOuter => {
                if process.brim_type != BrimType::NoBrim {
                    let brim_w = if process.brim_width > 0.1 {
                        process.brim_width
                    } else {
                        4.0
                    };
                    let loops = (brim_w / first_lw).ceil().clamp(1.0, 18.0) as usize;
                    let include_outer = !matches!(process.brim_type, BrimType::InnerOnly);
                    let include_inner = effective_adhesion == AdhesionType::BrimInnerOuter
                        || matches!(process.brim_type, BrimType::InnerOnly | BrimType::OuterAndInner);
                    for loop_i in 0..loops {
                        let offset = process.brim_object_gap + (loop_i + 1) as f32 * first_lw;
                        for poly in contours {
                            let area = signed_area_2d(poly);
                            if include_outer && area > 0.0 {
                                let expanded = offset_polygon(poly, offset);
                                if expanded.len() >= 3 {
                                    push_path(&expanded, true, FeatureKind::SkirtBrim, first_lw);
                                }
                            } else if include_inner && area < -2.0 {
                                let inner_brim = offset_polygon(poly, -offset);
                                if inner_brim.len() >= 3 {
                                    push_path(&inner_brim, true, FeatureKind::SkirtBrim, first_lw);
                                }
                            }
                        }
                    }
                }
            }
            AdhesionType::BrimEars => {
                // Mouse-ear brim discs strictly on sharp convex corners (< brim_ears_max_angle)
                let ear_r = process.brim_width.clamp(3.0, 12.0);
                let min_edge = process.brim_ears_detection_length.max(0.5);
                let max_ang = process.brim_ears_max_angle.clamp(30.0, 175.0);
                let rings = (ear_r / first_lw).ceil().clamp(2.0, 16.0) as usize;
                let mut placed_ears: Vec<Pt2> = Vec::new();
                for poly in contours {
                    if signed_area_2d(poly) <= 0.0 || poly.len() < 3 {
                        continue;
                    }
                    let n = poly.len();
                    for i in 0..n {
                        let prev = poly[(i + n - 1) % n];
                        let curr = poly[i];
                        let next = poly[(i + 1) % n];
                        let e1x = prev.x - curr.x;
                        let e1y = prev.y - curr.y;
                        let e2x = next.x - curr.x;
                        let e2y = next.y - curr.y;
                        let l1 = (e1x * e1x + e1y * e1y).sqrt();
                        let l2 = (e2x * e2x + e2y * e2y).sqrt();
                        if l1 < min_edge || l2 < min_edge {
                            continue;
                        }
                        // For CCW polygon, convex corner has (curr - prev) x (next - curr) > 0
                        let cross = (-e1x) * e2y - (-e1y) * e2x;
                        if cross <= 0.0 {
                            continue;
                        }
                        let cos_a = ((e1x * e2x + e1y * e2y) / (l1 * l2)).clamp(-1.0, 1.0);
                        let interior_deg = cos_a.acos().to_degrees();
                        if interior_deg > max_ang {
                            continue;
                        }
                        if placed_ears.iter().any(|p| p.dist(curr) < ear_r * 1.1) {
                            continue;
                        }
                        placed_ears.push(curr);
                        for r_i in 1..=rings {
                            let r = process.brim_object_gap + r_i as f32 * first_lw;
                            let segs = 20usize;
                            let mut arc = Vec::with_capacity(segs + 1);
                            for k in 0..=segs {
                                let a = (k as f32 / segs as f32) * 2.0 * PI;
                                let pt = Pt2::new(curr.x + r * a.cos(), curr.y + r * a.sin());
                                if !point_in_contours(pt, contours) {
                                    arc.push(pt);
                                } else if arc.len() >= 2 {
                                    push_path(&arc, false, FeatureKind::SkirtBrim, first_lw);
                                    arc.clear();
                                } else {
                                    arc.clear();
                                }
                            }
                            if arc.len() >= 2 {
                                push_path(&arc, false, FeatureKind::SkirtBrim, first_lw);
                            }
                        }
                    }
                }
            }
            AdhesionType::Raft => {
                if process.raft_layers == 0 {
                    let pad = process.raft_expansion.max(1.5) + process.raft_first_layer_expansion.max(0.0);
                    let raft_poly = vec![vec![
                        Pt2::new(min_x - pad, min_y - pad),
                        Pt2::new(max_x + pad, min_y - pad),
                        Pt2::new(max_x + pad, max_y + pad),
                        Pt2::new(min_x - pad, max_y + pad),
                    ]];
                    let dens = (process.raft_first_layer_density.clamp(20.0, 100.0)) / 100.0;
                    let step = (first_lw / dens).clamp(first_lw, first_lw * 4.0);
                    let lines = hatch_polygons(&raft_poly, &[], step, 0.0);
                    for (a, b) in lines {
                        push_path(&[a, b], false, FeatureKind::Support, first_lw);
                    }
                }
            }
            AdhesionType::None | AdhesionType::AutoBrim => {}
        }
    }

    // 3. Outer wall + Inner wall loops (respecting wall_order, seam_position, Spiral Vase,
    //    Only One Wall First Layer, Extra Perimeters on Overhangs, Alternate Extra Wall,
    //    Multi-Layer Elephant Foot Compensation, XY First-Layer / Contour / Hole Compensation,
    //    and Polyholes).
    let has_layer_overhang = process.extra_perimeters_on_overhangs
        && layer_idx > 0
        && all_contours
            .get(layer_idx - 1)
            .filter(|bc| !bc.is_empty())
            .is_some_and(|bc| {
                contours
                    .iter()
                    .flat_map(|p| p.iter())
                    .any(|&pt| !point_in_contours(pt, bc))
            });
    let base_walls = if process.spiral_vase_mode
        || (layer_idx == 0 && process.only_one_wall_first_layer)
    {
        1
    } else {
        let extra = usize::from(process.alternate_extra_wall && layer_idx % 2 == 1)
            + usize::from(has_layer_overhang);
        (process.wall_loops + extra).clamp(1, 12)
    };
    let outer_lw = if layer_idx == 0 {
        first_lw
    } else {
        process.outer_wall_line_width
    };
    let inner_lw = if layer_idx == 0 {
        first_lw
    } else {
        process.inner_wall_line_width
    };
    let inner_spacing = rounded_rectangle_extrusion_spacing(inner_lw, lh);
    let min_inner_area = if process.wall_generator == WallGenerator::Arachne {
        let min_feat = (printer.nozzle_diameter * process.min_feature_size_pct / 100.0).clamp(0.06, 0.8);
        (min_feat * min_feat * 2.5).max(0.12)
    } else {
        0.60
    };

    let mut inner_fill_polys: Vec<Vec<Pt2>> = Vec::new();
    let mut seam_ref = Pt2::new(0.0, 0.0);
    for poly in contours {
        let is_ccw = signed_area_2d(poly) >= 0.0;
        let ef_layers = process.elephant_foot_compensation_layers.clamp(1, 5);
        let ef_inset = if is_ccw && layer_idx < ef_layers {
            process.elephant_foot_compensation * (1.0 - layer_idx as f32 / ef_layers as f32)
        } else {
            0.0
        };
        let fl_comp = if is_ccw && layer_idx == 0 {
            process.xy_first_layer_compensation
        } else {
            0.0
        };
        let mut comp = if is_ccw {
            process.xy_contour_compensation + fl_comp - ef_inset
        } else {
            -process.xy_hole_compensation
        };
        let mut adjusted_outer = if comp.abs() > 1e-3 {
            comp = comp.clamp(-1.5, 1.5);
            let off = offset_polygon(poly, comp);
            if off.len() >= 3 { off } else { poly.clone() }
        } else {
            poly.clone()
        };

        // Polyholes (`convert_holes_to_polyholes`): expand circular internal holes by 1 / cos(PI / n)
        if !is_ccw && process.convert_holes_to_polyholes && adjusted_outer.len() >= 5 && adjusted_outer.len() <= 64 {
            let n = adjusted_outer.len() as f32;
            let cx = adjusted_outer.iter().map(|p| p.x).sum::<f32>() / n;
            let cy = adjusted_outer.iter().map(|p| p.y).sum::<f32>() / n;
            let mut r_min = f32::INFINITY;
            let mut r_max = 0.0_f32;
            for p in &adjusted_outer {
                let r = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
                r_min = r_min.min(r);
                r_max = r_max.max(r);
            }
            if r_min > 0.3 && r_max < 25.0 && (r_max - r_min) / r_max < 0.12 {
                let scale = (1.0 / (PI / n).cos()).clamp(1.0, 1.25);
                for p in &mut adjusted_outer {
                    p.x = cx + (p.x - cx) * scale;
                    p.y = cy + (p.y - cy) * scale;
                }
            }
        }

        // Optional procedural Fuzzy Skin on outer walls (or all walls)
        let fuzzy_active = process.fuzzy_skin != FuzzySkinMode::None
            && (layer_idx > 0 || process.fuzzy_skin_first_layer)
            && (is_ccw || process.fuzzy_skin == FuzzySkinMode::AllWalls);
        let outer_for_print = if fuzzy_active {
            apply_fuzzy_skin(
                &adjusted_outer,
                process.fuzzy_skin_thickness,
                process.fuzzy_skin_point_dist,
                process.fuzzy_skin_noise_type,
                z,
            )
        } else {
            adjusted_outer.clone()
        };

        // Precompute inner wall loops so we can emit in configured `wall_order`.
        let mut inner_loops: Vec<Vec<Pt2>> = Vec::new();
        let mut current = adjusted_outer.clone();
        for _w in 1..base_walls {
            let delta = if is_ccw {
                -inner_spacing
            } else {
                inner_spacing
            };
            let next = offset_polygon(&current, delta);
            if next.len() >= 3 && signed_area_2d(&next).abs() > min_inner_area {
                inner_loops.push(next.clone());
                current = next;
            } else {
                break;
            }
        }

        let stagger = |w_idx: usize| -> usize {
            if process.staggered_inner_seams {
                w_idx + 1
            } else {
                0
            }
        };

        match process.wall_order {
            WallOrder::InnerOuter => {
                for (w_idx, loop_poly) in inner_loops.iter().rev().enumerate() {
                    let oriented = rotate_for_seam(
                        loop_poly,
                        process.seam_position,
                        seam_ref,
                        layer_idx,
                        stagger(w_idx),
                    );
                    if let Some(&p) = oriented.first() {
                        seam_ref = p;
                    }
                    push_path(&oriented, true, FeatureKind::InnerWall, inner_lw);
                }
                let outer_oriented = rotate_for_seam(
                    &outer_for_print,
                    process.seam_position,
                    seam_ref,
                    layer_idx,
                    0,
                );
                if let Some(&p) = outer_oriented.first() {
                    seam_ref = p;
                }
                push_path(&outer_oriented, true, FeatureKind::OuterWall, outer_lw);
            }
            WallOrder::OuterInner => {
                let outer_oriented = rotate_for_seam(
                    &outer_for_print,
                    process.seam_position,
                    seam_ref,
                    layer_idx,
                    0,
                );
                if let Some(&p) = outer_oriented.first() {
                    seam_ref = p;
                }
                push_path(&outer_oriented, true, FeatureKind::OuterWall, outer_lw);
                for (w_idx, loop_poly) in inner_loops.iter().enumerate() {
                    let oriented = rotate_for_seam(
                        loop_poly,
                        process.seam_position,
                        seam_ref,
                        layer_idx,
                        stagger(w_idx),
                    );
                    if let Some(&p) = oriented.first() {
                        seam_ref = p;
                    }
                    push_path(&oriented, true, FeatureKind::InnerWall, inner_lw);
                }
            }
            WallOrder::InnerOuterInner => {
                // First inner wall, then outer wall, then remaining inner walls (OrcaSlicer Inner/Outer/Inner)
                if let Some(first_inner) = inner_loops.first() {
                    let oriented = rotate_for_seam(
                        first_inner,
                        process.seam_position,
                        seam_ref,
                        layer_idx,
                        stagger(0),
                    );
                    if let Some(&p) = oriented.first() {
                        seam_ref = p;
                    }
                    push_path(&oriented, true, FeatureKind::InnerWall, inner_lw);
                }
                let outer_oriented = rotate_for_seam(
                    &outer_for_print,
                    process.seam_position,
                    seam_ref,
                    layer_idx,
                    0,
                );
                if let Some(&p) = outer_oriented.first() {
                    seam_ref = p;
                }
                push_path(&outer_oriented, true, FeatureKind::OuterWall, outer_lw);
                for (w_idx, loop_poly) in inner_loops.iter().skip(1).enumerate() {
                    let oriented = rotate_for_seam(
                        loop_poly,
                        process.seam_position,
                        seam_ref,
                        layer_idx,
                        stagger(w_idx + 1),
                    );
                    if let Some(&p) = oriented.first() {
                        seam_ref = p;
                    }
                    push_path(&oriented, true, FeatureKind::InnerWall, inner_lw);
                }
            }
        }

        if is_ccw {
            let overlap = (1.0 - (process.infill_wall_overlap_pct / 100.0).clamp(0.0, 0.5)) * 0.5;
            let inset = offset_polygon(&current, -(inner_lw * overlap));
            if inset.len() >= 3 && signed_area_2d(&inset) > 0.5 {
                inner_fill_polys.push(inset);
            }
        }
    }

    // 4. Solid Top/Bottom shells (including intermediate roofs/decks/bridges) vs Sparse Infill.
    let is_global_bottom = layer_idx < process.bottom_shell_layers;
    let is_global_top_surface = !process.spiral_vase_mode && layer_idx + 1 >= total_layers;
    let is_global_top_shell = !process.spiral_vase_mode
        && process.top_shell_layers > 0
        && layer_idx + process.top_shell_layers >= total_layers;

    if !inner_fill_polys.is_empty() && !process.spiral_vase_mode {
        let hole_polys: Vec<&Vec<Pt2>> = contours
            .iter()
            .filter(|p| signed_area_2d(p) < -0.25)
            .collect();
        let angle_deg = if layer_idx.is_multiple_of(2) {
            process.infill_direction_deg
        } else {
            process.infill_direction_deg + 90.0
        };

        if is_global_bottom || is_global_top_shell {
            let kind = if is_global_top_surface {
                FeatureKind::TopSurface
            } else if layer_idx == 0 {
                FeatureKind::BottomSurface
            } else {
                FeatureKind::SolidInfill
            };
            let lw = if is_global_top_surface {
                process.top_surface_line_width
            } else {
                process.solid_infill_line_width
            };
            let spacing = rounded_rectangle_extrusion_spacing(lw, lh);
            let min_gap_len = process.filter_out_gap_fill.clamp(0.0, 5.0);
            // Independent Top/Bottom Infill/Wall Overlap (`top_bottom_infill_wall_overlap_pct`)
            let overlap_delta = ((process.top_bottom_infill_wall_overlap_pct
                - process.infill_wall_overlap_pct)
                / 100.0
                * lw)
                .clamp(-lw * 0.4, lw * 0.5);
            let solid_polys: Vec<Vec<Pt2>> = if overlap_delta.abs() > 0.01 {
                inner_fill_polys
                    .iter()
                    .map(|p| {
                        let off = offset_polygon(p, overlap_delta);
                        if off.len() >= 3 { off } else { p.clone() }
                    })
                    .collect()
            } else {
                inner_fill_polys.clone()
            };

            // Detect Narrow Internal Solid Infill: use concentric loops for thin solid ribs
            let mut hatch_polys: Vec<Vec<Pt2>> = Vec::with_capacity(solid_polys.len());
            for p in &solid_polys {
                let (x0, x1, y0, y1) = contours_bbox(std::slice::from_ref(p));
                let narrow = (x1 - x0).min(y1 - y0) < lw * 4.5;
                if kind == FeatureKind::SolidInfill
                    && process.detect_narrow_internal_solid_infill
                    && narrow
                {
                    let mut cur = p.clone();
                    for _ in 0..8 {
                        push_path(&cur, true, kind, lw);
                        let next = offset_polygon(&cur, -spacing);
                        if next.len() >= 3 && signed_area_2d(&next).abs() > 0.15 {
                            cur = next;
                        } else {
                            break;
                        }
                    }
                } else {
                    hatch_polys.push(p.clone());
                }
            }
            if !hatch_polys.is_empty() {
                let lines = hatch_polygons(&hatch_polys, &hole_polys, spacing, angle_deg);
                for (a, b) in lines {
                    if a.dist(b) >= min_gap_len {
                        push_path(&[a, b], false, kind, lw);
                    }
                }
            }
            if is_global_top_surface && process.ironing_enabled {
                let iron_spacing = process.ironing_spacing.clamp(0.08, 0.45);
                let iron_lw = (lw * (process.ironing_flow_pct / 100.0)).max(0.04);
                let inset = process.ironing_inset.clamp(0.0, 2.0);
                let iron_polys: Vec<Vec<Pt2>> = if inset > 0.02 {
                    inner_fill_polys
                        .iter()
                        .filter_map(|p| {
                            let off = offset_polygon(p, -inset);
                            if off.len() >= 3 && signed_area_2d(&off).abs() > 0.25 {
                                Some(off)
                            } else {
                                None
                            }
                        })
                        .collect()
                } else {
                    inner_fill_polys.clone()
                };
                match process.ironing_pattern {
                    IroningPattern::Rectilinear => {
                        let iron_ang = if process.ironing_angle < 0.0 {
                            angle_deg + 90.0
                        } else {
                            process.ironing_angle
                        };
                        let iron_lines =
                            hatch_polygons(&iron_polys, &hole_polys, iron_spacing, iron_ang);
                        for (a, b) in iron_lines {
                            push_path(&[a, b], false, FeatureKind::TopSurface, iron_lw);
                        }
                    }
                    IroningPattern::Concentric => {
                        for poly in &iron_polys {
                            let mut cur = poly.clone();
                            for _ in 0..80 {
                                push_path(&cur, true, FeatureKind::TopSurface, iron_lw);
                                let next = offset_polygon(&cur, -iron_spacing);
                                if next.len() >= 3 && signed_area_2d(&next).abs() > 0.25 {
                                    cur = next;
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // Intermediate layer: detect exposed TopSurface / BottomSurface / Bridge / SolidInfill
            // regions by checking against `all_contours[layer_idx ± k]`, and fill remaining interior with sparse infill.
            let min_top_k = if process.ensure_vertical_shell_thickness {
                process
                    .top_shell_layers
                    .max((process.top_shell_thickness / lh.max(0.05)).ceil() as usize)
            } else {
                process.top_shell_layers
            };
            let min_bot_k = if process.ensure_vertical_shell_thickness {
                process
                    .bottom_shell_layers
                    .max((process.bottom_shell_thickness / lh.max(0.05)).ceil() as usize)
            } else {
                process.bottom_shell_layers
            };
            let classify_point = |p: Pt2| -> Option<FeatureKind> {
                if min_top_k > 0 {
                    if let Some(next_c) = next_contours {
                        if !point_in_contours(p, next_c) {
                            return Some(FeatureKind::TopSurface);
                        }
                    }
                    for k in 2..=min_top_k {
                        if let Some(up_c) = all_contours.get(layer_idx + k) {
                            if !point_in_contours(p, up_c) {
                                return Some(FeatureKind::SolidInfill);
                            }
                        }
                    }
                }
                if min_bot_k > 0 {
                    if let Some(prev_c) = prev_contours {
                        if !point_in_contours(p, prev_c) {
                            return Some(FeatureKind::Bridge);
                        }
                    }
                    for k in 2..=min_bot_k {
                        if let Some(idx_dn) = layer_idx.checked_sub(k) {
                            if let Some(dn_c) = all_contours.get(idx_dn) {
                                if !point_in_contours(p, dn_c) {
                                    return Some(FeatureKind::SolidInfill);
                                }
                            }
                        }
                    }
                }
                None
            };

            let solid_lw = process.solid_infill_line_width;
            let solid_spacing = rounded_rectangle_extrusion_spacing(solid_lw, lh);
            let bridge_lw = process.bridge_line_width.clamp(0.20, 1.20);
            let bridge_density = (process.bridge_density_pct / 100.0).clamp(0.25, 1.5);
            let bridge_spacing = (bridge_extrusion_spacing(bridge_lw) / bridge_density).max(0.25);
            let bridge_ang = if process.bridge_angle_deg.abs() > 0.1 {
                process.bridge_angle_deg
            } else {
                angle_deg
            };
            let candidate_lines =
                hatch_polygons(&inner_fill_polys, &hole_polys, solid_spacing, angle_deg);
            let mut has_any_solid = false;
            let mut has_any_bridge = false;

            // Emit TopSurface / SolidInfill sub-segments (and detect whether Bridge regions exist).
            for (a, b) in &candidate_lines {
                let len = a.dist(*b);
                if len < 0.3 {
                    continue;
                }
                let samples = ((len / 1.5).ceil() as usize).clamp(2, 48);
                let mut run_kind: Option<FeatureKind> = None;
                let mut run_start = *a;
                let mut prev_pt = *a;
                for s in 0..=samples {
                    let t = s as f32 / samples as f32;
                    let pt = Pt2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                    let k = if s < samples {
                        let t_mid = (s as f32 + 0.5) / samples as f32;
                        let mid = Pt2::new(a.x + (b.x - a.x) * t_mid, a.y + (b.y - a.y) * t_mid);
                        classify_point(mid)
                    } else {
                        None
                    };
                    if k == Some(FeatureKind::Bridge) {
                        has_any_bridge = true;
                    }
                    if k != run_kind {
                        if let Some(rk) = run_kind {
                            if rk != FeatureKind::Bridge && run_start.dist(prev_pt) > 0.35 {
                                let lw = match rk {
                                    FeatureKind::TopSurface => process.top_surface_line_width,
                                    _ => solid_lw,
                                };
                                push_path(&[run_start, prev_pt], false, rk, lw);
                                has_any_solid = true;
                            }
                        }
                        run_kind = k;
                        run_start = pt;
                    }
                    prev_pt = pt;
                }
            }

            // Emit Bridge regions with dedicated bridge_line_width, bridge_density_pct & bridge_angle_deg.
            if has_any_bridge {
                let bridge_lines =
                    hatch_polygons(&inner_fill_polys, &hole_polys, bridge_spacing, bridge_ang);
                for (a, b) in &bridge_lines {
                    let len = a.dist(*b);
                    if len < 0.3 {
                        continue;
                    }
                    let samples = ((len / 1.5).ceil() as usize).clamp(2, 48);
                    let mut in_bridge = false;
                    let mut run_start = *a;
                    let mut prev_pt = *a;
                    for s in 0..=samples {
                        let t = s as f32 / samples as f32;
                        let pt = Pt2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                        let is_br = if s < samples {
                            let t_mid = (s as f32 + 0.5) / samples as f32;
                            let mid =
                                Pt2::new(a.x + (b.x - a.x) * t_mid, a.y + (b.y - a.y) * t_mid);
                            classify_point(mid) == Some(FeatureKind::Bridge)
                        } else {
                            false
                        };
                        if is_br != in_bridge {
                            if in_bridge && run_start.dist(prev_pt) > 0.35 {
                                push_path(&[run_start, prev_pt], false, FeatureKind::Bridge, bridge_lw);
                                has_any_solid = true;
                            }
                            in_bridge = is_br;
                            run_start = pt;
                        }
                        prev_pt = pt;
                    }
                }
            }

            // Counterbore hole bridging: bridge across a larger hole when the next layer steps
            // down into a smaller coaxial hole, preventing mid-air perimeters.
            if process.counterbore_hole_bridging != CounterboreBridging::None {
                if let Some(next_c) = next_contours {
                    let next_holes: Vec<&Vec<Pt2>> = next_c
                        .iter()
                        .filter(|p| signed_area_2d(p) < -0.5)
                        .collect();
                    for &hole in &hole_polys {
                        let h_area = signed_area_2d(hole).abs();
                        if h_area < 2.0 {
                            continue;
                        }
                        let (hx0, hx1, hy0, hy1) = contours_bbox(&[hole.clone()]);
                        let has_smaller_above = next_holes.iter().any(|nh| {
                            let na = signed_area_2d(nh).abs();
                            if na >= h_area * 0.85 {
                                return false;
                            }
                            let (nx0, nx1, ny0, ny1) = contours_bbox(&[(*nh).clone()]);
                            let ncx = (nx0 + nx1) * 0.5;
                            let ncy = (ny0 + ny1) * 0.5;
                            ncx >= hx0 && ncx <= hx1 && ncy >= hy0 && ncy <= hy1
                        });
                        if has_smaller_above {
                            let mut ccw_hole = hole.clone();
                            ccw_hole.reverse();
                            let cb_lines = hatch_polygons(
                                &[ccw_hole],
                                &[],
                                bridge_spacing,
                                bridge_ang,
                            );
                            for (a, b) in cb_lines {
                                push_path(&[a, b], false, FeatureKind::Bridge, bridge_lw);
                            }
                        }
                    }
                }
            }

            // Emit sparse infill for the interior regions not already covered by solid shells,
            // respecting `fill_multiline`, `infill_rotate_angle`, and `filter_out_gap_fill`.
            if process.sparse_infill_density > 0.5 {
                let density = (process.sparse_infill_density / 100.0).clamp(0.02, 1.0);
                let multiline = process.fill_multiline.clamp(1, 4);
                let spacing = ((process.infill_line_width * multiline as f32) / density)
                    .clamp(process.infill_line_width * 1.2, 32.0);
                let eff_infill_angle =
                    process.infill_direction_deg + (layer_idx as f32) * process.infill_rotate_angle;
                let min_gap_len = process.filter_out_gap_fill.clamp(0.0, 5.0);
                let lines = generate_infill(
                    &inner_fill_polys,
                    &hole_polys,
                    process.sparse_infill_pattern,
                    spacing,
                    layer_idx,
                    total_layers,
                    z,
                    eff_infill_angle,
                    all_contours,
                );
                let ml_step = rounded_rectangle_extrusion_spacing(process.infill_line_width, lh);
                for base_line in lines {
                    if base_line.len() < 2 {
                        continue;
                    }
                    let line_len: f32 = base_line
                        .windows(2)
                        .map(|w| w[0].dist(w[1]))
                        .sum();
                    if line_len < min_gap_len {
                        continue;
                    }
                    // Compute unit normal for multiline parallel offset
                    let dx = base_line[base_line.len() - 1].x - base_line[0].x;
                    let dy = base_line[base_line.len() - 1].y - base_line[0].y;
                    let dlen = (dx * dx + dy * dy).sqrt().max(1e-4);
                    let (nx, ny) = (-dy / dlen, dx / dlen);

                    for ml_i in 0..multiline {
                        let shift = (ml_i as f32 - (multiline as f32 - 1.0) * 0.5) * ml_step;
                        let line: Vec<Pt2> = if shift.abs() > 1e-4 {
                            base_line
                                .iter()
                                .map(|p| Pt2::new(p.x + nx * shift, p.y + ny * shift))
                                .collect()
                        } else {
                            base_line.clone()
                        };
                        if !has_any_solid {
                            push_path(
                                &line,
                                false,
                                FeatureKind::SparseInfill,
                                process.infill_line_width,
                            );
                        } else {
                            // Clip sparse infill points that fall inside solid shell regions
                            let mut chain: Vec<Pt2> = Vec::new();
                            for &pt in &line {
                                if classify_point(pt).is_none() {
                                    chain.push(pt);
                                } else if chain.len() >= 2 {
                                    push_path(
                                        &chain,
                                        false,
                                        FeatureKind::SparseInfill,
                                        process.infill_line_width,
                                    );
                                    chain.clear();
                                } else {
                                    chain.clear();
                                }
                            }
                            if chain.len() >= 2 {
                                push_path(
                                    &chain,
                                    false,
                                    FeatureKind::SparseInfill,
                                    process.infill_line_width,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // 4a. Interlocking Beam tie bars for multi-material mechanical bonding (`interlocking_beam`)
    if process.interlocking_beam
        && !inner_fill_polys.is_empty()
        && layer_idx.is_multiple_of(process.interlocking_beam_layer_count.clamp(1, 6))
    {
        let beam_step = process.interlocking_beam_width.clamp(0.8, 8.0) * 2.5;
        let beam_ang = if (layer_idx / process.interlocking_beam_layer_count.max(1)).is_multiple_of(2)
        {
            0.0
        } else {
            90.0
        };
        let hole_polys_ib: Vec<&Vec<Pt2>> = contours
            .iter()
            .filter(|p| signed_area_2d(p) < -0.25)
            .collect();
        for (a, b) in hatch_polygons(&inner_fill_polys, &hole_polys_ib, beam_step, beam_ang) {
            push_path(&[a, b], false, FeatureKind::SolidInfill, process.solid_infill_line_width);
        }
    }

    // 4b. Multi-layer Raft platform (`raft_layers > 0`) underneath the lifted model.
    if process.raft_layers > 0 && layer_idx < process.raft_layers {
        let sup_lw = process.support_line_width.max(0.30);
        let is_first = layer_idx == 0;
        let is_top_raft = layer_idx + 1 == process.raft_layers;
        let pad = process.raft_expansion.max(0.0)
            + if is_first {
                process.raft_first_layer_expansion.max(0.0)
            } else {
                0.0
            };
        let raft_rect = vec![
            Pt2::new(model_bounds.min.x - pad, model_bounds.min.y - pad),
            Pt2::new(model_bounds.max.x + pad, model_bounds.min.y - pad),
            Pt2::new(model_bounds.max.x + pad, model_bounds.max.y + pad),
            Pt2::new(model_bounds.min.x - pad, model_bounds.max.y + pad),
        ];
        let raft_poly = vec![raft_rect.clone()];
        let (kind, step, angle) = if is_top_raft && process.raft_layers >= 2 {
            let s = process.support_interface_spacing.clamp(0.20, 1.50).max(sup_lw);
            (FeatureKind::SupportInterface, s, 90.0_f32)
        } else if is_first {
            let dens = process.raft_first_layer_density.clamp(20.0, 100.0) / 100.0;
            let s = (sup_lw / dens).clamp(sup_lw, sup_lw * 4.0);
            (FeatureKind::Support, s, 0.0_f32)
        } else {
            let s = process.support_base_pattern_spacing.clamp(0.8, 6.0);
            (
                FeatureKind::Support,
                s,
                if layer_idx.is_multiple_of(2) { 0.0 } else { 90.0 },
            )
        };
        push_path(&raft_rect, true, kind, sup_lw);
        for (a, b) in hatch_polygons(&raft_poly, &[], step, angle) {
            push_path(&[a, b], false, kind, sup_lw);
        }
        // Optional support ironing on top of the raft platform
        if is_top_raft && process.support_ironing {
            let iron_lw = (sup_lw * (process.support_ironing_flow_pct / 100.0).clamp(0.05, 0.35))
                .max(0.04);
            let iron_step = process.support_ironing_spacing.clamp(0.06, 0.40);
            let iron_ang = match process.support_ironing_pattern {
                SupportIroningPattern::Rectilinear => 45.0,
                SupportIroningPattern::RectilinearInterlaced => {
                    if layer_idx.is_multiple_of(2) { 0.0 } else { 90.0 }
                }
                SupportIroningPattern::Concentric => 0.0,
            };
            for (a, b) in hatch_polygons(&raft_poly, &[], iron_step, iron_ang) {
                push_path(&[a, b], false, FeatureKind::SupportInterface, iron_lw);
            }
        }
    }

    // 5. Accurate Support Structures (Tree Auto / Tree Organic / Normal Auto with XY clearance,
    //    First-Layer Expansion/Density/Gap, Interface Patterns & Loops, and Support Ironing).
    if process.enable_support && !process.support_type.is_manual() {
        let xy_gap = if layer_idx == 0 {
            process.support_object_first_layer_gap.max(0.10)
        } else {
            process.support_xy_distance.max(0.15)
        };
        let keepout: Vec<Vec<Pt2>> = contours
            .iter()
            .map(|p| {
                if signed_area_2d(p) > 0.0 {
                    let exp = offset_polygon(p, xy_gap);
                    if exp.len() >= 3 { exp } else { p.clone() }
                } else {
                    p.clone()
                }
            })
            .collect();

        let sup_lw = process.support_line_width.max(0.30);
        let point_clear = |p: Pt2| -> bool { !point_in_contours(p, &keepout) };

        if process.support_type.is_tree() {
            let segs_per_ring = 18usize;
            for br in &support_plan.branches {
                if z < br.bot_z || z > br.top_z {
                    continue;
                }
                let is_top_iface = z >= br.interface_z && process.support_interface_layers > 0;
                let is_bot_iface = br.bot_z > lh * 1.5
                    && z <= br.bot_interface_z
                    && process.support_interface_bottom_layers > 0;
                let is_topmost_iface =
                    is_top_iface && z >= (br.top_z - lh * 1.15);

                // Tree support adaptive layer height: combine straight lower trunk layers
                // (every 2nd layer at 2x flow) while keeping interface & first layer full-res.
                let adaptive_combine = process.tree_support_adaptive_layer_height
                    && layer_idx > 0
                    && !is_top_iface
                    && !is_bot_iface
                    && z < br.interface_z - lh * 2.0
                    && (lh * 2.0) <= printer.nozzle_diameter * 0.75;
                if adaptive_combine && !layer_idx.is_multiple_of(2) {
                    continue;
                }
                let trunk_lw = if adaptive_combine {
                    (sup_lw * 1.35).min(printer.nozzle_diameter * 1.8)
                } else {
                    sup_lw
                };

                let span = (br.top_z - br.bot_z).max(0.1);
                let t = ((z - br.bot_z) / span).clamp(0.0, 1.0);
                let (cx, cy) = br.center_at_z(z);
                let mut radius = br.base_r + (br.tip_r - br.base_r) * t.powf(0.85);
                if layer_idx == 0 {
                    if process.tree_support_auto_brim {
                        radius += process.tree_support_brim_width.clamp(0.0, 6.0) * 0.5;
                    }
                    radius += process.raft_first_layer_expansion.clamp(0.0, 6.0) * 0.35;
                }

                // `tree_support_wall_count`: 0 = Auto (respects support_wall_loops & TreeStrong),
                // 1..=3 = explicit wall loop count around each tree branch.
                let loops = if process.tree_support_wall_count > 0 {
                    process.tree_support_wall_count.clamp(1, 4)
                } else {
                    let extra_loop = usize::from(process.support_style == SupportStyle::TreeStrong)
                        + usize::from(radius > 4.5);
                    (process.support_wall_loops + extra_loop).clamp(1, 4)
                };

                for l in 0..loops {
                    let r = (radius - l as f32 * trunk_lw).max(0.55);
                    let mut arc_chain: Vec<Pt2> = Vec::with_capacity(segs_per_ring + 1);
                    for k in 0..=segs_per_ring {
                        let ang = (k as f32 / segs_per_ring as f32) * 2.0 * PI;
                        let pt = Pt2::new(cx + r * ang.cos(), cy + r * ang.sin());
                        if point_clear(pt) {
                            arc_chain.push(pt);
                        } else if arc_chain.len() >= 2 {
                            push_path(&arc_chain, false, FeatureKind::Support, trunk_lw);
                            arc_chain.clear();
                        } else {
                            arc_chain.clear();
                        }
                    }
                    if arc_chain.len() >= 2 {
                        push_path(&arc_chain, false, FeatureKind::Support, trunk_lw);
                    }
                }

                // First-layer dense base fill respecting `raft_first_layer_density`
                if layer_idx == 0 && process.raft_first_layer_density >= 20.0 && radius > 1.2 {
                    let dens = process.raft_first_layer_density.clamp(20.0, 100.0) / 100.0;
                    let step = (sup_lw / dens).clamp(sup_lw, radius);
                    let mut dy = -radius * 0.80;
                    while dy <= radius * 0.80 {
                        let chord = (radius * radius - dy * dy).max(0.0).sqrt() * 0.88;
                        if chord > 0.40 {
                            let a = Pt2::new(cx - chord, cy + dy);
                            let b = Pt2::new(cx + chord, cy + dy);
                            if point_clear(a) && point_clear(b) {
                                push_path(&[a, b], false, FeatureKind::Support, sup_lw);
                            }
                        }
                        dy += step;
                    }
                }

                // TreeHybrid adds sparse internal cross-ribs in wide trunks for rigidity
                if process.support_style == SupportStyle::TreeHybrid && radius > 3.0 {
                    let r_in = radius * 0.75;
                    let (a, b) = if layer_idx.is_multiple_of(2) {
                        (Pt2::new(cx - r_in, cy), Pt2::new(cx + r_in, cy))
                    } else {
                        (Pt2::new(cx, cy - r_in), Pt2::new(cx, cy + r_in))
                    };
                    if point_clear(a) && point_clear(b) {
                        push_path(&[a, b], false, FeatureKind::Support, trunk_lw);
                    }
                }

                // Dense easy-peel support interface cap on top N layers and bottom M layers
                if is_top_iface || is_bot_iface {
                    let iface_step = if is_top_iface {
                        process.support_interface_spacing.clamp(0.20, 1.50)
                    } else {
                        process.support_bottom_interface_spacing.clamp(0.20, 1.50)
                    };

                    // Optional interface perimeter loop (`support_interface_loop_pattern`)
                    if process.support_interface_loop_pattern {
                        let r_loop = (radius * 0.92).max(0.5);
                        let mut loop_pts: Vec<Pt2> = Vec::with_capacity(segs_per_ring + 1);
                        for k in 0..=segs_per_ring {
                            let ang = (k as f32 / segs_per_ring as f32) * 2.0 * PI;
                            let pt = Pt2::new(cx + r_loop * ang.cos(), cy + r_loop * ang.sin());
                            if point_clear(pt) {
                                loop_pts.push(pt);
                            } else if loop_pts.len() >= 2 {
                                push_path(&loop_pts, false, FeatureKind::SupportInterface, sup_lw);
                                loop_pts.clear();
                            } else {
                                loop_pts.clear();
                            }
                        }
                        if loop_pts.len() >= 2 {
                            push_path(&loop_pts, false, FeatureKind::SupportInterface, sup_lw);
                        }
                    }

                    match process.support_interface_pattern {
                        SupportInterfacePattern::Concentric => {
                            let mut r_c = (radius * 0.88).max(0.45);
                            while r_c >= 0.45 {
                                let mut ring: Vec<Pt2> = Vec::with_capacity(segs_per_ring + 1);
                                for k in 0..=segs_per_ring {
                                    let ang = (k as f32 / segs_per_ring as f32) * 2.0 * PI;
                                    let pt = Pt2::new(cx + r_c * ang.cos(), cy + r_c * ang.sin());
                                    if point_clear(pt) {
                                        ring.push(pt);
                                    } else if ring.len() >= 2 {
                                        push_path(
                                            &ring,
                                            false,
                                            FeatureKind::SupportInterface,
                                            sup_lw,
                                        );
                                        ring.clear();
                                    } else {
                                        ring.clear();
                                    }
                                }
                                if ring.len() >= 2 {
                                    push_path(&ring, false, FeatureKind::SupportInterface, sup_lw);
                                }
                                r_c -= iface_step;
                            }
                        }
                        SupportInterfacePattern::Grid => {
                            for horiz in [true, false] {
                                let mut d = -radius * 0.85;
                                let mut flip = false;
                                while d <= radius * 0.85 {
                                    let chord = (radius * radius - d * d).max(0.0).sqrt() * 0.92;
                                    if chord > 0.35 {
                                        let (a, b, mid) = if horiz {
                                            (
                                                Pt2::new(cx - chord, cy + d),
                                                Pt2::new(cx + chord, cy + d),
                                                Pt2::new(cx, cy + d),
                                            )
                                        } else {
                                            (
                                                Pt2::new(cx + d, cy - chord),
                                                Pt2::new(cx + d, cy + chord),
                                                Pt2::new(cx + d, cy),
                                            )
                                        };
                                        if point_clear(a) && point_clear(b) && point_clear(mid) {
                                            let pair = if flip { [b, a] } else { [a, b] };
                                            push_path(
                                                &pair,
                                                false,
                                                FeatureKind::SupportInterface,
                                                sup_lw,
                                            );
                                        }
                                    }
                                    d += iface_step;
                                    flip = !flip;
                                }
                            }
                        }
                        SupportInterfacePattern::Auto
                        | SupportInterfacePattern::Rectilinear
                        | SupportInterfacePattern::RectilinearInterlaced => {
                            let horiz = process.support_interface_pattern
                                != SupportInterfacePattern::RectilinearInterlaced
                                || layer_idx.is_multiple_of(2);
                            let mut d = -radius * 0.85;
                            let mut flip = false;
                            while d <= radius * 0.85 {
                                let chord = (radius * radius - d * d).max(0.0).sqrt() * 0.92;
                                if chord > 0.35 {
                                    let (a, b, mid) = if horiz {
                                        (
                                            Pt2::new(cx - chord, cy + d),
                                            Pt2::new(cx + chord, cy + d),
                                            Pt2::new(cx, cy + d),
                                        )
                                    } else {
                                        (
                                            Pt2::new(cx + d, cy - chord),
                                            Pt2::new(cx + d, cy + chord),
                                            Pt2::new(cx + d, cy),
                                        )
                                    };
                                    if point_clear(a) && point_clear(b) && point_clear(mid) {
                                        let pair = if flip { [b, a] } else { [a, b] };
                                        push_path(
                                            &pair,
                                            false,
                                            FeatureKind::SupportInterface,
                                            sup_lw,
                                        );
                                    }
                                }
                                d += iface_step;
                                flip = !flip;
                            }
                        }
                    }

                    // Support Ironing on topmost support interface layer
                    if is_topmost_iface && process.support_ironing {
                        let iron_lw = (sup_lw
                            * (process.support_ironing_flow_pct / 100.0).clamp(0.05, 0.35))
                        .max(0.04);
                        let iron_step = process.support_ironing_spacing.clamp(0.06, 0.40);
                        match process.support_ironing_pattern {
                            SupportIroningPattern::Concentric => {
                                let mut r_i = (radius * 0.82).max(0.4);
                                while r_i >= 0.4 {
                                    let mut ring: Vec<Pt2> = Vec::with_capacity(13);
                                    for k in 0..=12 {
                                        let ang = (k as f32 / 12.0) * 2.0 * PI;
                                        let pt =
                                            Pt2::new(cx + r_i * ang.cos(), cy + r_i * ang.sin());
                                        if point_clear(pt) {
                                            ring.push(pt);
                                        }
                                    }
                                    if ring.len() >= 2 {
                                        push_path(
                                            &ring,
                                            false,
                                            FeatureKind::SupportInterface,
                                            iron_lw,
                                        );
                                    }
                                    r_i -= iron_step;
                                }
                            }
                            SupportIroningPattern::Rectilinear
                            | SupportIroningPattern::RectilinearInterlaced => {
                                let horiz = process.support_ironing_pattern
                                    == SupportIroningPattern::Rectilinear
                                    || layer_idx.is_multiple_of(2);
                                let mut d = -radius * 0.80;
                                while d <= radius * 0.80 {
                                    let chord = (radius * radius - d * d).max(0.0).sqrt() * 0.88;
                                    if chord > 0.30 {
                                        let (a, b) = if horiz {
                                            (
                                                Pt2::new(cx - chord, cy + d),
                                                Pt2::new(cx + chord, cy + d),
                                            )
                                        } else {
                                            (
                                                Pt2::new(cx + d, cy - chord),
                                                Pt2::new(cx + d, cy + chord),
                                            )
                                        };
                                        if point_clear(a) && point_clear(b) {
                                            push_path(
                                                &[a, b],
                                                false,
                                                FeatureKind::SupportInterface,
                                                iron_lw,
                                            );
                                        }
                                    }
                                    d += iron_step;
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // Exact per-cell Normal supports respecting `support_base_pattern_spacing`,
            // `support_pattern`, `raft_first_layer_density`/`expansion`, top/bottom interfaces,
            // interface pattern/loops, and support ironing.
            let half_base = support_plan.cell_size * 0.48;
            let half = if layer_idx == 0 {
                half_base + process.raft_first_layer_expansion.clamp(0.0, 4.0) * 0.25
            } else {
                half_base
            };
            let spacing_ratio = (process.support_base_pattern_spacing.clamp(0.8, 8.0)
                / support_plan.cell_size.max(0.5))
            .round()
            .clamp(1.0, 5.0) as usize;
            let density_stride = ((100.0 / process.support_density.clamp(5.0, 60.0)) * 0.25)
                .round()
                .clamp(1.0, 4.0) as usize;
            let stride = if layer_idx == 0 {
                // First layer honors `raft_first_layer_density`
                ((100.0 / process.raft_first_layer_density.clamp(20.0, 100.0))
                    .round()
                    .clamp(1.0, 3.0)) as usize
            } else {
                spacing_ratio.max(density_stride)
            };

            for (ci, cell) in support_plan.cells.iter().enumerate() {
                if z < cell.bot_z || z > cell.top_z {
                    continue;
                }
                let center = Pt2::new(cell.x, cell.y);
                if !point_clear(center) {
                    continue;
                }
                let is_top_iface = z >= cell.interface_z && process.support_interface_layers > 0;
                let is_bot_iface = cell.bot_z > lh * 1.5
                    && z <= cell.bot_interface_z
                    && process.support_interface_bottom_layers > 0;
                let is_topmost_iface = is_top_iface && z >= (cell.top_z - lh * 1.15);

                if is_top_iface || is_bot_iface {
                    let step = if is_top_iface {
                        process.support_interface_spacing.clamp(0.20, 1.50)
                    } else {
                        process.support_bottom_interface_spacing.clamp(0.20, 1.50)
                    };

                    if process.support_interface_loop_pattern {
                        let box_pts = [
                            Pt2::new(cell.x - half, cell.y - half),
                            Pt2::new(cell.x + half, cell.y - half),
                            Pt2::new(cell.x + half, cell.y + half),
                            Pt2::new(cell.x - half, cell.y + half),
                        ];
                        if box_pts.iter().all(|&p| point_clear(p)) {
                            push_path(&box_pts, true, FeatureKind::SupportInterface, sup_lw);
                        }
                    }

                    match process.support_interface_pattern {
                        SupportInterfacePattern::Concentric => {
                            let mut h = half;
                            while h >= 0.25 {
                                let sq = [
                                    Pt2::new(cell.x - h, cell.y - h),
                                    Pt2::new(cell.x + h, cell.y - h),
                                    Pt2::new(cell.x + h, cell.y + h),
                                    Pt2::new(cell.x - h, cell.y + h),
                                ];
                                if sq.iter().all(|&p| point_clear(p)) {
                                    push_path(&sq, true, FeatureKind::SupportInterface, sup_lw);
                                }
                                h -= step;
                            }
                        }
                        SupportInterfacePattern::Grid => {
                            for horiz in [true, false] {
                                let mut off = -half;
                                while off <= half {
                                    let (a, b) = if horiz {
                                        (
                                            Pt2::new(cell.x - half, cell.y + off),
                                            Pt2::new(cell.x + half, cell.y + off),
                                        )
                                    } else {
                                        (
                                            Pt2::new(cell.x + off, cell.y - half),
                                            Pt2::new(cell.x + off, cell.y + half),
                                        )
                                    };
                                    if point_clear(a) && point_clear(b) {
                                        push_path(
                                            &[a, b],
                                            false,
                                            FeatureKind::SupportInterface,
                                            sup_lw,
                                        );
                                    }
                                    off += step;
                                }
                            }
                        }
                        SupportInterfacePattern::Auto
                        | SupportInterfacePattern::Rectilinear
                        | SupportInterfacePattern::RectilinearInterlaced => {
                            let horiz = process.support_interface_pattern
                                != SupportInterfacePattern::RectilinearInterlaced
                                || layer_idx.is_multiple_of(2);
                            let mut off = -half;
                            while off <= half {
                                let (a, b) = if horiz {
                                    (
                                        Pt2::new(cell.x - half, cell.y + off),
                                        Pt2::new(cell.x + half, cell.y + off),
                                    )
                                } else {
                                    (
                                        Pt2::new(cell.x + off, cell.y - half),
                                        Pt2::new(cell.x + off, cell.y + half),
                                    )
                                };
                                if point_clear(a) && point_clear(b) {
                                    push_path(
                                        &[a, b],
                                        false,
                                        FeatureKind::SupportInterface,
                                        sup_lw,
                                    );
                                }
                                off += step;
                            }
                        }
                    }

                    // Support Ironing on topmost normal support interface
                    if is_topmost_iface && process.support_ironing {
                        let iron_lw = (sup_lw
                            * (process.support_ironing_flow_pct / 100.0).clamp(0.05, 0.35))
                        .max(0.04);
                        let iron_step = process.support_ironing_spacing.clamp(0.06, 0.40);
                        let mut off = -half;
                        while off <= half {
                            let a = Pt2::new(cell.x - half, cell.y + off);
                            let b = Pt2::new(cell.x + half, cell.y + off);
                            if point_clear(a) && point_clear(b) {
                                push_path(&[a, b], false, FeatureKind::SupportInterface, iron_lw);
                            }
                            off += iron_step;
                        }
                    }
                } else if ci % stride == 0 {
                    match process.support_pattern {
                        SupportPattern::Rectilinear => {
                            let a = Pt2::new(cell.x - half, cell.y);
                            let b = Pt2::new(cell.x + half, cell.y);
                            if point_clear(a) && point_clear(b) {
                                push_path(&[a, b], false, FeatureKind::Support, sup_lw);
                            }
                        }
                        SupportPattern::RectilinearGrid => {
                            let a = Pt2::new(cell.x - half, cell.y);
                            let b = Pt2::new(cell.x + half, cell.y);
                            let c = Pt2::new(cell.x, cell.y - half);
                            let d = Pt2::new(cell.x, cell.y + half);
                            if point_clear(a) && point_clear(b) {
                                push_path(&[a, b], false, FeatureKind::Support, sup_lw);
                            }
                            if point_clear(c) && point_clear(d) {
                                push_path(&[c, d], false, FeatureKind::Support, sup_lw);
                            }
                        }
                        SupportPattern::Honeycomb => {
                            let hex = [
                                Pt2::new(cell.x - half, cell.y),
                                Pt2::new(cell.x - half * 0.5, cell.y - half * 0.866),
                                Pt2::new(cell.x + half * 0.5, cell.y - half * 0.866),
                                Pt2::new(cell.x + half, cell.y),
                                Pt2::new(cell.x + half * 0.5, cell.y + half * 0.866),
                                Pt2::new(cell.x - half * 0.5, cell.y + half * 0.866),
                            ];
                            if hex.iter().all(|&p| point_clear(p)) {
                                push_path(&hex, true, FeatureKind::Support, sup_lw);
                            }
                        }
                        SupportPattern::Lightning => {
                            // Sparse lower trunk that branches denser near top_z
                            let frac_top = ((z - cell.bot_z) / (cell.top_z - cell.bot_z).max(0.1))
                                .clamp(0.0, 1.0);
                            if frac_top > 0.65 || ci % (stride * 2).max(1) == 0 {
                                let a = Pt2::new(cell.x - half, cell.y - half);
                                let b = Pt2::new(cell.x + half, cell.y + half);
                                if point_clear(a) && point_clear(b) {
                                    push_path(&[a, b], false, FeatureKind::Support, sup_lw);
                                }
                            }
                        }
                        SupportPattern::Hollow => {
                            let box_pts = [
                                Pt2::new(cell.x - half, cell.y - half),
                                Pt2::new(cell.x + half, cell.y - half),
                                Pt2::new(cell.x + half, cell.y + half),
                                Pt2::new(cell.x - half, cell.y + half),
                            ];
                            if box_pts.iter().all(|&p| point_clear(p)) {
                                push_path(&box_pts, true, FeatureKind::Support, sup_lw);
                            }
                        }
                    }
                }
            }
        }
    }

    // 5b. Smooth initial slow-down layers (`slow_down_layers`): ramp extrusion speed linearly
    //     from `first_layer_speed` up to full speed across layers `1..=slow_down_layers`.
    if layer_idx > 0 && layer_idx <= process.slow_down_layers {
        let frac = layer_idx as f32 / (process.slow_down_layers + 1) as f32;
        let base_spd = process.first_layer_speed.max(10.0);
        for seg in &mut segments {
            if seg.kind.is_extrusion() && seg.speed_mm_s > base_spd {
                let target = base_spd + (seg.speed_mm_s - base_spd) * frac;
                let ratio = seg.speed_mm_s / target;
                seg.speed_mm_s = target;
                seg.flow_mm3_s /= ratio;
                seg.time_s *= ratio;
            }
        }
    }

    // 6. Extrusion Rate Smoothing (ERS: clamp abrupt volumetric flow jumps in mm^3/s^2).
    if process.extrusion_rate_smoothing > 0.1 {
        let max_rate = process.extrusion_rate_smoothing.clamp(5.0, 2000.0);
        let mut prev_flow: Option<f32> = None;
        for seg in &mut segments {
            if seg.kind.is_extrusion() && seg.flow_mm3_s > 0.01 {
                if let Some(pf) = prev_flow {
                    let dt = seg.time_s.max(0.002);
                    let max_allowed = pf + max_rate * dt;
                    if seg.flow_mm3_s > max_allowed {
                        let scale = (max_allowed / seg.flow_mm3_s).clamp(0.2, 1.0);
                        seg.flow_mm3_s *= scale;
                        seg.speed_mm_s = (seg.speed_mm_s * scale).max(5.0);
                        seg.time_s /= scale;
                    }
                }
                prev_flow = Some(seg.flow_mm3_s);
            } else {
                prev_flow = None;
            }
        }
    }

    // 6b. Lookahead junction-velocity trapezoidal timing pass (Marlin / Klipper / OrcaSlicer
    //     GCodeTimeEstimator physics) so smooth multi-segment curves glide at cruise speed
    //     instead of assuming a full stop at every micro-segment.
    recompute_lookahead_timings(&mut segments, layer_idx, printer, filament, process);

    // 7. Enforce minimum layer time cooling slowdown.
    let mut layer_time: f32 = segments.iter().map(|s| s.time_s).sum();
    if process.slow_down_for_cooling && layer_time > 0.05 && layer_time < process.min_layer_time_s {
        let factor = (process.min_layer_time_s / layer_time).min(4.0);
        let min_spd = process.min_print_speed.max(5.0);
        for seg in &mut segments {
            if seg.kind.is_extrusion() {
                let new_spd = (seg.speed_mm_s / factor).max(min_spd);
                let ratio = seg.speed_mm_s / new_spd.max(1.0);
                seg.speed_mm_s = new_spd;
                seg.flow_mm3_s /= ratio;
            }
        }
        recompute_lookahead_timings(&mut segments, layer_idx, printer, filament, process);
        layer_time = segments.iter().map(|s| s.time_s).sum();
    }

    let filament_mm: f32 = segments.iter().map(|s| s.e_delta_mm).sum();

    SlicedLayer {
        index: layer_idx,
        z,
        layer_height: lh,
        segments,
        layer_time_s: layer_time,
        filament_mm,
        custom_gcode_note,
    }
}

/// O(N) lookahead junction-velocity & trapezoidal acceleration timing pass matching
/// Marlin/Klipper/OrcaSlicer motion planning (forward + backward deceleration passes).
fn recompute_lookahead_timings(
    segments: &mut [ToolpathSegment],
    layer_idx: usize,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
) {
    let n = segments.len();
    if n == 0 {
        return;
    }
    let is_first = layer_idx == 0;
    let eff_retr_len = if filament.override_retraction {
        filament.retraction_length_override
    } else {
        printer.retraction_length
    };
    let eff_retr_spd = if filament.override_retraction {
        filament.retraction_speed_override
    } else {
        printer.retraction_speed
    }
    .max(5.0);
    let eff_deretr_spd = if filament.override_retraction {
        filament.deretraction_speed_override
    } else {
        printer.deretraction_speed
    }
    .max(5.0);
    let retr_overhead_s = if eff_retr_len > 0.01 {
        eff_retr_len / eff_retr_spd + eff_retr_len / eff_deretr_spd
    } else {
        0.0
    };

    let mut dists = vec![0.0_f32; n];
    let mut ux = vec![0.0_f32; n];
    let mut uy = vec![0.0_f32; n];
    let mut accels = vec![500.0_f32; n];
    let mut jerks = vec![7.0_f32; n];

    for i in 0..n {
        let s = &segments[i];
        let dx = s.to.x - s.from.x;
        let dy = s.to.y - s.from.y;
        let d = (dx * dx + dy * dy).sqrt();
        dists[i] = d;
        if d > 1e-5 {
            ux[i] = dx / d;
            uy[i] = dy / d;
        }
        let fa = if is_first {
            process.first_layer_accel
        } else {
            match s.kind {
                FeatureKind::OuterWall | FeatureKind::OverhangWall => process.outer_wall_accel,
                FeatureKind::InnerWall => process.inner_wall_accel,
                FeatureKind::SparseInfill => process.sparse_infill_accel,
                FeatureKind::SolidInfill | FeatureKind::BottomSurface => {
                    process.internal_solid_infill_accel
                }
                FeatureKind::Bridge => process.bridge_accel,
                FeatureKind::TopSurface => process.top_surface_accel,
                FeatureKind::Travel => process.travel_accel,
                _ => process.normal_accel,
            }
        };
        accels[i] = fa.min(printer.max_accel_mm_s2).max(200.0);
        let fj = if is_first {
            process.first_layer_jerk
        } else {
            match s.kind {
                FeatureKind::OuterWall | FeatureKind::OverhangWall => process.outer_wall_jerk,
                FeatureKind::InnerWall => process.inner_wall_jerk,
                FeatureKind::SparseInfill | FeatureKind::SolidInfill => process.infill_jerk,
                FeatureKind::TopSurface => process.top_surface_jerk,
                FeatureKind::Travel => process.travel_jerk,
                _ => process.xy_jerk,
            }
        };
        jerks[i] = fj.min(printer.max_jerk_xy).clamp(1.0, 30.0);
    }

    // Junction velocity limits between segment i-1 and segment i
    let mut v_junc = vec![0.0_f32; n + 1];
    for i in 1..n {
        let prev = &segments[i - 1];
        let curr = &segments[i];
        if dists[i - 1] <= 1e-5 || dists[i] <= 1e-5 {
            continue;
        }
        let prev_is_travel = prev.kind == FeatureKind::Travel;
        let curr_is_travel = curr.kind == FeatureKind::Travel;
        if prev_is_travel != curr_is_travel || prev.to.dist(curr.from) > 0.05 {
            v_junc[i] = 0.0;
            continue;
        }
        let cos_th = (ux[i - 1] * ux[i] + uy[i - 1] * uy[i]).clamp(-1.0, 1.0);
        let v_min = prev.speed_mm_s.min(curr.speed_mm_s);
        if cos_th > 0.996 {
            v_junc[i] = v_min;
        } else {
            let sin_half = ((1.0 - cos_th) * 0.5).max(1e-6).sqrt();
            let j = jerks[i - 1].min(jerks[i]);
            v_junc[i] = (j * 0.5 / sin_half).min(v_min);
        }
    }

    // Backward deceleration lookahead pass
    for i in (0..n).rev() {
        let max_v0 = (v_junc[i + 1] * v_junc[i + 1] + 2.0 * accels[i] * dists[i]).sqrt();
        if v_junc[i] > max_v0 {
            v_junc[i] = max_v0;
        }
    }
    // Forward acceleration lookahead pass
    for i in 0..n {
        let max_v1 = (v_junc[i] * v_junc[i] + 2.0 * accels[i] * dists[i]).sqrt();
        if v_junc[i + 1] > max_v1 {
            v_junc[i + 1] = max_v1;
        }
    }

    // Exact trapezoidal time per segment
    for i in 0..n {
        let d = dists[i];
        if d <= 1e-6 {
            segments[i].time_s = 0.0;
            continue;
        }
        let v0 = v_junc[i];
        let v1 = v_junc[i + 1];
        let vm = segments[i].speed_mm_s.max(1.0);
        let a = accels[i];
        let v_peak = ((0.5 * (v0 * v0 + v1 * v1) + a * d).max(0.0)).sqrt().min(vm);
        let t_acc = (v_peak - v0).max(0.0) / a;
        let d_acc = (v_peak * v_peak - v0 * v0).max(0.0) / (2.0 * a);
        let t_dec = (v_peak - v1).max(0.0) / a;
        let d_dec = (v_peak * v_peak - v1 * v1).max(0.0) / (2.0 * a);
        let d_cruise = (d - d_acc - d_dec).max(0.0);
        let t_cruise = d_cruise / v_peak.max(1.0);
        let mut t = t_acc + t_cruise + t_dec;
        if segments[i].kind == FeatureKind::Travel
            && !segments[i].no_retract
            && d >= printer.min_travel_before_retract.max(0.5)
        {
            t += retr_overhead_s;
        }
        segments[i].time_s = t;
    }
}

#[allow(clippy::too_many_arguments)]
fn make_segment(
    from: Pt2,
    to: Pt2,
    kind: FeatureKind,
    line_w: f32,
    lh: f32,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    is_first_layer: bool,
    vol_cap: f32,
    fil_area: f32,
) -> ToolpathSegment {
    let dist = from.dist(to);
    let mut speed = match kind {
        FeatureKind::OuterWall => process.outer_wall_speed,
        FeatureKind::InnerWall => process.inner_wall_speed,
        FeatureKind::OverhangWall => {
            if process.enable_overhang_speed {
                process.overhang_speed_25_50.max(10.0)
            } else {
                process.outer_wall_speed
            }
        }
        FeatureKind::SparseInfill => process.infill_speed,
        FeatureKind::SolidInfill => process.solid_infill_speed,
        FeatureKind::TopSurface => {
            if process.ironing_enabled && line_w < process.top_surface_line_width * 0.5 {
                process.ironing_speed.clamp(5.0, 120.0)
            } else {
                process.top_surface_speed
            }
        }
        FeatureKind::BottomSurface => process.solid_infill_speed,
        FeatureKind::Bridge => process.bridge_speed.min(process.internal_bridge_speed.max(10.0)),
        FeatureKind::SkirtBrim => process.first_layer_speed,
        FeatureKind::Support => process.support_speed,
        FeatureKind::SupportInterface => {
            if process.support_ironing && line_w < process.support_line_width * 0.5 {
                process.ironing_speed.clamp(5.0, 120.0)
            } else {
                process.support_interface_speed
            }
        }
        FeatureKind::Travel => process.travel_speed,
    };
    if is_first_layer && kind.is_extrusion() {
        let cap = if kind == FeatureKind::SolidInfill || kind == FeatureKind::BottomSurface {
            process.first_layer_infill_speed
        } else {
            process.first_layer_speed
        };
        speed = speed.min(cap);
    }
    speed = speed.min(printer.max_speed_mm_s).max(5.0);

    let is_bridge = kind == FeatureKind::Bridge;
    let (e_delta, flow) = if kind.is_extrusion() && line_w > 0.01 {
        let bead_area = flow_mm3_per_mm(line_w, lh, is_bridge);
        let max_v = vol_cap.max(1.0) / bead_area;
        if speed > max_v {
            speed = max_v.max(5.0);
        }
        let flow = bead_area * speed;
        let mut flow_mult = if is_bridge {
            filament.flow_ratio * process.bridge_flow.clamp(0.5, 1.3)
        } else {
            filament.flow_ratio
        };
        if is_first_layer {
            flow_mult *= process.first_layer_flow_ratio.clamp(0.5, 1.5);
        } else if kind == FeatureKind::TopSurface {
            flow_mult *= process.top_solid_infill_flow_ratio.clamp(0.5, 1.5);
        } else if kind == FeatureKind::BottomSurface {
            flow_mult *= process.bottom_solid_infill_flow_ratio.clamp(0.5, 1.5);
        }
        let e = (bead_area * dist / fil_area.max(0.1)) * flow_mult;
        (e, flow)
    } else {
        (0.0, 0.0)
    };

    // Per-feature trapezoidal acceleration profile timing.
    let feat_accel = if is_first_layer {
        process.first_layer_accel
    } else {
        match kind {
            FeatureKind::OuterWall | FeatureKind::OverhangWall => process.outer_wall_accel,
            FeatureKind::InnerWall => process.inner_wall_accel,
            FeatureKind::SparseInfill => process.sparse_infill_accel,
            FeatureKind::Bridge => process.bridge_accel,
            FeatureKind::TopSurface => process.top_surface_accel,
            FeatureKind::Travel => process.travel_accel,
            _ => process.normal_accel,
        }
    };
    let accel = feat_accel.min(printer.max_accel_mm_s2).max(200.0);
    let d_accel = (speed * speed) / accel;
    let time_s = if dist >= d_accel {
        dist / speed + speed / accel
    } else {
        2.0 * (dist / accel).sqrt()
    };

    ToolpathSegment {
        from,
        to,
        kind,
        speed_mm_s: speed,
        flow_mm3_s: flow,
        e_delta_mm: e_delta,
        time_s,
        no_retract: false,
    }
}

/// Exact extrusion cross-sectional area (`mm^3/mm`) decompiled from
/// OrcaSlicer 2.5.2 `Slic3r::Flow::mm3_per_mm()` (`0x238c9b0`):
/// - Normal (rounded rectangle): `(width + (PI/4 - 1.0) * height) * height`
///   with `.rodata 0x821bf8 = -0.21460183660255172`.
/// - Bridge (circular cross-section): `width^2 * 0.25 * PI`
///   with `.rodata 0x822e00 = 0.25`, `0x824348 = 3.141592653589793`.
#[inline]
pub fn flow_mm3_per_mm(width: f32, height: f32, is_bridge: bool) -> f32 {
    if is_bridge {
        (width * width * 0.25 * PI).max(0.001)
    } else {
        const ROUNDED_RECT_K: f32 = -0.214_601_84; // PI/4 - 1.0 (orca-slicer .rodata 0x821bf8)
        ((width + ROUNDED_RECT_K * height) * height).max(0.001)
    }
}

/// Exact center-to-center extrusion spacing decompiled from
/// OrcaSlicer 2.5.2 `Slic3r::Flow::rounded_rectangle_extrusion_spacing()` (`0x238c5b0`):
/// `spacing = width + (-0.21460183_f32) * height` (`.rodata 0x821074`).
#[inline]
pub fn rounded_rectangle_extrusion_spacing(width: f32, height: f32) -> f32 {
    const ROUNDED_RECT_K: f32 = -0.214_601_83; // orca-slicer .rodata 0x821074
    (width + ROUNDED_RECT_K * height).max(0.05)
}

/// Exact bridge extrusion spacing decompiled from
/// OrcaSlicer 2.5.2 `Slic3r::Flow::bridge_extrusion_spacing()` (`0x238ca80`):
/// `spacing = width + 0.05` (`.rodata 0x822160`).
#[inline]
#[allow(dead_code)]
pub fn bridge_extrusion_spacing(width: f32) -> f32 {
    width + 0.05
}

fn intersect_triangle_z(tri: &Triangle, z: f32) -> Option<(Pt2, Pt2)> {
    let verts = [tri.v0, tri.v1, tri.v2];
    let mut pts = [Pt2::new(0.0, 0.0); 3];
    let mut n = 0usize;

    for &(i, j) in &[(0, 1), (1, 2), (2, 0)] {
        let a = verts[i];
        let b = verts[j];
        let da = a.z - z;
        let db = b.z - z;
        if (da >= 0.0 && db < 0.0) || (da < 0.0 && db >= 0.0) {
            let t = da / (da - db);
            pts[n] = Pt2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y));
            n += 1;
        }
    }
    if n == 2 {
        // Orient segment consistently using triangle normal so outer boundaries wind CCW.
        let p0 = pts[0];
        let p1 = pts[1];
        let dx = p1.x - p0.x;
        let dy = p1.y - p0.y;
        // Normal projected to XY points outward; right-hand rule for CCW means (dy, -dx) aligns with normal.
        let align = dy * tri.normal.x - dx * tri.normal.y;
        if align >= 0.0 {
            Some((p0, p1))
        } else {
            Some((p1, p0))
        }
    } else {
        None
    }
}

/// Two-pass directed contour stitching:
/// 1. Exact directed vertex matching (`eps_sq = 1e-6`, ~0.001 mm) preserves thin cylinders
///    like the Benchy chimney without jumping across adjacent inner/outer walls.
/// 2. Tight fallback (`eps_sq = 4e-4`, 0.02 mm) closes micro-gaps in non-watertight meshes.
/// Finally applies Douglas-Peucker simplification with `resolution_mm` to keep G-code compact.
fn stitch_contours(raw_segs: &[(Pt2, Pt2)], resolution_mm: f32) -> Vec<Vec<Pt2>> {
    if raw_segs.is_empty() {
        return Vec::new();
    }
    let mut used = vec![false; raw_segs.len()];
    let mut loops: Vec<Vec<Pt2>> = Vec::new();
    let exact_eps_sq = 1e-5_f32; // ~0.003 mm exact vertex match
    let loose_eps_sq = 4e-4_f32; // 0.02 mm micro-gap fallback

    for start_i in 0..raw_segs.len() {
        if used[start_i] {
            continue;
        }
        used[start_i] = true;
        let mut poly = vec![raw_segs[start_i].0, raw_segs[start_i].1];

        loop {
            let tail = *poly.last().unwrap_or(&poly[0]);
            if poly.len() >= 3 && tail.dist_sq(poly[0]) < exact_eps_sq {
                poly.pop();
                break;
            }
            // Pass A: exact directed match (tail -> seg.0)
            let mut best: Option<(usize, bool, f32)> = None;
            for (j, &(a, _b)) in raw_segs.iter().enumerate() {
                if used[j] {
                    continue;
                }
                let d0 = tail.dist_sq(a);
                if d0 < exact_eps_sq && best.is_none_or(|(_, _, bd)| d0 < bd) {
                    best = Some((j, false, d0));
                }
            }
            // Pass B: if no exact directed match, check loop closure within loose tolerance
            if best.is_none() && poly.len() >= 3 && tail.dist_sq(poly[0]) < loose_eps_sq {
                poly.pop();
                break;
            }
            // Pass C: loose directed match first, then reversed only if nothing directed matched
            if best.is_none() {
                for (j, &(a, _b)) in raw_segs.iter().enumerate() {
                    if used[j] {
                        continue;
                    }
                    let d0 = tail.dist_sq(a);
                    if d0 < loose_eps_sq && best.is_none_or(|(_, _, bd)| d0 < bd) {
                        best = Some((j, false, d0));
                    }
                }
            }
            if best.is_none() {
                for (j, &(_a, b)) in raw_segs.iter().enumerate() {
                    if used[j] {
                        continue;
                    }
                    let d1 = tail.dist_sq(b);
                    if d1 < loose_eps_sq && best.is_none_or(|(_, _, bd)| d1 < bd) {
                        best = Some((j, true, d1));
                    }
                }
            }

            if let Some((j, rev, _)) = best {
                used[j] = true;
                let next_pt = if rev { raw_segs[j].0 } else { raw_segs[j].1 };
                if tail.dist_sq(next_pt) > 1e-7 {
                    poly.push(next_pt);
                }
            } else {
                break;
            }
        }

        if poly.len() >= 3 {
            let simplified = simplify_polygon_dp(&poly, resolution_mm);
            if simplified.len() >= 3 && signed_area_2d(&simplified).abs() > 0.10 {
                loops.push(simplified);
            }
        }
    }
    loops
}

fn point_segment_dist_sq(p: Pt2, a: Pt2, b: Pt2) -> f32 {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let len_sq = abx * abx + aby * aby;
    if len_sq < 1e-10 {
        return p.dist_sq(a);
    }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / len_sq).clamp(0.0, 1.0);
    let proj = Pt2::new(a.x + t * abx, a.y + t * aby);
    p.dist_sq(proj)
}

fn dp_recurse(pts: &[Pt2], eps_sq: f32, out: &mut Vec<Pt2>) {
    if pts.len() <= 2 {
        out.push(pts[0]);
        return;
    }
    let a = pts[0];
    let b = pts[pts.len() - 1];
    let mut max_d = -1.0_f32;
    let mut max_i = 0usize;
    for (i, &p) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
        let d = point_segment_dist_sq(p, a, b);
        if d > max_d {
            max_d = d;
            max_i = i;
        }
    }
    if max_d > eps_sq {
        dp_recurse(&pts[..=max_i], eps_sq, out);
        dp_recurse(&pts[max_i..], eps_sq, out);
    } else {
        out.push(a);
    }
}

/// Closed-polygon Douglas-Peucker simplification matching OrcaSlicer `resolution_mm`.
fn simplify_polygon_dp(poly: &[Pt2], tol: f32) -> Vec<Pt2> {
    let n = poly.len();
    if n <= 4 || tol <= 1e-5 {
        return poly.to_vec();
    }
    let eps_sq = tol * tol;
    // Split closed loop at two farthest vertices so DP preserves overall shape cleanly.
    let mut far_i = 0usize;
    let mut max_d = -1.0_f32;
    for (i, &p) in poly.iter().enumerate().skip(1) {
        let d = poly[0].dist_sq(p);
        if d > max_d {
            max_d = d;
            far_i = i;
        }
    }
    if far_i == 0 {
        return poly.to_vec();
    }
    let mut first_half = Vec::with_capacity(far_i + 1);
    first_half.extend_from_slice(&poly[..=far_i]);
    let mut second_half = Vec::with_capacity(n - far_i + 1);
    second_half.extend_from_slice(&poly[far_i..]);
    second_half.push(poly[0]);

    let mut out = Vec::with_capacity(n);
    dp_recurse(&first_half, eps_sq, &mut out);
    dp_recurse(&second_half, eps_sq, &mut out);
    if out.len() >= 3 {
        out
    } else {
        poly.to_vec()
    }
}

pub fn signed_area_2d(poly: &[Pt2]) -> f32 {
    if poly.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0_f32;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum
}

/// Miter-clamped 2D polygon offset (positive = expand CCW, negative = inset CCW).
fn offset_polygon(poly: &[Pt2], delta: f32) -> Vec<Pt2> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = poly[(i + n - 1) % n];
        let curr = poly[i];
        let next = poly[(i + 1) % n];

        let e1x = curr.x - prev.x;
        let e1y = curr.y - prev.y;
        let l1 = (e1x * e1x + e1y * e1y).sqrt();
        let e2x = next.x - curr.x;
        let e2y = next.y - curr.y;
        let l2 = (e2x * e2x + e2y * e2y).sqrt();
        if l1 < 1e-5 || l2 < 1e-5 {
            continue;
        }
        // Outward normal for CCW polygon is (ey, -ex).
        let n1x = e1y / l1;
        let n1y = -e1x / l1;
        let n2x = e2y / l2;
        let n2y = -e2x / l2;

        let bx = n1x + n2x;
        let by = n1y + n2y;
        let blen = (bx * bx + by * by).sqrt();
        if blen < 1e-4 {
            out.push(Pt2::new(curr.x + n1x * delta, curr.y + n1y * delta));
        } else {
            let ux = bx / blen;
            let uy = by / blen;
            let cos_half = (ux * n1x + uy * n1y).clamp(0.45, 1.0);
            let miter = (delta / cos_half).clamp(-delta.abs() * 2.2, delta.abs() * 2.2);
            out.push(Pt2::new(curr.x + ux * miter, curr.y + uy * miter));
        }
    }

    // Reject collapsed/inverted inset polygons.
    let orig_area = signed_area_2d(poly);
    let new_area = signed_area_2d(&out);
    if orig_area * new_area <= 0.0 || new_area.abs() < 0.8 {
        return Vec::new();
    }
    out
}

fn contours_bbox(contours: &[Vec<Pt2>]) -> (f32, f32, f32, f32) {
    let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
    for poly in contours {
        for p in poly {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
    }
    (min_x, max_x, min_y, max_y)
}

fn point_in_poly(p: Pt2, poly: &[Pt2]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let pi = poly[i];
        let pj = poly[j];
        let crosses = (pi.y > p.y) != (pj.y > p.y);
        if crosses {
            let x_int = (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y + 1e-12) + pi.x;
            if p.x < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub(crate) fn point_in_contours(p: Pt2, contours: &[Vec<Pt2>]) -> bool {
    let mut count = 0usize;
    for poly in contours {
        if point_in_poly(p, poly) {
            count += 1;
        }
    }
    count % 2 == 1
}

/// Minimum squared distance from point `p` to any edge of `contours`.
fn min_dist_sq_to_contours(p: Pt2, contours: &[Vec<Pt2>]) -> f32 {
    let mut best = f32::INFINITY;
    for poly in contours {
        let n = poly.len();
        if n < 2 {
            continue;
        }
        for i in 0..n {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            let vx = b.x - a.x;
            let vy = b.y - a.y;
            let len_sq = vx * vx + vy * vy;
            let t = if len_sq > 1e-10 {
                (((p.x - a.x) * vx + (p.y - a.y) * vy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = a.x + vx * t;
            let cy = a.y + vy * t;
            let d2 = (p.x - cx) * (p.x - cx) + (p.y - cy) * (p.y - cy);
            if d2 < best {
                best = d2;
            }
        }
    }
    best
}

/// Scanline hatch clipped cleanly to outer polygons minus hole polygons at an arbitrary angle.
fn hatch_polygons(
    outers: &[Vec<Pt2>],
    holes: &[&Vec<Pt2>],
    spacing: f32,
    angle_deg: f32,
) -> Vec<(Pt2, Pt2)> {
    let rad = angle_deg.to_radians();
    let (c, s) = (rad.cos(), rad.sin());
    let rot = |p: Pt2| Pt2::new(p.x * c + p.y * s, -p.x * s + p.y * c);
    let inv = |p: Pt2| Pt2::new(p.x * c - p.y * s, p.x * s + p.y * c);

    let rot_outers: Vec<Vec<Pt2>> = outers
        .iter()
        .map(|poly| poly.iter().map(|&p| rot(p)).collect())
        .collect();
    let rot_holes: Vec<Vec<Pt2>> = holes
        .iter()
        .map(|poly| poly.iter().map(|&p| rot(p)).collect())
        .collect();

    let (_, _, min_y, max_y) = contours_bbox(&rot_outers);
    if !min_y.is_finite() || !max_y.is_finite() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut y = min_y + spacing * 0.5;
    let mut reverse = false;
    while y < max_y {
        let mut xs: Vec<f32> = Vec::new();
        for poly in rot_outers.iter().chain(rot_holes.iter()) {
            let n = poly.len();
            for i in 0..n {
                let a = poly[i];
                let b = poly[(i + 1) % n];
                if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                    let t = (y - a.y) / (b.y - a.y);
                    xs.push(a.x + t * (b.x - a.x));
                }
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut pair_list: Vec<(Pt2, Pt2)> = Vec::new();
        for chunk in xs.chunks_exact(2) {
            if chunk[1] - chunk[0] > 0.25 {
                let p0 = inv(Pt2::new(chunk[0], y));
                let p1 = inv(Pt2::new(chunk[1], y));
                pair_list.push((p0, p1));
            }
        }
        if reverse {
            for (a, b) in pair_list.into_iter().rev() {
                result.push((b, a));
            }
        } else {
            result.extend(pair_list);
        }
        reverse = !reverse;
        y += spacing;
    }
    result
}

/// Generate sparse infill polylines supporting Gyroid, Crosshatch, Grid, Rectilinear, Honeycomb,
/// Triangles, Lines, Cubic, AdaptiveCubic, Lightning, and Concentric.
#[allow(clippy::too_many_arguments)]
fn generate_infill(
    outers: &[Vec<Pt2>],
    holes: &[&Vec<Pt2>],
    pattern: InfillPattern,
    spacing: f32,
    layer_idx: usize,
    total_layers: usize,
    z: f32,
    direction_deg: f32,
    all_contours: &[Vec<Vec<Pt2>>],
) -> Vec<Vec<Pt2>> {
    match pattern {
        InfillPattern::Concentric => {
            let mut out = Vec::new();
            let step = spacing.max(0.45);
            for poly in outers {
                let mut cur = poly.clone();
                for _ in 0..80 {
                    let next = offset_polygon(&cur, -step);
                    if next.len() < 3 || signed_area_2d(&next) < 0.8 {
                        break;
                    }
                    let mut closed = next.clone();
                    closed.push(next[0]);
                    out.push(closed);
                    cur = next;
                }
            }
            out
        }
        InfillPattern::AdaptiveCubic => {
            // Sparser deep inside, progressively denser closer to top shells
            let progress = (layer_idx as f32 / total_layers.max(1) as f32).clamp(0.0, 1.0);
            let scale = if progress > 0.75 {
                1.0
            } else if progress > 0.45 {
                1.6
            } else {
                2.4
            };
            let z_shift = (z * 12.0) % 60.0;
            let mut out = Vec::new();
            for &ang in &[z_shift, 60.0 + z_shift, 120.0 + z_shift] {
                out.extend(
                    hatch_polygons(outers, holes, spacing * 1.6 * scale, ang)
                        .into_iter()
                        .map(|(a, b)| vec![a, b]),
                );
            }
            out
        }
        InfillPattern::Lightning => {
            // Lightweight top-surface support infill: only emits branches inside regions
            // that have a top surface within the next 18 layers above.
            let lookahead_max = (layer_idx + 18).min(total_layers.saturating_sub(1));
            let needs_support_above = |p: Pt2| -> bool {
                if layer_idx + 18 >= total_layers {
                    return true;
                }
                for check_i in (layer_idx + 2..=lookahead_max).step_by(3) {
                    if let Some(up_c) = all_contours.get(check_i) {
                        if !point_in_contours(p, up_c) {
                            return true;
                        }
                    }
                }
                false
            };
            let ang = if layer_idx.is_multiple_of(2) {
                direction_deg
            } else {
                direction_deg + 90.0
            };
            let raw = hatch_polygons(outers, holes, (spacing * 1.25).max(1.2), ang);
            let mut out = Vec::new();
            for (a, b) in raw {
                let mid = Pt2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                if needs_support_above(mid) || needs_support_above(a) || needs_support_above(b) {
                    out.push(vec![a, b]);
                }
            }
            out
        }
        InfillPattern::Crosshatch => {
            // Alternating diagonal bands switching every 4 layers (OrcaSlicer Crosshatch style)
            let band = (layer_idx / 4) % 2;
            let angle = if band == 0 {
                direction_deg
            } else {
                direction_deg + 90.0
            };
            hatch_polygons(outers, holes, spacing, angle)
                .into_iter()
                .map(|(a, b)| vec![a, b])
                .collect()
        }
        InfillPattern::Rectilinear => {
            let angle = if layer_idx % 2 == 0 {
                direction_deg
            } else {
                direction_deg + 90.0
            };
            hatch_polygons(outers, holes, spacing, angle)
                .into_iter()
                .map(|(a, b)| vec![a, b])
                .collect()
        }
        InfillPattern::Lines => hatch_polygons(outers, holes, spacing, direction_deg)
            .into_iter()
            .map(|(a, b)| vec![a, b])
            .collect(),
        InfillPattern::Grid => {
            let mut out: Vec<Vec<Pt2>> = hatch_polygons(outers, holes, spacing * 1.4, direction_deg)
                .into_iter()
                .map(|(a, b)| vec![a, b])
                .collect();
            out.extend(
                hatch_polygons(outers, holes, spacing * 1.4, direction_deg + 90.0)
                    .into_iter()
                    .map(|(a, b)| vec![a, b]),
            );
            out
        }
        InfillPattern::Triangles | InfillPattern::Cubic => {
            let z_shift = if pattern == InfillPattern::Cubic {
                (z * 12.0) % 60.0
            } else {
                0.0
            };
            let mut out: Vec<Vec<Pt2>> = Vec::new();
            for &ang in &[z_shift, 60.0 + z_shift, 120.0 + z_shift] {
                out.extend(
                    hatch_polygons(outers, holes, spacing * 1.8, ang)
                        .into_iter()
                        .map(|(a, b)| vec![a, b]),
                );
            }
            out
        }
        InfillPattern::Gyroid => {
            // True sinusoidal gyroid-wave infill alternating X/Y wave phase with Z height!
            let (min_x, max_x, min_y, max_y) = contours_bbox(outers);
            let mut lines = Vec::new();
            let step = (spacing * 0.35).clamp(0.8, 2.5);
            let freq = (2.0 * PI) / (spacing * 2.0).max(2.0);
            let amp = spacing * 0.32;
            let phase = z * freq;
            let swap_xy = layer_idx % 2 == 1;

            let is_inside = |p: Pt2| -> bool {
                outers.iter().any(|o| point_in_poly(p, o))
                    && !holes.iter().any(|h| point_in_poly(p, h))
            };

            if !swap_xy {
                let mut y = min_y + spacing * 0.5;
                while y < max_y {
                    let mut chain: Vec<Pt2> = Vec::new();
                    let mut x = min_x;
                    while x <= max_x {
                        let wy = y + amp * (x * freq + phase).sin();
                        let p = Pt2::new(x, wy);
                        if is_inside(p) {
                            chain.push(p);
                        } else if chain.len() >= 2 {
                            lines.push(std::mem::take(&mut chain));
                        } else {
                            chain.clear();
                        }
                        x += step;
                    }
                    if chain.len() >= 2 {
                        lines.push(chain);
                    }
                    y += spacing;
                }
            } else {
                let mut x = min_x + spacing * 0.5;
                while x < max_x {
                    let mut chain: Vec<Pt2> = Vec::new();
                    let mut y = min_y;
                    while y <= max_y {
                        let wx = x + amp * (y * freq + phase).cos();
                        let p = Pt2::new(wx, y);
                        if is_inside(p) {
                            chain.push(p);
                        } else if chain.len() >= 2 {
                            lines.push(std::mem::take(&mut chain));
                        } else {
                            chain.clear();
                        }
                        y += step;
                    }
                    if chain.len() >= 2 {
                        lines.push(chain);
                    }
                    x += spacing;
                }
            }
            lines
        }
        InfillPattern::Honeycomb => {
            // Hexagonal zigzag waves clipped to interior.
            let (min_x, max_x, min_y, max_y) = contours_bbox(outers);
            let mut lines = Vec::new();
            let cell = spacing.max(2.0);
            let step = cell * 0.5;
            let is_inside = |p: Pt2| -> bool {
                outers.iter().any(|o| point_in_poly(p, o))
                    && !holes.iter().any(|h| point_in_poly(p, h))
            };
            let mut row = 0usize;
            let mut y = min_y;
            while y < max_y {
                let mut chain = Vec::new();
                let mut x = min_x;
                let mut col = 0usize;
                while x <= max_x {
                    let zig = if (col + row) % 2 == 0 {
                        cell * 0.28
                    } else {
                        -cell * 0.28
                    };
                    let p = Pt2::new(x, y + zig);
                    if is_inside(p) {
                        chain.push(p);
                    } else if chain.len() >= 2 {
                        lines.push(std::mem::take(&mut chain));
                    } else {
                        chain.clear();
                    }
                    x += step;
                    col += 1;
                }
                if chain.len() >= 2 {
                    lines.push(chain);
                }
                y += cell * 0.866;
                row += 1;
            }
            lines
        }
    }
}

/// Generate a full, valid Marlin / Klipper / Bambu G-code document ready for 3D printing.
/// Rendered thumbnail embedded into exported G-code files for printer screens & web UIs.
#[derive(Debug, Clone)]
pub struct GcodeThumbnail {
    pub width: u32,
    pub height: u32,
    pub png_bytes: Vec<u8>,
    pub rgba: Vec<u8>,
}

/// Convert RGBA8 pixel to 16-bit RGB565.
#[inline]
fn rgb8_to_rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

#[inline]
fn rgb565_dist_sq(a: u16, b: u16) -> u32 {
    let dr = (((a >> 11) & 0x1F) as i32 - ((b >> 11) & 0x1F) as i32) * 8;
    let dg = (((a >> 5) & 0x3F) as i32 - ((b >> 5) & 0x3F) as i32) * 4;
    let db = ((a & 0x1F) as i32 - (b & 0x1F) as i32) * 8;
    (dr * dr + dg * dg + db * db) as u32
}

/// Encode RGBA8 pixels into the MKS / Artillery / Elegoo / QIDI **ColPic v3** binary format
/// (32-byte header with magic `0x05DDC33C`, little-endian RGB565 palette, and 5-bit-banked RLE).
pub fn encode_colpic_v3(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    if width == 0 || height == 0 || rgba.len() != pixel_count * 4 {
        return None;
    }

    // 1. Convert pixels to RGB565 and build frequency histogram.
    let mut rgb565 = Vec::with_capacity(pixel_count);
    let mut freq = std::collections::HashMap::<u16, usize>::new();
    for px in rgba.chunks_exact(4) {
        let c = rgb8_to_rgb565(px[0], px[1], px[2]);
        rgb565.push(c);
        *freq.entry(c).or_insert(0) += 1;
    }

    // 2. Build palette (<= 256 colors, sorted by descending frequency so index 0 is background).
    let mut entries: Vec<(u16, usize)> = freq.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    entries.truncate(256);
    let palette: Vec<u16> = entries.iter().map(|&(c, _)| c).collect();

    let mut lut = std::collections::HashMap::<u16, usize>::with_capacity(palette.len() * 2);
    for (idx, &c) in palette.iter().enumerate() {
        lut.insert(c, idx);
    }

    let mut indices = Vec::with_capacity(pixel_count);
    for &c in &rgb565 {
        let idx = if let Some(&i) = lut.get(&c) {
            i
        } else {
            let best = palette
                .iter()
                .enumerate()
                .min_by_key(|&(_, &pc)| rgb565_dist_sq(c, pc))
                .map(|(i, _)| i)
                .unwrap_or(0);
            lut.insert(c, best);
            best
        };
        indices.push(idx);
    }

    // 3. Encode RLE stream with 5-bit palette banks (`0xE0 | bank`).
    let mut rle = Vec::with_capacity(pixel_count / 2);
    let mut bank: u8 = 0;
    let mut i = 0usize;
    while i < indices.len() {
        let idx = indices[i];
        let mut run = 1usize;
        while i + run < indices.len() && indices[i + run] == idx {
            run += 1;
        }
        let b = (idx >> 5) as u8;
        let lo = (idx & 0x1F) as u8;
        if b != bank {
            rle.push(0xE0 | b);
            bank = b;
        }
        let mut rem = run;
        while rem > 0 {
            let chunk = rem.min(255);
            if chunk <= 6 {
                rle.push(((chunk as u8) << 5) | lo);
            } else {
                rle.push(lo);
                rle.push(chunk as u8);
            }
            rem -= chunk;
        }
        i += run;
    }

    // 4. Assemble 32-byte LE header + palette + RLE, padded to multiple of 3 bytes.
    let pal_bytes = (palette.len() * 2) as u32;
    let rle_bytes = rle.len() as u32;
    let mut bin = Vec::with_capacity(32 + pal_bytes as usize + rle_bytes as usize + 3);
    for word in [
        3u32,
        width,
        height,
        0x05DD_C33Cu32,
        pal_bytes,
        rle_bytes,
        0u32,
        0u32,
    ] {
        bin.extend_from_slice(&word.to_le_bytes());
    }
    for &c in &palette {
        bin.extend_from_slice(&c.to_le_bytes());
    }
    bin.extend_from_slice(&rle);
    while !bin.len().is_multiple_of(3) {
        bin.push(0);
    }
    Some(bin)
}

/// Encode binary ColPic payload using the 6-bit ASCII alphabet (`'0'..='o'` with `'\\'` -> `'~'`).
pub fn colpic_ascii_encode(input: &[u8]) -> String {
    let map6 = |v: u8| -> char {
        let idx = v & 0x3F;
        if idx == 44 {
            '~'
        } else {
            (b'0' + idx) as char
        }
    };
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };
        out.push(map6(b0 >> 2));
        out.push(map6(((b0 & 0x03) << 4) | (b1 >> 4)));
        out.push(map6(((b1 & 0x0F) << 2) | (b2 >> 6)));
        out.push(map6(b2 & 0x3F));
    }
    out
}

/// Write a single ColPic G-code comment block (`;simage:` / `;gimage:` / `;mimage:` + `;;tag:` + `;000...`).
fn write_colpic_gcode_block(out: &mut String, tag: &str, colpic_bin: &[u8]) {
    const LINE_CHARS: usize = 1015;
    let encoded = colpic_ascii_encode(colpic_bin);
    let bytes = encoded.as_bytes();
    let total_chunks = bytes.len().div_ceil(LINE_CHARS).max(1);
    let mut last_line_len = 0usize;
    for (ci, chunk) in bytes.chunks(LINE_CHARS).enumerate() {
        let Ok(s) = std::str::from_utf8(chunk) else {
            continue;
        };
        if ci + 1 == total_chunks {
            let line = format!(";;{tag}:{s}");
            last_line_len = line.len();
            let _ = writeln!(out, "{line}");
        } else {
            let _ = writeln!(out, ";{tag}:{s}");
        }
    }
    // Each ColPic block must occupy an exact multiple of 1024 bytes so the next block
    // (and the G-code body) starts on a 1 KiB boundary, matching Cura/Artillery output:
    // (last_line_len + '\n') + (padding_line_len + '\n') == 1024.
    let mut pad_line_len = 1022_i64 - last_line_len as i64;
    while pad_line_len < 1 {
        pad_line_len += 1024;
    }
    out.push(';');
    for _ in 1..pad_line_len {
        out.push('0');
    }
    out.push('\n');
}

/// ColPic tag for each thumbnail, assigned by size rank (smallest → `simage`,
/// largest → `gimage`, middle → `mimage`) while preserving the configured emission order.
fn colpic_tags_by_size(thumbnails: &[GcodeThumbnail]) -> Vec<&'static str> {
    let n = thumbnails.len().min(3);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| thumbnails[i].width as u64 * thumbnails[i].height as u64);
    let mut tags = vec![""; n];
    match n {
        1 => tags[0] = "gimage",
        2 => {
            tags[order[0]] = "simage";
            tags[order[1]] = "gimage";
        }
        3 => {
            tags[order[0]] = "simage";
            tags[order[1]] = "mimage";
            tags[order[2]] = "gimage";
        }
        _ => {}
    }
    tags
}

/// Encode raw RGBA8 pixels into an in-memory PNG byte buffer.
pub fn encode_rgba_to_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || rgba.len() != (width as usize * height as usize * 4) {
        return None;
    }
    let mut out = Vec::with_capacity((width * height) as usize);
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(out)
}

/// Standard RFC 4648 Base64 encoder (pure Safe Rust, zero external dependencies).
pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[allow(dead_code)]
pub fn generate_full_gcode(
    slice: &SliceResult,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
) -> String {
    generate_full_gcode_with_thumbnails(slice, printer, filament, process, &[])
}

pub fn generate_full_gcode_with_thumbnails(
    slice: &SliceResult,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    thumbnails: &[GcodeThumbnail],
) -> String {
    let thumb_extra: usize = thumbnails.iter().map(|t| t.png_bytes.len() * 2 + 128).sum();
    let mut out = String::with_capacity(slice.total_gcode_lines * 34 + thumb_extra);
    write_gcode_header(&mut out, slice, printer, filament, process, thumbnails);

    let ox = printer.build_volume.x * 0.5;
    let oy = printer.build_volume.y * 0.5;
    let mut retracted = false;
    let total_layers = slice.layers.len().max(1);
    let mut elapsed_s = 0.0_f32;
    let mut last_f: Option<i32>;
    let mut last_accel: Option<i32> = None;
    let mut last_jerk: Option<i32> = None;
    let mut last_fan_pwm: Option<u8> = None;
    let mut e_pos: f64 = 0.0;
    let eff_retr_len = if filament.override_retraction {
        filament.retraction_length_override
    } else {
        printer.retraction_length
    };
    let eff_retr_speed = if filament.override_retraction {
        filament.retraction_speed_override
    } else {
        printer.retraction_speed
    };
    let eff_deretr_speed = if filament.override_retraction {
        filament.deretraction_speed_override
    } else {
        printer.deretraction_speed
    };
    let eff_zhop = if filament.override_retraction {
        filament.z_hop_override
    } else {
        printer.z_hop
    };
    let eff_wipe_dist = if filament.override_retraction {
        filament.wipe_distance_override
    } else {
        printer.wipe_distance
    };
    let z_shrink_scale = 100.0 / filament.shrinkage_z_pct.clamp(95.0, 105.0);
    let z_spd = if process.travel_speed_z > 0.1 {
        process.travel_speed_z.min(printer.max_speed_z)
    } else {
        printer.max_speed_z
    };
    let z_feed = (z_spd * 60.0).clamp(180.0, 3600.0).round() as i32;
    let retr_feed = (eff_retr_speed * 60.0).clamp(300.0, 9000.0).round() as i32;
    let deretr_feed = (eff_deretr_speed * 60.0).clamp(300.0, 9000.0).round() as i32;
    let travel_feed = (process.travel_speed.min(printer.max_speed_mm_s) * 60.0)
        .clamp(1200.0, 30000.0)
        .round() as i32;

    // Always restore absolute positioning + millimeters after custom start G-code / macros
    let _ = writeln!(out, "G90 ; Absolute positioning");
    let _ = writeln!(out, "G21 ; Millimeters");
    if printer.use_relative_e {
        let _ = writeln!(out, "M83 ; Relative extrusion");
    } else {
        let _ = writeln!(out, "M82 ; Absolute extrusion");
        let _ = writeln!(out, "G92 E0");
    }

    // Automatic nozzle-cleaning prime line along the front-left bed edge (unless custom
    // start G-code already contains an explicit G1 X... E... purge line).
    let start_has_explicit_prime = printer
        .machine_start_gcode
        .lines()
        .any(|l| {
            let t = l.trim();
            t.starts_with("G1 ") && t.contains('X') && t.contains('E')
        });
    if !start_has_explicit_prime {
        let y_start = 20.0_f32.min(printer.build_volume.y * 0.15);
        let y_end = (printer.build_volume.y * 0.60).clamp(y_start + 40.0, 140.0);
        let line_len = (y_end - y_start).max(40.0);
        let e_pass = (line_len * 0.08).clamp(4.0, 14.0);
        let _ = writeln!(out, "; Nozzle-cleaning prime line");
        let _ = writeln!(out, "G1 Z2.000 F{z_feed}");
        let _ = writeln!(out, "G1 X5.000 Y{y_start:.3} F6000");
        let _ = writeln!(out, "G1 Z0.280 F{z_feed}");
        if printer.use_relative_e {
            let _ = writeln!(out, "G1 X5.000 Y{y_end:.3} E{e_pass:.4} F1200 ; Prime pass 1");
            let _ = writeln!(out, "G1 X5.400 Y{y_end:.3} F3000");
            let _ = writeln!(out, "G1 X5.400 Y{y_start:.3} E{e_pass:.4} F1200 ; Prime pass 2 (wipe)");
            if eff_retr_len > 0.01 {
                let _ = writeln!(out, "G1 E-{eff_retr_len:.4} F{retr_feed} ; Retract after prime");
                retracted = true;
            }
        } else {
            let _ = writeln!(out, "G92 E0");
            let _ = writeln!(out, "G1 X5.000 Y{y_end:.3} E{e_pass:.5} F1200 ; Prime pass 1");
            let _ = writeln!(out, "G1 X5.400 Y{y_end:.3} F3000");
            let e2 = e_pass * 2.0;
            let _ = writeln!(out, "G1 X5.400 Y{y_start:.3} E{e2:.5} F1200 ; Prime pass 2 (wipe)");
            let _ = writeln!(out, "G92 E0");
            e_pos = 0.0;
            if eff_retr_len > 0.01 {
                e_pos -= eff_retr_len as f64;
                let _ = writeln!(out, "G1 E{e_pos:.5} F{retr_feed} ; Retract after prime");
                retracted = true;
            }
        }
        let _ = writeln!(out, "G1 Z2.000 F{z_feed}");
    }

    let emit_accel = |out: &mut String, last: &mut Option<i32>, target_accel: f32| {
        let a = target_accel.min(printer.max_accel_mm_s2).max(200.0).round() as i32;
        if *last == Some(a) {
            return;
        }
        *last = Some(a);
        match printer.gcode_flavor {
            GcodeFlavor::Klipper => {
                if process.accel_to_decel_enable {
                    let atd = ((a as f32) * (process.accel_to_decel_factor / 100.0).clamp(0.1, 1.0))
                        .round() as i32;
                    let _ = writeln!(out, "SET_VELOCITY_LIMIT ACCEL={a} ACCEL_TO_DECEL={atd}");
                } else {
                    let _ = writeln!(out, "SET_VELOCITY_LIMIT ACCEL={a}");
                }
            }
            GcodeFlavor::Bambu => {
                let _ = writeln!(out, "M204 S{a}");
            }
            GcodeFlavor::Marlin => {
                let _ = writeln!(out, "M204 P{a}");
            }
        }
    };

    let emit_jerk = |out: &mut String, last: &mut Option<i32>, target_jerk: f32| {
        let j = target_jerk.min(printer.max_jerk_xy).clamp(1.0, 30.0).round() as i32;
        if *last == Some(j) {
            return;
        }
        *last = Some(j);
        match printer.gcode_flavor {
            GcodeFlavor::Klipper => {
                let _ = writeln!(out, "SET_VELOCITY_LIMIT SQUARE_CORNER_VELOCITY={j}");
            }
            GcodeFlavor::Marlin => {
                let _ = writeln!(out, "M205 X{j} Y{j}");
            }
            GcodeFlavor::Bambu => {}
        }
    };

    let emit_fan = |out: &mut String, last: &mut Option<u8>, pct: f32| {
        let pwm = ((pct.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8;
        if *last == Some(pwm) {
            return;
        }
        *last = Some(pwm);
        let _ = writeln!(out, "M106 S{pwm}");
    };

    let mut current_tool: usize = 0;
    let mut cur_xy: Option<Pt2> = None;

    for layer in &slice.layers {
        if !printer.before_layer_change_gcode.trim().is_empty() {
            let expanded = expand_gcode_template(
                &printer.before_layer_change_gcode,
                printer,
                filament,
                Some((layer.index, layer.z)),
            );
            let _ = writeln!(out, "{expanded}");
        }
        let _ = writeln!(out, ";LAYER_CHANGE");
        let _ = writeln!(out, ";Z:{:.3}", layer.z);
        let _ = writeln!(out, ";HEIGHT:{:.3}", layer.layer_height);
        if !printer.layer_change_gcode.trim().is_empty() {
            let expanded = expand_gcode_template(
                &printer.layer_change_gcode,
                printer,
                filament,
                Some((layer.index, layer.z)),
            );
            let _ = writeln!(out, "{expanded}");
        }
        if layer.index == 0 && !printer.first_layer_gcode.trim().is_empty() {
            let expanded = expand_gcode_template(
                &printer.first_layer_gcode,
                printer,
                filament,
                Some((0, layer.z)),
            );
            let _ = writeln!(out, "{expanded}");
        }
        let pct = ((layer.index * 100) / total_layers).min(99);
        let rem_min = ((slice.total_time_s - elapsed_s).max(0.0) / 60.0).ceil() as u32;
        if !printer.disable_m73 && (layer.index == 0 || layer.index % 5 == 0) {
            let _ = writeln!(out, "M73 P{pct} R{rem_min}");
        }
        if !printer.timelapse_gcode.trim().is_empty() {
            let tl = expand_gcode_template(
                &printer.timelapse_gcode,
                printer,
                filament,
                Some((layer.index, layer.z)),
            );
            let _ = writeln!(out, "{tl}");
        }
        elapsed_s += layer.layer_time_s;
        if let Some(note) = &layer.custom_gcode_note {
            let _ = writeln!(out, "{note}");
        }
        if layer.index == 1 && (filament.first_layer_nozzle_temp - filament.nozzle_temp).abs() > 0.5 {
            let _ = writeln!(out, "M104 S{:.0} ; Other layers nozzle temp", filament.nozzle_temp);
        }
        if layer.index == 1 && (filament.first_layer_bed_temp - filament.bed_temp).abs() > 0.5 {
            let _ = writeln!(out, "M140 S{:.0} ; Other layers bed temp", filament.bed_temp);
        }
        let eff_no_cool = filament
            .no_cooling_first_layers
            .max(process.disable_fan_first_layers);
        let eff_aux_pct = process.aux_part_fan_pct.max(filament.aux_part_fan_pct);
        if layer.index == eff_no_cool && printer.has_auxiliary_fan && eff_aux_pct > 0.5 {
            let aux_pwm = ((eff_aux_pct.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8;
            let _ = writeln!(out, "M106 P2 S{aux_pwm} ; Auxiliary part cooling fan");
        }
        if layer.index == 0 && printer.support_air_filtration && filament.exhaust_fan_pct > 0.5 {
            let exh_pwm = ((filament.exhaust_fan_pct.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8;
            let _ = writeln!(out, "M106 P3 S{exh_pwm} ; Chamber exhaust / filtration fan");
        }

        // Dynamic layer cooling fan ramp (disable first N layers, ramp to full_fan_speed_at_layer)
        let base_fan_pct = if layer.index < eff_no_cool {
            0.0
        } else {
            let target = filament.fan_percent.min(process.max_fan_speed_pct);
            let full_at = filament
                .full_fan_speed_at_layer
                .max(process.full_fan_speed_at_layer);
            let ramp_span = full_at.saturating_sub(eff_no_cool);
            if ramp_span == 0 {
                target
            } else {
                let step = (layer.index - eff_no_cool + 1).min(ramp_span);
                let frac = step as f32 / ramp_span as f32;
                let min_f = filament
                    .min_fan_speed_pct
                    .max(process.min_fan_speed_pct)
                    .min(target);
                min_f + (target - min_f) * frac
            }
        };
        emit_fan(&mut out, &mut last_fan_pwm, base_fan_pct);

        // Retract on layer change if configured and not already retracted
        if layer.index > 0
            && printer.retract_on_layer_change
            && !retracted
            && eff_retr_len > 0.01
        {
            if printer.use_firmware_retraction {
                let _ = writeln!(out, "G10");
            } else if printer.use_relative_e {
                let _ = writeln!(out, "G1 E-{eff_retr_len:.4} F{retr_feed}");
            } else {
                e_pos -= eff_retr_len as f64;
                let _ = writeln!(out, "G1 E{e_pos:.5} F{retr_feed}");
            }
            retracted = true;
        }

        if !printer.use_relative_e && !retracted && e_pos.abs() > 1e-4 {
            let _ = writeln!(out, "G92 E0");
            e_pos = 0.0;
        }

        let z_out = (layer.z * z_shrink_scale + printer.z_offset).max(0.02);
        let allow_zhop = eff_zhop > 0.01 && layer.z >= printer.retract_lift_above;
        let _ = writeln!(out, "G1 Z{z_out:.3} F{z_feed}");
        last_f = Some(z_feed);

        if process.exclude_objects || process.label_objects != LabelObjectsMode::Disabled {
            match process.label_objects {
                LabelObjectsMode::OctoPrint => {
                    let _ = writeln!(out, "; printing object plate_object");
                }
                LabelObjectsMode::Firmware => {
                    if printer.gcode_flavor == GcodeFlavor::Klipper {
                        let _ = writeln!(out, "EXCLUDE_OBJECT_START NAME=plate_object");
                    }
                }
                LabelObjectsMode::Disabled => {}
            }
        }

        let mut last_kind: Option<FeatureKind> = None;
        for seg in &layer.segments {
            if last_kind != Some(seg.kind) {
                // Multi-material support / support-interface extruder tool change
                if seg.kind.is_extrusion()
                    && (process.support_filament > 0 || process.support_interface_filament > 0)
                {
                    let desired_tool = match seg.kind {
                        FeatureKind::SupportInterface => {
                            if process.support_interface_filament > 0 {
                                process.support_interface_filament - 1
                            } else if process.support_filament > 0 {
                                process.support_filament - 1
                            } else {
                                0
                            }
                        }
                        FeatureKind::Support => {
                            if process.support_filament > 0 {
                                process.support_filament - 1
                            } else if !process.support_interface_not_for_body
                                && process.support_interface_filament > 0
                            {
                                process.support_interface_filament - 1
                            } else {
                                0
                            }
                        }
                        _ => 0,
                    };
                    if desired_tool != current_tool {
                        if process.enable_filament_ramming {
                            let _ = writeln!(out, "; Filament ramming");
                            if printer.use_relative_e {
                                let _ = writeln!(out, "G1 E1.2000 F900");
                                let _ = writeln!(out, "G1 E-2.4000 F2400");
                            } else {
                                e_pos += 1.2;
                                let _ = writeln!(out, "G1 E{e_pos:.5} F900");
                                e_pos -= 2.4;
                                let _ = writeln!(out, "G1 E{e_pos:.5} F2400");
                            }
                        }
                        let _ = writeln!(out, "T{desired_tool}");
                        if !printer.tool_change_gcode.trim().is_empty() {
                            let tc = expand_gcode_template(
                                &printer.tool_change_gcode,
                                printer,
                                filament,
                                Some((layer.index, layer.z)),
                            );
                            let _ = writeln!(out, "{tc}");
                        }
                        current_tool = desired_tool;
                    }
                }
                let _ = writeln!(out, ";TYPE:{}", seg.kind.gcode_type());
                last_kind = Some(seg.kind);

                // Per-feature acceleration & jerk (OrcaSlicer parity)
                let feat_accel = if layer.index == 0 {
                    process.first_layer_accel
                } else {
                    match seg.kind {
                        FeatureKind::OuterWall | FeatureKind::OverhangWall => {
                            process.outer_wall_accel
                        }
                        FeatureKind::InnerWall => process.inner_wall_accel,
                        FeatureKind::SparseInfill => process.sparse_infill_accel,
                        FeatureKind::SolidInfill | FeatureKind::BottomSurface => {
                            process.internal_solid_infill_accel
                        }
                        FeatureKind::Bridge => process.bridge_accel,
                        FeatureKind::TopSurface => process.top_surface_accel,
                        FeatureKind::Travel => process.travel_accel,
                        _ => process.normal_accel,
                    }
                };
                emit_accel(&mut out, &mut last_accel, feat_accel);

                let feat_jerk = if layer.index == 0 {
                    process.first_layer_jerk
                } else {
                    match seg.kind {
                        FeatureKind::OuterWall | FeatureKind::OverhangWall => process.outer_wall_jerk,
                        FeatureKind::InnerWall => process.inner_wall_jerk,
                        FeatureKind::SparseInfill | FeatureKind::SolidInfill => process.infill_jerk,
                        FeatureKind::TopSurface => process.top_surface_jerk,
                        FeatureKind::Travel => process.travel_jerk,
                        _ => process.xy_jerk,
                    }
                };
                emit_jerk(&mut out, &mut last_jerk, feat_jerk);

                // Dynamic overhang/bridge cooling fan boost
                if layer.index >= process.disable_fan_first_layers {
                    if matches!(seg.kind, FeatureKind::OverhangWall | FeatureKind::Bridge) {
                        emit_fan(
                            &mut out,
                            &mut last_fan_pwm,
                            process.overhang_fan_pct.max(base_fan_pct),
                        );
                    } else {
                        emit_fan(&mut out, &mut last_fan_pwm, base_fan_pct);
                    }
                }
            }

            let x = seg.to.x + ox;
            let y = seg.to.y + oy;
            let f = (seg.speed_mm_s * 60.0).round() as i32;
            if seg.kind == FeatureKind::Travel {
                let travel_dist = seg.from.dist(seg.to);
                let should_retract = !retracted
                    && !seg.no_retract
                    && eff_retr_len > 0.01
                    && travel_dist >= printer.min_travel_before_retract.max(0.5);
                if should_retract {
                    if printer.wipe_while_retracting && eff_wipe_dist > 0.1 && travel_dist > 0.5 {
                        let w = eff_wipe_dist.min(travel_dist * 0.4);
                        let dx = (seg.to.x - seg.from.x) / travel_dist;
                        let dy = (seg.to.y - seg.from.y) / travel_dist;
                        let wx = seg.from.x + ox + dx * w;
                        let wy = seg.from.y + oy + dy * w;
                        if printer.use_firmware_retraction {
                            let _ = writeln!(out, "G10");
                            let _ = writeln!(out, "G1 X{wx:.3} Y{wy:.3} F{retr_feed}");
                        } else if printer.use_relative_e {
                            let _ = writeln!(
                                out,
                                "G1 X{wx:.3} Y{wy:.3} E-{eff_retr_len:.4} F{retr_feed}"
                            );
                        } else {
                            e_pos -= eff_retr_len as f64;
                            let _ = writeln!(out, "G1 X{wx:.3} Y{wy:.3} E{e_pos:.5} F{retr_feed}");
                        }
                        last_f = Some(retr_feed);
                    } else if printer.use_firmware_retraction {
                        let _ = writeln!(out, "G10");
                    } else if printer.use_relative_e {
                        let _ = writeln!(out, "G1 E-{eff_retr_len:.4} F{retr_feed}");
                        last_f = Some(retr_feed);
                    } else {
                        e_pos -= eff_retr_len as f64;
                        let _ = writeln!(out, "G1 E{e_pos:.5} F{retr_feed}");
                        last_f = Some(retr_feed);
                    }
                    if allow_zhop {
                        let _ = writeln!(out, "G1 Z{:.3} F{z_feed}", z_out + eff_zhop);
                        last_f = Some(z_feed);
                    }
                    retracted = true;
                }
                let v_cmt = if process.verbose_gcode { " ; travel" } else { "" };
                if last_f == Some(f) {
                    let _ = writeln!(out, "G1 X{x:.3} Y{y:.3}{v_cmt}");
                } else {
                    let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} F{f}{v_cmt}");
                    last_f = Some(f);
                }
                cur_xy = Some(seg.to);
            } else {
                // Guarantee a retracted, Z-hopped non-extruding travel move to `seg.from`
                // whenever the toolhead isn't already at `seg.from` (e.g. start of every layer
                // or after the prime line) so we NEVER drag an extrusion blob across the part!
                let needs_initial_travel =
                    cur_xy.is_none_or(|p| p.dist(seg.from) > 0.05);
                if needs_initial_travel {
                    let fx = seg.from.x + ox;
                    let fy = seg.from.y + oy;
                    if !retracted && eff_retr_len > 0.01 {
                        if printer.use_firmware_retraction {
                            let _ = writeln!(out, "G10");
                        } else if printer.use_relative_e {
                            let _ = writeln!(out, "G1 E-{eff_retr_len:.4} F{retr_feed}");
                        } else {
                            e_pos -= eff_retr_len as f64;
                            let _ = writeln!(out, "G1 E{e_pos:.5} F{retr_feed}");
                        }
                        retracted = true;
                    }
                    if allow_zhop {
                        let _ = writeln!(out, "G1 Z{:.3} F{z_feed}", z_out + eff_zhop);
                    }
                    let _ = writeln!(out, "G1 X{fx:.3} Y{fy:.3} F{travel_feed}");
                    let _ = writeln!(out, "G1 Z{z_out:.3} F{z_feed}");
                    last_f = Some(z_feed);
                }
                if retracted {
                    if allow_zhop && !needs_initial_travel {
                        let _ = writeln!(out, "G1 Z{z_out:.3} F{z_feed}");
                        last_f = Some(z_feed);
                    }
                    let deretr_len = (eff_retr_len + printer.retract_restart_extra).max(0.0);
                    if printer.use_firmware_retraction {
                        let _ = writeln!(out, "G11");
                    } else if printer.use_relative_e {
                        let _ = writeln!(out, "G1 E{deretr_len:.4} F{deretr_feed}");
                        last_f = Some(deretr_feed);
                    } else {
                        e_pos += deretr_len as f64;
                        let _ = writeln!(out, "G1 E{e_pos:.5} F{deretr_feed}");
                        last_f = Some(deretr_feed);
                    }
                    retracted = false;
                }
                let e_val = if printer.use_relative_e {
                    seg.e_delta_mm as f64
                } else {
                    e_pos += seg.e_delta_mm as f64;
                    e_pos
                };
                if last_f == Some(f) {
                    if process.verbose_gcode {
                        let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} E{e_val:.5} ; {}", seg.kind.gcode_type());
                    } else {
                        let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} E{e_val:.5}");
                    }
                } else {
                    if process.verbose_gcode {
                        let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} E{e_val:.5} F{f} ; {}", seg.kind.gcode_type());
                    } else {
                        let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} E{e_val:.5} F{f}");
                    }
                    last_f = Some(f);
                }
                cur_xy = Some(seg.to);
            }
        }
        if (process.exclude_objects || process.label_objects != LabelObjectsMode::Disabled)
            && process.label_objects == LabelObjectsMode::Firmware
            && printer.gcode_flavor == GcodeFlavor::Klipper
        {
            let _ = writeln!(out, "EXCLUDE_OBJECT_END NAME=plate_object");
        }
    }

    // Custom Filament End G-code
    if !filament.filament_end_gcode.trim().is_empty() {
        let fil_end = expand_gcode_template(&filament.filament_end_gcode, printer, filament, None);
        let _ = writeln!(out, "{fil_end}");
    }

    // Custom Machine End G-code (expanded with printer/filament placeholders)
    let _ = writeln!(out, ";END_GCODE");
    let end_gcode = expand_gcode_template(&printer.machine_end_gcode, printer, filament, None);
    let _ = writeln!(out, "{end_gcode}");

    // OrcaSlicer-compatible CONFIG_BLOCK summary for traceability
    let _ = writeln!(out, "; CONFIG_BLOCK_START");
    let _ = writeln!(out, "; printer_model = {} {}", printer.vendor, printer.name);
    let _ = writeln!(out, "; gcode_flavor = {}", printer.gcode_flavor.header_id());
    let _ = writeln!(out, "; layer_height = {:.3}", process.layer_height);
    let _ = writeln!(out, "; first_layer_height = {:.3}", process.first_layer_height);
    let _ = writeln!(out, "; wall_loops = {}", process.wall_loops);
    let _ = writeln!(out, "; top_shell_layers = {}", process.top_shell_layers);
    let _ = writeln!(out, "; bottom_shell_layers = {}", process.bottom_shell_layers);
    let _ = writeln!(out, "; sparse_infill_density = {:.0}%", process.sparse_infill_density);
    let _ = writeln!(out, "; sparse_infill_pattern = {}", process.sparse_infill_pattern.label());
    let _ = writeln!(out, "; enable_support = {}", usize::from(process.enable_support));
    let _ = writeln!(out, "; support_type = {}", process.support_type.label());
    let _ = writeln!(out, "; support_threshold_angle = {:.0}", process.overhang_threshold_deg);
    let _ = writeln!(out, "; support_critical_regions_only = {}", usize::from(process.support_critical_regions_only));
    let _ = writeln!(out, "; dont_support_bridges = {}", usize::from(process.dont_support_bridges));
    let _ = writeln!(out, "; resolution = {:.4}", process.resolution_mm);
    let _ = writeln!(out, "; seam_gap = {:.0}%", process.seam_gap_pct);
    let _ = writeln!(out, "; staggered_inner_seams = {}", usize::from(process.staggered_inner_seams));
    let _ = writeln!(out, "; reduce_crossing_wall = {}", usize::from(process.avoid_crossing_wall));
    let _ = writeln!(out, "; reduce_infill_retraction = {}", usize::from(process.reduce_infill_retraction));
    let _ = writeln!(out, "; ensure_vertical_shell_thickness = {}", usize::from(process.ensure_vertical_shell_thickness));
    let _ = writeln!(out, "; bridge_line_width = {:.2}", process.bridge_line_width);
    let _ = writeln!(out, "; bridge_density = {:.0}%", process.bridge_density_pct);
    let _ = writeln!(out, "; retraction_length = {:.2}", printer.retraction_length);
    let _ = writeln!(out, "; z_hop = {:.2}", printer.z_hop);
    let _ = writeln!(out, "; use_relative_e_distances = {}", usize::from(printer.use_relative_e));
    let _ = writeln!(out, "; thumbnails = {}", printer.thumbnail_summary());
    let _ = writeln!(out, "; CONFIG_BLOCK_END");

    if process.gcode_add_line_number {
        let mut numbered = String::with_capacity(out.len() + out.len() / 5);
        let mut n: usize = 1;
        for line in out.lines() {
            let trimmed = line.trim_start();
            if trimmed.is_empty() || trimmed.starts_with(';') {
                numbered.push_str(line);
                numbered.push('\n');
            } else {
                let _ = writeln!(numbered, "N{n} {line}");
                n += 1;
            }
        }
        return numbered;
    }
    out
}

/// Generate a fast G-code preview snippet for a specific layer (used in the right Inspector).
pub fn generate_gcode_snippet(
    slice: &SliceResult,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    layer_idx: usize,
    max_lines: usize,
) -> Vec<String> {
    let mut header = String::new();
    if layer_idx == 0 {
        write_gcode_header(&mut header, slice, printer, filament, process, &[]);
    }
    let mut lines: Vec<String> = header.lines().map(ToString::to_string).collect();

    if let Some(layer) = slice.layers.get(layer_idx) {
        let ox = printer.build_volume.x * 0.5;
        let oy = printer.build_volume.y * 0.5;
        lines.push(format!(";LAYER_CHANGE  #{} / {}", layer.index + 1, slice.layers.len()));
        lines.push(format!(";Z:{:.3}  HEIGHT:{:.3}", layer.z, layer.layer_height));
        if let Some(note) = &layer.custom_gcode_note {
            lines.push(note.clone());
        }
        let mut last_kind: Option<FeatureKind> = None;
        for seg in &layer.segments {
            if lines.len() >= max_lines {
                lines.push(format!(
                    "; ... ({} more moves in this layer)",
                    layer.segments.len().saturating_sub(lines.len())
                ));
                break;
            }
            if last_kind != Some(seg.kind) {
                lines.push(format!(";TYPE:{}", seg.kind.gcode_type()));
                last_kind = Some(seg.kind);
            }
            let x = seg.to.x + ox;
            let y = seg.to.y + oy;
            let f = seg.speed_mm_s * 60.0;
            if seg.kind == FeatureKind::Travel {
                lines.push(format!("G0 X{x:.2} Y{y:.2} F{f:.0}"));
            } else {
                lines.push(format!(
                    "G1 X{x:.2} Y{y:.2} E{:.4} F{f:.0}",
                    seg.e_delta_mm
                ));
            }
        }
    }
    lines
}

fn write_gcode_header(
    out: &mut String,
    slice: &SliceResult,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    thumbnails: &[GcodeThumbnail],
) {
    // MKS / Artillery / Elegoo / QIDI TFT firmwares scan the very start of the G-code file
    // for ColPic blocks (`;simage:`, `;gimage:`, `;mimage:`).
    if printer.emit_thumbnails
        && matches!(
            printer.thumbnail_format,
            ThumbnailFormat::ColPic | ThumbnailFormat::ColPicAndPng
        )
        && !thumbnails.is_empty()
    {
        let tags = colpic_tags_by_size(thumbnails);
        for (idx, thumb) in thumbnails.iter().take(tags.len()).enumerate() {
            if let Some(colpic_bin) = encode_colpic_v3(thumb.width, thumb.height, &thumb.rgba) {
                write_colpic_gcode_block(out, tags[idx], &colpic_bin);
            }
        }
    }

    let _ = writeln!(out, "; HEADER_BLOCK_START");
    let _ = writeln!(out, "; generated by FerriSlicer 0.0.1 (Rust Parallel Engine)");
    let _ = writeln!(out, "; gcode_flavor = {}", printer.gcode_flavor.header_id());
    let _ = writeln!(out, "; flavor: {}", printer.gcode_flavor.label());
    let _ = writeln!(out, "; printer_model = {} {}", printer.vendor, printer.name);
    let _ = writeln!(out, "; nozzle_diameter = {:.2}", printer.nozzle_diameter);
    let _ = writeln!(out, "; filament_type = {}", filament.material);
    let _ = writeln!(out, "; filament: {} ({})", filament.display_name(), filament.material);
    let _ = writeln!(out, "; process: {}", process.name);
    let _ = writeln!(out, "; total layers count = {}", slice.layers.len());
    let _ = writeln!(
        out,
        "; estimated printing time (normal mode) = {}",
        SliceResult::format_duration(slice.total_time_s)
    );
    let _ = writeln!(
        out,
        "; filament used [mm] = {:.2}",
        slice.total_filament_mm
    );
    let _ = writeln!(out, "; filament used [g] = {:.2}", slice.total_filament_g);
    let _ = writeln!(out, "; HEADER_BLOCK_END");

    // Embed PNG Base64 thumbnails when printer uses PNG or ColPic+PNG
    if printer.emit_thumbnails
        && matches!(
            printer.thumbnail_format,
            ThumbnailFormat::Png | ThumbnailFormat::ColPicAndPng
        )
        && !thumbnails.is_empty()
    {
        let _ = writeln!(out, "; THUMBNAIL_BLOCK_START");
        for thumb in thumbnails {
            let b64 = base64_encode(&thumb.png_bytes);
            let _ = writeln!(
                out,
                "; thumbnail begin {}x{} {}",
                thumb.width,
                thumb.height,
                b64.len()
            );
            for chunk in b64.as_bytes().chunks(78) {
                if let Ok(line) = std::str::from_utf8(chunk) {
                    let _ = writeln!(out, "; {line}");
                }
            }
            let _ = writeln!(out, "; thumbnail end");
        }
        let _ = writeln!(out, "; THUMBNAIL_BLOCK_END");
    }

    // Custom Machine Start G-code (expanded with OrcaSlicer-compatible placeholders)
    let _ = writeln!(out, ";START_GCODE");
    let start_gcode = expand_gcode_template(&printer.machine_start_gcode, printer, filament, None);
    let _ = writeln!(out, "{start_gcode}");

    // Active heated chamber & adaptive bed mesh commands
    let target_chamber = if filament.chamber_temp > 10.0 {
        filament.chamber_temp
    } else {
        printer.chamber_temp
    };
    if printer.support_chamber_temp_control && target_chamber > 10.0 {
        let _ = writeln!(
            out,
            "M141 S{:.0} ; Set active chamber temperature",
            target_chamber
        );
    }
    if printer.adaptive_bed_mesh
        && printer.gcode_flavor == GcodeFlavor::Klipper
        && !start_gcode.contains("BED_MESH_CALIBRATE")
    {
        let _ = writeln!(out, "BED_MESH_CALIBRATE ADAPTIVE=1 ; Klipper adaptive mesh");
    }

    // Best-supported firmware dialect commands for acceleration, limits, pressure advance & object exclusion
    let accel = process.normal_accel.min(printer.max_accel_mm_s2);
    let travel_accel = process.travel_accel.min(printer.max_accel_mm_s2);
    match printer.gcode_flavor {
        GcodeFlavor::Klipper => {
            let _ = writeln!(
                out,
                "SET_VELOCITY_LIMIT VELOCITY={:.0} ACCEL={:.0}",
                printer.max_speed_mm_s, accel
            );
            if filament.pressure_advance_enabled && filament.pressure_advance > 0.0 {
                let _ = writeln!(
                    out,
                    "SET_PRESSURE_ADVANCE ADVANCE={:.4}",
                    filament.pressure_advance
                );
            }
            if process.exclude_objects {
                let _ = writeln!(out, "EXCLUDE_OBJECT_DEFINE NAME=plate_part_1");
            }
        }
        GcodeFlavor::Bambu => {
            let _ = writeln!(out, "M204 S{:.0} ; Bambu acceleration", accel);
            if filament.pressure_advance_enabled && filament.pressure_advance > 0.0 {
                let _ = writeln!(
                    out,
                    "M900 K{:.4} L1000 M10 ; Bambu pressure advance",
                    filament.pressure_advance
                );
            }
        }
        GcodeFlavor::Marlin => {
            if printer.emit_machine_limits_to_gcode {
                let _ = writeln!(
                    out,
                    "M201 X{:.0} Y{:.0} Z{:.0} E{:.0} ; Max accelerations",
                    printer.max_accel_mm_s2,
                    printer.max_accel_mm_s2,
                    printer.max_accel_z,
                    printer.max_accel_e
                );
                let _ = writeln!(
                    out,
                    "M203 X{:.0} Y{:.0} Z{:.0} E{:.0} ; Max feedrates",
                    printer.max_speed_mm_s,
                    printer.max_speed_mm_s,
                    printer.max_speed_z,
                    printer.max_speed_e
                );
            }
            let _ = writeln!(
                out,
                "M204 P{:.0} T{:.0} ; Marlin print/travel acceleration",
                accel, travel_accel
            );
            if filament.pressure_advance_enabled && filament.pressure_advance > 0.0 {
                let _ = writeln!(
                    out,
                    "M900 K{:.4} ; Marlin linear advance",
                    filament.pressure_advance
                );
            }
            if process.exclude_objects {
                let _ = writeln!(out, "M486 S0 ; Marlin cancel-object index");
            }
        }
    }

    // Custom Filament Start G-code
    if !filament.filament_start_gcode.trim().is_empty() {
        let fil_start = expand_gcode_template(&filament.filament_start_gcode, printer, filament, None);
        let _ = writeln!(out, "{fil_start}");
    }
}

/// Expand OrcaSlicer-compatible G-code template placeholders (`[first_layer_temperature]`,
/// `[first_layer_bed_temperature]`, `[nozzle_diameter]`, `[bed_size_x]`, `[bed_size_y]`,
/// `[bed_present_y]`, `[layer_num]`, `[layer_z]`).
pub fn expand_gcode_template(
    template: &str,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    layer_ctx: Option<(usize, f32)>,
) -> String {
    let mut s = template
        .replace(
            "[first_layer_temperature]",
            &format!("{:.0}", filament.first_layer_nozzle_temp),
        )
        .replace(
            "{first_layer_temperature[0]}",
            &format!("{:.0}", filament.first_layer_nozzle_temp),
        )
        .replace(
            "{nozzle_temperature_initial_layer[0]}",
            &format!("{:.0}", filament.first_layer_nozzle_temp),
        )
        .replace(
            "[first_layer_bed_temperature]",
            &format!("{:.0}", filament.first_layer_bed_temp),
        )
        .replace(
            "{first_layer_bed_temperature[0]}",
            &format!("{:.0}", filament.first_layer_bed_temp),
        )
        .replace(
            "{bed_temperature_initial_layer_single}",
            &format!("{:.0}", filament.first_layer_bed_temp),
        )
        .replace(
            "[nozzle_temperature]",
            &format!("{:.0}", filament.nozzle_temp),
        )
        .replace(
            "{nozzle_temperature[0]}",
            &format!("{:.0}", filament.nozzle_temp),
        )
        .replace("[bed_temperature]", &format!("{:.0}", filament.bed_temp))
        .replace("{bed_temperature[0]}", &format!("{:.0}", filament.bed_temp))
        .replace(
            "[temperature_vitrification]",
            &format!("{:.0}", filament.softening_temp),
        )
        .replace(
            "{temperature_vitrification[0]}",
            &format!("{:.0}", filament.softening_temp),
        )
        .replace(
            "[nozzle_diameter]",
            &format!("{:.2}", printer.nozzle_diameter),
        )
        .replace("[bed_size_x]", &format!("{:.0}", printer.build_volume.x))
        .replace("[bed_size_y]", &format!("{:.0}", printer.build_volume.y))
        .replace(
            "[bed_present_y]",
            &format!("{:.0}", printer.build_volume.y * 0.9),
        )
        .replace("[max_accel]", &format!("{:.0}", printer.max_accel_mm_s2));
    if let Some((idx, z)) = layer_ctx {
        s = s
            .replace("[layer_num]", &format!("{}", idx + 1))
            .replace("[layer_z]", &format!("{z:.3}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{make_calibration_cube, Transform};
    use crate::profiles::SupportType;

    #[test]
    fn slice_calibration_cube_should_produce_valid_layers_and_gcode() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(20.0),
            transform: Transform::default(),
            visible: true,
            color: [79, 156, 249],
            filament_slot: 0,
        };
        let printer = PrinterProfile::presets().remove(0);
        let filament = FilamentProfile::presets().remove(0);
        let process = ProcessProfile::presets().remove(2);

        let res = slice_plate(&[obj], &printer, &filament, &process, &CalibrationHook::None);
        assert_eq!(res.layers.len(), 100);
        assert!(res.total_filament_mm > 100.0);
        assert!(res.total_time_s > 60.0);

        let gcode = generate_full_gcode(&res, &printer, &filament, &process);
        assert!(gcode.contains(";LAYER_CHANGE"));
        assert!(gcode.contains(";TYPE:Outer wall"));
        assert!(gcode.contains("; gcode_flavor = "));

        // Verify PNG thumbnail encoding + Base64 embedding in G-code
        let rgba = vec![80u8, 160, 250, 255].repeat(16 * 16);
        let png_bytes = encode_rgba_to_png(16, 16, &rgba).expect("valid PNG bytes");
        assert_eq!(&png_bytes[0..4], b"\x89PNG");
        let thumb = GcodeThumbnail {
            width: 16,
            height: 16,
            png_bytes,
            rgba,
        };
        let gcode_with_thumb =
            generate_full_gcode_with_thumbnails(&res, &printer, &filament, &process, &[thumb]);
        assert!(gcode_with_thumb.contains("; THUMBNAIL_BLOCK_START"));
        assert!(gcode_with_thumb.contains("; thumbnail begin 16x16 "));
        assert!(gcode_with_thumb.contains("iVBORw0KGgo")); // Base64 PNG magic header
        assert!(gcode_with_thumb.contains("; thumbnail end"));
        assert!(gcode_with_thumb.contains(";START_GCODE"));
        assert!(gcode_with_thumb.contains(";FIRST_LAYER_START"));
        assert!(gcode_with_thumb.contains(";END_GCODE"));
    }

    #[test]
    fn decompiled_orcaslicer_flow_formulas_match_binary_constants() {
        // Slic3r::Flow::mm3_per_mm (0x238c9b0): (0.42 + (PI/4 - 1)*0.20) * 0.20 = 0.07541593
        let area = flow_mm3_per_mm(0.42, 0.20, false);
        assert!((area - 0.075_415_93).abs() < 1e-5, "got {area}");
        // Bridge circular cross-section (0x238c9b0): 0.40^2 * 0.25 * PI = 0.12566371
        let bridge = flow_mm3_per_mm(0.40, 0.20, true);
        assert!((bridge - 0.125_663_71).abs() < 1e-5, "got {bridge}");
        // Slic3r::Flow::rounded_rectangle_extrusion_spacing (0x238c5b0): 0.42 - 0.21460183*0.20 = 0.37707964
        let spacing = rounded_rectangle_extrusion_spacing(0.42, 0.20);
        assert!((spacing - 0.377_079_64).abs() < 1e-5, "got {spacing}");
        // Slic3r::Flow::bridge_extrusion_spacing (0x238ca80): 0.40 + 0.05 = 0.45
        assert!((bridge_extrusion_spacing(0.40) - 0.45).abs() < 1e-5);
    }

    #[test]
    fn layer_z_is_nozzle_top_height_and_z_feed_respects_max_speed_z() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(10.0),
            transform: Transform::default(),
            visible: true,
            color: [79, 156, 249],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro")
            .expect("Sidewinder X3 Pro exists");
        assert_eq!(printer.thumbnail_format, ThumbnailFormat::ColPic);
        assert_eq!(
            printer.best_thumbnail_sizes(),
            &[(85, 85), (230, 230), (170, 170)]
        );
        assert!(!printer.use_relative_e);

        let filament = FilamentProfile::presets().remove(0);
        let mut process = ProcessProfile::presets().remove(2);
        process.first_layer_height = 0.25;
        process.layer_height = 0.20;

        let res = slice_plate(&[obj], &printer, &filament, &process, &CalibrationHook::None);
        assert!((res.layers[0].z - 0.25).abs() < 1e-4, "layer 0 z = {}", res.layers[0].z);
        assert!((res.layers[1].z - 0.45).abs() < 1e-4, "layer 1 z = {}", res.layers[1].z);

        let gcode = generate_full_gcode(&res, &printer, &filament, &process);
        assert!(gcode.contains(";Z:0.250"));
        assert!(gcode.contains("G1 Z0.250 F720"));
        assert!(!gcode.contains("Z0.125"));
        assert!(gcode.contains("M82 ; Absolute extrusion"));
        assert!(gcode.contains("M204 P"));
        assert!(gcode.contains("; CONFIG_BLOCK_START"));
        assert!(gcode.contains("; CONFIG_BLOCK_END"));
    }

    #[test]
    fn benchmark_boat_has_continuous_chimney_and_intermediate_top_surfaces() {
        let obj = SceneObject {
            id: 1,
            name: "Boat".to_string(),
            mesh: crate::mesh::make_benchmark_boat(),
            transform: Transform::default(),
            visible: true,
            color: [249, 115, 22],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro")
            .expect("Sidewinder X3 Pro exists");
        let filament = FilamentProfile::presets().remove(0);
        let process = ProcessProfile::presets().remove(2); // 0.20mm Standard

        let res = slice_plate(&[obj], &printer, &filament, &process, &CalibrationHook::None);
        assert!(res.layers.len() > 100);
        // Every layer from base to top of chimney must contain extrusion segments (no missing chimney!)
        let empty_layers: Vec<usize> = res
            .layers
            .iter()
            .filter(|l| l.segments.iter().all(|s| !s.kind.is_extrusion()))
            .map(|l| l.index)
            .collect();
        assert!(
            empty_layers.is_empty(),
            "Found empty layers in boat slice: {empty_layers:?}"
        );
        // Intermediate top surfaces (deck / cabin roof) must be detected, not only the very top layer
        let top_layers = res
            .layers
            .iter()
            .filter(|l| l.segments.iter().any(|s| s.kind == FeatureKind::TopSurface))
            .count();
        assert!(
            top_layers >= 3,
            "Expected multiple intermediate TopSurface layers, got {top_layers}"
        );
    }

    #[test]
    fn overhang_angle_convention_matches_orcaslicer() {
        use crate::mesh::Vec3;
        // Horizontal downward-facing ceiling (0 deg from horizontal): must be overhang at 30 deg
        let ceiling = Triangle::new(
            Vec3::new(0.0, 0.0, 10.0),
            Vec3::new(0.0, 10.0, 10.0),
            Vec3::new(10.0, 0.0, 10.0),
        );
        assert!(ceiling.normal.z < -0.99);
        assert!(ceiling.is_overhang(30.0));

        // 45 deg downward slope (45 deg from horizontal): printable without support at 30 deg threshold
        let slope45 = Triangle::new(
            Vec3::new(0.0, 0.0, 10.0),
            Vec3::new(0.0, 10.0, 10.0),
            Vec3::new(10.0, 0.0, 20.0),
        );
        assert!(slope45.normal.z < -0.65 && slope45.normal.z > -0.75);
        assert!(!slope45.is_overhang(30.0));
        assert!(slope45.is_overhang(50.0));
    }

    #[test]
    fn colpic_v3_roundtrip_and_gcode_framing_matches_artillery_x3() {
        let obj = SceneObject {
            id: 1,
            name: "Boat".to_string(),
            mesh: crate::mesh::make_benchmark_boat(),
            transform: Transform::default(),
            visible: true,
            color: [249, 115, 22],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro")
            .expect("Sidewinder X3 Pro exists");
        let filament = FilamentProfile::presets().remove(0);
        let process = ProcessProfile::presets().remove(2);

        let objects = [obj];
        let res = slice_plate(&objects, &printer, &filament, &process, &CalibrationHook::None);
        let thumbs = crate::viewport::render_plate_gcode_thumbnails(&objects, &printer);
        assert_eq!(thumbs.len(), 3);

        // Verify ColPic v3 header & exact pixel-count RLE decode for all 3 sizes
        for t in &thumbs {
            let bin = encode_colpic_v3(t.width, t.height, &t.rgba).expect("valid colpic");
            let ver = u32::from_le_bytes(bin[0..4].try_into().unwrap());
            let w = u32::from_le_bytes(bin[4..8].try_into().unwrap());
            let h = u32::from_le_bytes(bin[8..12].try_into().unwrap());
            let magic = u32::from_le_bytes(bin[12..16].try_into().unwrap());
            let pal_bytes = u32::from_le_bytes(bin[16..20].try_into().unwrap()) as usize;
            let rle_bytes = u32::from_le_bytes(bin[20..24].try_into().unwrap()) as usize;
            assert_eq!(ver, 3);
            assert_eq!((w, h), (t.width, t.height));
            assert_eq!(magic, 0x05DD_C33C);

            let rle = &bin[32 + pal_bytes..32 + pal_bytes + rle_bytes];
            let mut i = 0usize;
            let mut decoded_pixels = 0usize;
            let mut bank = 0usize;
            let pal_len = pal_bytes / 2;
            while i < rle.len() {
                let b = rle[i];
                i += 1;
                let op = b >> 5;
                if op == 7 {
                    bank = (b & 0x1F) as usize;
                } else if op == 0 {
                    let idx = (bank << 5) | ((b & 0x1F) as usize);
                    assert!(idx < pal_len);
                    decoded_pixels += rle[i] as usize;
                    i += 1;
                } else {
                    let idx = (bank << 5) | ((b & 0x1F) as usize);
                    assert!(idx < pal_len);
                    decoded_pixels += op as usize;
                }
            }
            assert_eq!(decoded_pixels, (w * h) as usize);
        }

        let gcode = generate_full_gcode_with_thumbnails(&res, &printer, &filament, &process, &thumbs);
        assert!(gcode.starts_with(";simage:"));
        assert!(gcode.contains("\n;;simage:"));
        assert!(gcode.contains("\n;gimage:"));
        assert!(gcode.contains("\n;;gimage:"));
        assert!(gcode.contains("\n;mimage:"));
        assert!(gcode.contains("\n;;mimage:"));
        // Artillery X3 Pro uses ColPic-only by default, so no redundant PNG thumbnail block
        assert!(!gcode.contains("; thumbnail begin"));

        // Same layout as Cura/Artillery: simage(85) → gimage(230) → mimage(170), every block
        // starting on a 1024-byte boundary and the G-code body also aligned after the last pad line.
        let bytes = gcode.as_bytes();
        let s = gcode.find(";simage:").unwrap();
        let g = gcode.find("\n;gimage:").unwrap() + 1;
        let m = gcode.find("\n;mimage:").unwrap() + 1;
        assert_eq!(s, 0);
        assert!(s < g && g < m, "order must be simage, gimage, mimage");
        assert_eq!(g % 1024, 0, "gimage offset {g} not 1 KiB aligned");
        assert_eq!(m % 1024, 0, "mimage offset {m} not 1 KiB aligned");
        let last_pad_start = gcode[m..].find("\n;0").unwrap() + m + 1;
        let body = last_pad_start + gcode[last_pad_start..].find('\n').unwrap() + 1;
        assert_eq!(body % 1024, 0, "G-code body offset {body} not 1 KiB aligned");
        assert_eq!(bytes[body - 1], b'\n');
        // Every full ColPic data line is exactly 1023 chars + newline (1024 bytes).
        let first_line = gcode.lines().next().unwrap();
        assert_eq!(first_line.len(), 1023);
    }

    #[test]
    fn bloque_a_quality_features_affect_toolpaths_and_gcode() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(20.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::presets().remove(0);
        let filament = FilamentProfile::presets().remove(0);

        // 1. BrimEars generates mouse-ear SkirtBrim segments on the 4 sharp corners of the cube
        let mut p_ears = ProcessProfile::presets().remove(2);
        p_ears.adhesion = AdhesionType::BrimEars;
        p_ears.brim_width = 5.0;
        p_ears.staggered_inner_seams = true;
        p_ears.seam_gap_pct = 15.0;
        p_ears.avoid_crossing_wall = true;
        p_ears.reduce_infill_retraction = true;
        let res_ears = slice_plate(&[obj.clone()], &printer, &filament, &p_ears, &CalibrationHook::None);
        let ear_segs = res_ears.layers[0]
            .segments
            .iter()
            .filter(|s| s.kind == FeatureKind::SkirtBrim)
            .count();
        assert!(ear_segs >= 20, "Expected mouse-ear brim segments, got {ear_segs}");

        // 2. reduce_infill_retraction marks interior infill travels with no_retract = true
        let no_retract_count = res_ears
            .layers
            .iter()
            .flat_map(|l| l.segments.iter())
            .filter(|s| s.kind == FeatureKind::Travel && s.no_retract)
            .count();
        assert!(no_retract_count > 0, "Expected suppressed infill retractions");

        // 3. first_layer_flow_ratio scales layer 0 extrusion proportionally
        let mut p_flow = p_ears.clone();
        p_flow.first_layer_flow_ratio = 1.20;
        let res_flow = slice_plate(&[obj], &printer, &filament, &p_flow, &CalibrationHook::None);
        assert!(
            res_flow.layers[0].filament_mm > res_ears.layers[0].filament_mm * 1.15,
            "Expected first_layer_flow_ratio to boost layer 0 extrusion"
        );
    }

    #[test]
    fn bloque_b_modern_infills_and_support_styles_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(24.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::presets().remove(0);
        let filament = FilamentProfile::presets().remove(0);

        // 1. Concentric, AdaptiveCubic, and Lightning all generate valid SparseInfill
        let mut p_grid = ProcessProfile::presets().remove(2);
        p_grid.enable_support = false;
        p_grid.sparse_infill_pattern = InfillPattern::Grid;
        let res_grid = slice_plate(&[obj.clone()], &printer, &filament, &p_grid, &CalibrationHook::None);

        for pat in [
            InfillPattern::Concentric,
            InfillPattern::AdaptiveCubic,
            InfillPattern::Lightning,
        ] {
            let mut p = p_grid.clone();
            p.sparse_infill_pattern = pat;
            let r = slice_plate(&[obj.clone()], &printer, &filament, &p, &CalibrationHook::None);
            let sparse_segs = r.feature_stats[FeatureKind::SparseInfill.index()].segment_count;
            assert!(
                sparse_segs > 0,
                "Expected non-zero SparseInfill segments for {:?}",
                pat
            );
            if pat == InfillPattern::Lightning {
                // Lightning leaves deep lower interior hollow -> less infill filament than Grid
                assert!(
                    r.feature_stats[FeatureKind::SparseInfill.index()].filament_mm
                        < res_grid.feature_stats[FeatureKind::SparseInfill.index()].filament_mm,
                    "Expected Lightning infill to use less filament than Grid"
                );
            }
        }

        // 2. SupportStyle TreeStrong vs TreeSlim on overhang test
        let oh = SceneObject {
            id: 2,
            name: "Overhang".to_string(),
            mesh: crate::mesh::make_overhang_test(),
            transform: Transform::default(),
            visible: true,
            color: [16, 185, 129],
            filament_slot: 0,
        };
        let mut p_slim = ProcessProfile::presets().remove(2);
        p_slim.enable_support = true;
        p_slim.support_type = SupportType::TreeAuto;
        p_slim.support_style = SupportStyle::TreeSlim;
        let r_slim = slice_plate(&[oh.clone()], &printer, &filament, &p_slim, &CalibrationHook::None);

        let mut p_strong = p_slim.clone();
        p_strong.support_style = SupportStyle::TreeStrong;
        let r_strong = slice_plate(&[oh], &printer, &filament, &p_strong, &CalibrationHook::None);

        assert!(
            r_strong.feature_stats[FeatureKind::Support.index()].filament_mm
                >= r_slim.feature_stats[FeatureKind::Support.index()].filament_mm
        );
    }

    #[test]
    fn bloque_c_dynamics_jerk_ers_and_small_perimeters_work() {
        let obj = SceneObject {
            id: 1,
            name: "SmallCylinder".to_string(),
            mesh: crate::mesh::make_cylinder_part(2.0, 6.0), // perimeter ~12.5mm
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let filament = FilamentProfile::presets().remove(0);

        // 1. Marlin emits M205 X/Y per-feature jerk
        let marlin = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        let mut p = ProcessProfile::presets().remove(2);
        p.enable_support = false;
        p.outer_wall_jerk = 6.0;
        p.travel_jerk = 12.0;
        p.extrusion_rate_smoothing = 50.0;
        p.small_perimeter_threshold = 15.0;
        p.small_perimeter_speed_pct = 40.0;

        let res_m = slice_plate(&[obj.clone()], &marlin, &filament, &p, &CalibrationHook::None);
        let gcode_m = generate_full_gcode(&res_m, &marlin, &filament, &p);
        assert!(gcode_m.contains("M205 X"), "Expected Marlin M205 jerk commands");

        // 2. Klipper emits ACCEL_TO_DECEL and SQUARE_CORNER_VELOCITY
        let klipper = PrinterProfile::presets()
            .into_iter()
            .find(|pr| pr.gcode_flavor == GcodeFlavor::Klipper)
            .expect("Klipper printer exists");
        let res_k = slice_plate(&[obj], &klipper, &filament, &p, &CalibrationHook::None);
        let gcode_k = generate_full_gcode(&res_k, &klipper, &filament, &p);
        assert!(gcode_k.contains("ACCEL_TO_DECEL="));
        assert!(gcode_k.contains("SQUARE_CORNER_VELOCITY="));
    }

    #[test]
    fn bloque_d_prime_tower_draft_shield_skirt_height_and_fuzzy_skin_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(16.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::presets().remove(0);
        let filament = FilamentProfile::presets().remove(0);

        let mut base = ProcessProfile::presets().remove(2);
        base.enable_support = false;
        let res_base = slice_plate(&[obj.clone()], &printer, &filament, &base, &CalibrationHook::None);

        // 1. Prime tower + multi-layer skirt + draft shield + Perlin fuzzy skin
        let mut p = base.clone();
        p.prime_tower = true;
        p.prime_tower_width = 25.0;
        p.skirt_height = 4;
        p.draft_shield = DraftShieldMode::Limited;
        p.fuzzy_skin = FuzzySkinMode::Contour;
        p.fuzzy_skin_noise_type = FuzzySkinNoise::Perlin;
        p.fuzzy_skin_thickness = 0.35;
        p.fuzzy_skin_point_dist = 0.8;

        let res_d = slice_plate(&[obj], &printer, &filament, &p, &CalibrationHook::None);
        // Layer 3 should have SkirtBrim segments (multi-layer skirt + draft shield + prime tower)
        let l3_skirt = res_d.layers[3]
            .segments
            .iter()
            .filter(|s| s.kind == FeatureKind::SkirtBrim)
            .count();
        assert!(l3_skirt >= 12, "Expected prime tower + draft shield + skirt on layer 3, got {l3_skirt}");

        // Fuzzy skin subdivides outer walls -> noticeably more outer wall segments on layer 5
        let base_ow = res_base.layers[5]
            .segments
            .iter()
            .filter(|s| s.kind == FeatureKind::OuterWall)
            .count();
        let fuzzy_ow = res_d.layers[5]
            .segments
            .iter()
            .filter(|s| s.kind == FeatureKind::OuterWall)
            .count();
        assert!(
            fuzzy_ow > base_ow * 3,
            "Expected Fuzzy Skin to subdivide outer wall (base={base_ow}, fuzzy={fuzzy_ow})"
        );
    }

    #[test]
    fn printer_settings_hardware_gcode_and_warnings_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(12.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let mut proc_cfg = ProcessProfile::presets().remove(2);
        proc_cfg.enable_support = false;

        // 1. QIDI Plus4: active chamber heater (M141) + Klipper adaptive bed mesh (KAMP)
        let qidi = PrinterProfile::default_for("QIDI", "Plus4").unwrap();
        let abs = FilamentProfile::presets().remove(0);
        let res_qidi = slice_plate(&[obj.clone()], &qidi, &abs, &proc_cfg, &CalibrationHook::None);
        let gcode_qidi = generate_full_gcode(&res_qidi, &qidi, &abs, &proc_cfg);
        assert!(gcode_qidi.contains("M141 S55"), "Expected M141 active chamber temp");
        assert!(
            gcode_qidi.contains("BED_MESH_CALIBRATE ADAPTIVE=1"),
            "Expected Klipper adaptive bed mesh"
        );

        // 2. Bambu Lab X1-Carbon: auxiliary part fan (M106 P2)
        let x1c = PrinterProfile::default_for("Bambu Lab", "X1-Carbon").unwrap();
        let mut proc_aux = proc_cfg.clone();
        proc_aux.aux_part_fan_pct = 70.0;
        let pla = FilamentProfile::presets().remove(0);
        let res_x1c = slice_plate(&[obj.clone()], &x1c, &pla, &proc_aux, &CalibrationHook::None);
        let gcode_x1c = generate_full_gcode(&res_x1c, &x1c, &pla, &proc_aux);
        assert!(gcode_x1c.contains("M106 P2 S"), "Expected auxiliary fan M106 P2");

        // 3. Artillery Sidewinder X3 Pro: M201/M203 limits, z_offset, disable_m73, timelapse_gcode, abrasive warning
        let mut x3 = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        x3.z_offset = 0.15;
        x3.disable_m73 = true;
        x3.timelapse_gcode = "M240 ; Snap photo".to_string();
        let mut abrasive = FilamentProfile::presets().remove(0);
        abrasive.abrasive = true;
        let res_x3 = slice_plate(&[obj], &x3, &abrasive, &proc_cfg, &CalibrationHook::None);
        assert!(
            res_x3.warnings.iter().any(|w| w.contains("Hardened")),
            "Expected abrasive nozzle warning on Brass nozzle, got {:?}",
            res_x3.warnings
        );
        let gcode_x3 = generate_full_gcode(&res_x3, &x3, &abrasive, &proc_cfg);
        assert!(gcode_x3.contains("M201 X"), "Expected Marlin M201 acceleration limits");
        assert!(gcode_x3.contains("M203 X"), "Expected Marlin M203 feedrate limits");
        assert!(!gcode_x3.contains("\nM73 "), "Expected M73 disabled");
        assert!(gcode_x3.contains("M240 ; Snap photo"), "Expected timelapse G-code");
        // Layer 0 z = 0.20 + z_offset 0.15 = 0.350
        assert!(gcode_x3.contains("G1 Z0.350 "), "Expected z_offset applied to layer Z");
    }

    #[test]
    fn material_settings_overrides_and_gcode_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(12.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let mut proc_cfg = ProcessProfile::presets().remove(2);
        proc_cfg.enable_support = false;

        // 1. TPU retraction override + PA disabled + custom filament start/end G-code
        let printer = PrinterProfile::default_for("Bambu Lab", "X1-Carbon").unwrap();
        let mut tpu = FilamentProfile::default_for("Elegoo", "TPU 95A").unwrap();
        tpu.filament_start_gcode = "; CUSTOM_TPU_START [nozzle_diameter]".to_string();
        tpu.filament_end_gcode = "; CUSTOM_TPU_END".to_string();

        let res = slice_plate(&[obj.clone()], &printer, &tpu, &proc_cfg, &CalibrationHook::None);
        let gcode = generate_full_gcode(&res, &printer, &tpu, &proc_cfg);
        assert!(gcode.contains("; CUSTOM_TPU_START 0.40"), "Expected expanded filament start G-code");
        assert!(gcode.contains("; CUSTOM_TPU_END"), "Expected filament end G-code");
        assert!(gcode.contains("E-0.4000 "), "Expected TPU 0.4mm retraction override");
        assert!(!gcode.contains("M900 K"), "Expected PA suppressed when pressure_advance_enabled == false");
        assert!(gcode.contains("M106 P3 S"), "Expected chamber exhaust/filter fan M106 P3 on enclosed printer");

        // 2. ABS filament chamber_temp drives M141 on QIDI Plus4
        let qidi = PrinterProfile::default_for("QIDI", "Plus4").unwrap();
        let abs = FilamentProfile::default_for("Bambu", "ABS").unwrap();
        let res_abs = slice_plate(&[obj], &qidi, &abs, &proc_cfg, &CalibrationHook::None);
        let gcode_abs = generate_full_gcode(&res_abs, &qidi, &abs, &proc_cfg);
        assert!(gcode_abs.contains("M141 S50"), "Expected ABS filament chamber_temp (50C) in M141");
    }

    #[test]
    fn full_orcaslicer_support_settings_affect_toolpaths_and_gcode() {
        use crate::mesh::make_overhang_test;
        use crate::profiles::SupportType;

        let obj = SceneObject {
            id: 1,
            name: "Overhang".to_string(),
            mesh: make_overhang_test(),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("QIDI", "Plus4").unwrap(); // Klipper flavor
        let filament = FilamentProfile::default_for("Bambu", "PLA Basic").unwrap();

        // 1. Tree support + Raft (2 layers) + Concentric interface + loop + Support Ironing + Multi-extruder T1/T2
        let mut proc_cfg = ProcessProfile::presets().remove(2);
        proc_cfg.enable_support = true;
        proc_cfg.support_type = SupportType::TreeAuto;
        proc_cfg.support_on_build_plate_only = false;
        proc_cfg.raft_layers = 2;
        proc_cfg.raft_contact_z = 0.12;
        proc_cfg.raft_expansion = 2.0;
        proc_cfg.raft_first_layer_density = 85.0;
        proc_cfg.raft_first_layer_expansion = 2.5;
        proc_cfg.support_interface_pattern = SupportInterfacePattern::Concentric;
        proc_cfg.support_interface_loop_pattern = true;
        proc_cfg.support_ironing = true;
        proc_cfg.support_ironing_pattern = SupportIroningPattern::Rectilinear;
        proc_cfg.support_filament = 2; // T1
        proc_cfg.support_interface_filament = 3; // T2
        proc_cfg.tree_support_wall_count = 2;
        proc_cfg.tree_support_top_rate = 50.0;

        let res = slice_plate(&[obj.clone()], &printer, &filament, &proc_cfg, &CalibrationHook::None);
        let gcode = generate_full_gcode(&res, &printer, &filament, &proc_cfg);
        assert!(
            res.feature_stats[FeatureKind::Support.index()].segment_count > 0,
            "Expected support segments"
        );
        assert!(
            res.feature_stats[FeatureKind::SupportInterface.index()].segment_count > 0,
            "Expected support interface segments"
        );
        assert!(
            gcode.contains(";TYPE:Support interface"),
            "Expected ;TYPE:Support interface in G-code"
        );
        assert!(gcode.contains("\nT1\n"), "Expected T1 tool change for support_filament=2");
        assert!(gcode.contains("\nT2\n"), "Expected T2 tool change for support_interface_filament=3");
        assert!(gcode.contains("\nT0\n"), "Expected return to T0 for model features");

        // 2. NormalAuto with Honeycomb pattern + support_expansion
        let mut proc_norm = ProcessProfile::presets().remove(2);
        proc_norm.enable_support = true;
        proc_norm.support_type = SupportType::NormalAuto;
        proc_norm.support_pattern = SupportPattern::Honeycomb;
        proc_norm.support_expansion = 1.6;
        proc_norm.independent_support_layer_height = false;
        let res_norm = slice_plate(&[obj.clone()], &printer, &filament, &proc_norm, &CalibrationHook::None);
        assert!(
            res_norm.feature_stats[FeatureKind::Support.index()].segment_count > 0,
            "Expected Honeycomb normal support segments"
        );

        // 3. TreeManual produces zero automatic support segments
        let mut proc_man = ProcessProfile::presets().remove(2);
        proc_man.enable_support = true;
        proc_man.support_type = SupportType::TreeManual;
        let res_man = slice_plate(&[obj], &printer, &filament, &proc_man, &CalibrationHook::None);
        assert_eq!(
            res_man.feature_stats[FeatureKind::Support.index()].segment_count, 0,
            "Manual support mode should not auto-generate supports"
        );
    }

    #[test]
    fn quality_section_scarf_ironing_polyholes_and_first_layer_wall_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(16.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("QIDI", "Plus4").unwrap(); // Klipper flavor
        let filament = FilamentProfile::default_for("Bambu", "PLA Basic").unwrap();

        // 1. Only one wall on first layer -> 0 InnerWall segments on layer 0
        let mut p1 = ProcessProfile::presets().remove(2);
        p1.enable_support = false;
        p1.wall_loops = 3;
        p1.only_one_wall_first_layer = true;
        p1.elephant_foot_compensation = 0.20;
        p1.elephant_foot_compensation_layers = 3;
        p1.xy_first_layer_compensation = -0.10;
        p1.ironing_enabled = true;
        p1.ironing_pattern = IroningPattern::Concentric;
        p1.ironing_inset = 0.25;
        p1.ironing_speed = 25.0;
        p1.scarf_seam = ScarfSeamMode::Contour;
        p1.scarf_angle_threshold = 0.0; // apply on cube corners too
        p1.scarf_steps = 8;
        p1.scarf_speed = 60.0;
        p1.scarf_flow_ratio = 0.85;

        let res = slice_plate(&[obj], &printer, &filament, &p1, &CalibrationHook::None);
        let l0_inner = res.layers[0]
            .segments
            .iter()
            .filter(|s| s.kind == FeatureKind::InnerWall)
            .count();
        assert_eq!(l0_inner, 0, "only_one_wall_first_layer should omit inner walls on layer 0");

        let top_layer = res.layers.last().unwrap();
        let has_iron_speed = top_layer
            .segments
            .iter()
            .any(|s| s.kind == FeatureKind::TopSurface && (s.speed_mm_s - 25.0).abs() < 0.5);
        assert!(has_iron_speed, "Concentric ironing should emit TopSurface paths at ironing_speed (25 mm/s)");

        let gcode = generate_full_gcode(&res, &printer, &filament, &p1);
        assert!(gcode.contains("F1500"), "Expected ironing feedrate F1500 (25 mm/s) in G-code");
    }

    #[test]
    fn strength_section_multiline_rotate_overlap_and_gap_filter_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(24.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("QIDI", "Plus4").unwrap(); // Klipper flavor
        let filament = FilamentProfile::default_for("Bambu", "PLA Basic").unwrap();

        let mut p_single = ProcessProfile::presets().remove(2);
        p_single.enable_support = false;
        p_single.sparse_infill_pattern = InfillPattern::Grid;
        p_single.sparse_infill_density = 20.0;
        p_single.fill_multiline = 1;

        let mut p_multi = p_single.clone();
        p_multi.fill_multiline = 3;
        p_multi.infill_rotate_angle = 15.0;
        p_multi.top_bottom_infill_wall_overlap_pct = 40.0;
        p_multi.detect_narrow_internal_solid_infill = true;

        let r_single = slice_plate(&[obj.clone()], &printer, &filament, &p_single, &CalibrationHook::None);
        let r_multi = slice_plate(&[obj.clone()], &printer, &filament, &p_multi, &CalibrationHook::None);
        assert!(
            r_multi.feature_stats[FeatureKind::SparseInfill.index()].segment_count > 0,
            "Multiline sparse infill should generate segments"
        );
        // With filter_out_gap_fill = 5.0 mm, short hatch strokes are filtered out cleanly
        let mut p_filt = p_single.clone();
        p_filt.filter_out_gap_fill = 5.0;
        let r_filt = slice_plate(&[obj], &printer, &filament, &p_filt, &CalibrationHook::None);
        assert!(
            r_filt.feature_stats[FeatureKind::SparseInfill.index()].segment_count
                <= r_single.feature_stats[FeatureKind::SparseInfill.index()].segment_count,
            "filter_out_gap_fill should reduce or maintain infill segment count"
        );
    }

    #[test]
    fn speed_section_slow_layers_z_travel_solid_accel_and_first_jerk_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(14.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        let filament = FilamentProfile::default_for("Elegoo", "Rapid PETG").unwrap();

        let mut p_fast = ProcessProfile::presets().remove(2);
        p_fast.enable_support = false;
        p_fast.slow_down_layers = 0;

        let mut p_slow = p_fast.clone();
        p_slow.slow_down_layers = 3;
        p_slow.travel_speed_z = 8.0; // F480
        p_slow.internal_solid_infill_accel = 1800.0;
        p_slow.first_layer_jerk = 4.0;

        let r_fast = slice_plate(&[obj.clone()], &printer, &filament, &p_fast, &CalibrationHook::None);
        let r_slow = slice_plate(&[obj], &printer, &filament, &p_slow, &CalibrationHook::None);
        assert!(
            r_slow.layers[1].layer_time_s > r_fast.layers[1].layer_time_s,
            "slow_down_layers should slow down layer 1"
        );

        let gcode = generate_full_gcode(&r_slow, &printer, &filament, &p_slow);
        assert!(gcode.contains("F480\n"), "Expected Z travel feedrate F480 (8 mm/s)");
        assert!(gcode.contains("M204 P1800"), "Expected internal_solid_infill_accel M204 P1800");
        assert!(gcode.contains("M205 X4 Y4"), "Expected first_layer_jerk M205 X4 Y4");
    }

    #[test]
    fn multimaterial_section_prime_tower_cone_ramming_and_interlocking_beam_work() {
        use crate::mesh::make_overhang_test;

        let obj = SceneObject {
            id: 1,
            name: "Overhang".to_string(),
            mesh: make_overhang_test(),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("QIDI", "Plus4").unwrap(); // Klipper flavor
        let filament = FilamentProfile::default_for("Bambu", "PLA Basic").unwrap();

        let mut p_base = ProcessProfile::presets().remove(2);
        p_base.enable_support = true;
        p_base.support_filament = 2;
        p_base.prime_tower = true;
        p_base.wipe_tower_cone_angle = 0.0;
        p_base.interlocking_beam = false;

        let mut p_mm = p_base.clone();
        p_mm.wipe_tower_rotation_angle = 45.0;
        p_mm.wipe_tower_cone_angle = 15.0;
        p_mm.flush_multiplier = 1.5;
        p_mm.enable_filament_ramming = true;
        p_mm.interlocking_beam = true;
        p_mm.interlocking_beam_width = 2.0;
        p_mm.interlocking_beam_layer_count = 2;

        let r_base = slice_plate(&[obj.clone()], &printer, &filament, &p_base, &CalibrationHook::None);
        let r_mm = slice_plate(&[obj], &printer, &filament, &p_mm, &CalibrationHook::None);

        assert!(
            r_mm.feature_stats[FeatureKind::SolidInfill.index()].filament_mm
                > r_base.feature_stats[FeatureKind::SolidInfill.index()].filament_mm,
            "Cone prime tower + flush_multiplier + interlocking beam should increase solid/purge extrusion"
        );
        let gcode = generate_full_gcode(&r_mm, &printer, &filament, &p_mm);
        assert!(gcode.contains("; Filament ramming"), "Expected filament ramming before tool change");
        assert!(gcode.contains("\nT1\n"), "Expected T1 tool change");
    }

    #[test]
    fn others_section_skirt_len_brim_type_close_holes_verbose_and_line_numbers_work() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(12.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("QIDI", "Plus4").unwrap(); // Klipper flavor
        let filament = FilamentProfile::default_for("Bambu", "PLA Basic").unwrap();

        let mut p = ProcessProfile::presets().remove(2);
        p.enable_support = false;
        p.adhesion = AdhesionType::Skirt;
        p.skirt_type = SkirtType::PerObject;
        p.skirt_loops = 1;
        p.min_skirt_length = 120.0;
        p.slicing_mode = SlicingMode::CloseHoles;
        p.label_objects = LabelObjectsMode::Firmware;
        p.verbose_gcode = true;
        p.gcode_add_line_number = true;

        let res = slice_plate(&[obj], &printer, &filament, &p, &CalibrationHook::None);
        let gcode = generate_full_gcode(&res, &printer, &filament, &p);
        assert!(gcode.contains("EXCLUDE_OBJECT_START NAME=plate_object"), "Expected Firmware object label");
        assert!(gcode.contains("EXCLUDE_OBJECT_END NAME=plate_object"), "Expected Firmware object end label");
        assert!(gcode.contains(" ; Outer wall\n"), "Expected verbose G-code feature comments");
        assert!(gcode.contains("\nN1 "), "Expected N1 line numbering when gcode_add_line_number=true");
        assert!(gcode.contains("\nN2 "), "Expected sequential N2 line numbering");
    }

    #[test]
    fn benchy_tree_supports_never_pierce_model_and_respect_build_plate_only() {
        use crate::mesh::make_benchmark_boat;

        let obj = SceneObject {
            id: 1,
            name: "Benchy".to_string(),
            mesh: make_benchmark_boat(),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        let filament = FilamentProfile::default_for("Elegoo", "Rapid PETG").unwrap();

        // 1. With OrcaSlicer defaults (`support_critical_regions_only = true`), 3DBenchy
        //    has no true floating cantilevers — so both plate-only and everywhere yield 0 mm
        //    of supports (matching OrcaSlicer).
        let mut p_default = ProcessProfile::presets().remove(2);
        p_default.enable_support = true;
        p_default.support_type = SupportType::TreeAuto;
        p_default.support_critical_regions_only = true;
        p_default.support_on_build_plate_only = false;
        let r_def = slice_plate(&[obj.clone()], &printer, &filament, &p_default, &CalibrationHook::None);
        assert_eq!(
            r_def.feature_stats[FeatureKind::Support.index()].segment_count, 0,
            "With critical_regions_only=true, 3DBenchy should require 0 supports (matching OrcaSlicer)"
        );

        // 2. When `support_critical_regions_only = false` and `dont_support_bridges = false`,
        //    `On build plate only = OFF` generates grounded deck supports while `ON` rejects
        //    any branch that would pierce the hull.
        let mut p_plate = p_default.clone();
        p_plate.support_critical_regions_only = false;
        p_plate.dont_support_bridges = false;
        p_plate.support_on_build_plate_only = true;

        let mut p_everywhere = p_plate.clone();
        p_everywhere.support_on_build_plate_only = false;

        let r_plate = slice_plate(&[obj.clone()], &printer, &filament, &p_plate, &CalibrationHook::None);
        let r_every = slice_plate(&[obj], &printer, &filament, &p_everywhere, &CalibrationHook::None);

        let sup_plate = r_plate.feature_stats[FeatureKind::Support.index()].filament_mm;
        let sup_every = r_every.feature_stats[FeatureKind::Support.index()].filament_mm;
        assert!(
            sup_every > sup_plate + 10.0,
            "With critical_regions_only=false, everywhere ({sup_every:.1}mm) should exceed plate_only ({sup_plate:.1}mm)"
        );
    }

    #[test]
    fn artillery_x3_start_gcode_prime_line_and_initial_travel_are_clean() {
        let obj = SceneObject {
            id: 1,
            name: "Cube".to_string(),
            mesh: make_calibration_cube(16.0),
            transform: Transform::default(),
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let mut x3 = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        x3.machine_start_gcode = "M140 S60\nM104 S140\nM190 S[first_layer_bed_temperature]\nM109 S{temperature_vitrification[0]}\nG28;\nNOZZLE_WIPE\nM109 S[first_layer_temperature];\nDRAW_LINE_ONLY".to_string();
        let petg = FilamentProfile::default_for("Elegoo", "Rapid PETG").unwrap();
        let mut proc_cfg = ProcessProfile::presets().remove(2);
        proc_cfg.enable_support = false;

        let res = slice_plate(&[obj], &x3, &petg, &proc_cfg, &CalibrationHook::None);
        let gcode = generate_full_gcode(&res, &x3, &petg, &proc_cfg);

        assert!(!gcode.contains("{temperature_vitrification"), "Placeholder must be expanded");
        assert!(gcode.contains("G90 ; Absolute positioning"), "Must restore G90 after start G-code");
        assert!(gcode.contains("G21 ; Millimeters"), "Must restore G21 after start G-code");
        assert!(gcode.contains("; Nozzle-cleaning prime line"), "Must emit nozzle-cleaning prime line");
        assert!(!gcode.contains("EXCLUDE_OBJECT_START"), "Must NOT emit Klipper EXCLUDE_OBJECT on Marlin 2");

        // Verify the first G1 X... Y... after ;LAYER_CHANGE is a non-extruding travel move (no E)
        let after_l1 = gcode.split(";LAYER_CHANGE").nth(1).unwrap();
        let first_xy = after_l1
            .lines()
            .find(|l| l.starts_with("G1 X") && l.contains(" Y"))
            .expect("Expected XY move on layer 1");
        assert!(
            !first_xy.contains(" E"),
            "First XY move on layer 1 must be a non-extruding travel move, got: {first_xy}"
        );
    }

    #[test]
    fn lookahead_time_estimator_glides_through_curves_accurately() {
        // 100-segment smooth circle of radius 20mm (circumference ~125.7mm) at 100mm/s
        // With lookahead junction velocity, time should be ~1.3-2.0s (NOT 6+ seconds from 100 full stops!).
        let printer = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").unwrap();
        let filament = FilamentProfile::default_for("Elegoo", "Rapid PETG").unwrap();
        let process = ProcessProfile::presets().remove(2);
        let n = 100usize;
        let r = 20.0_f32;
        let mut segs = Vec::with_capacity(n);
        for i in 0..n {
            let a0 = (i as f32 / n as f32) * 2.0 * PI;
            let a1 = ((i + 1) as f32 / n as f32) * 2.0 * PI;
            segs.push(ToolpathSegment {
                from: Pt2::new(r * a0.cos(), r * a0.sin()),
                to: Pt2::new(r * a1.cos(), r * a1.sin()),
                kind: FeatureKind::OuterWall,
                speed_mm_s: 100.0,
                flow_mm3_s: 8.0,
                e_delta_mm: 0.05,
                time_s: 0.0,
                no_retract: false,
            });
        }
        recompute_lookahead_timings(&mut segs, 1, &printer, &filament, &process);
        let total_t: f32 = segs.iter().map(|s| s.time_s).sum();
        assert!(
            total_t > 1.1 && total_t < 2.2,
            "125.7mm smooth circle at 100mm/s should take ~1.3-2.0s with lookahead, got {total_t:.2}s"
        );
    }
}
