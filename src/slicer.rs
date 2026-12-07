use std::f32::consts::PI;
use std::fmt::Write as FmtWrite;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use rayon::prelude::*;

use crate::mesh::{Bounds, SceneObject, Triangle};
use crate::profiles::{
    AdhesionType, CalibrationHook, FilamentProfile, GcodeFlavor, InfillPattern, PrinterProfile,
    ProcessProfile, SupportPattern, SupportType,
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

/// Classification of a toolpath segment (matches OrcaSlicer Preview feature colors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureKind {
    OuterWall,
    InnerWall,
    SparseInfill,
    SolidInfill,
    TopSurface,
    SkirtBrim,
    Support,
    Travel,
}

impl FeatureKind {
    pub const ALL: [Self; 8] = [
        Self::OuterWall,
        Self::InnerWall,
        Self::SparseInfill,
        Self::SolidInfill,
        Self::TopSurface,
        Self::SkirtBrim,
        Self::Support,
        Self::Travel,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OuterWall => "Outer wall",
            Self::InnerWall => "Inner wall",
            Self::SparseInfill => "Sparse infill",
            Self::SolidInfill => "Internal solid",
            Self::TopSurface => "Top surface",
            Self::SkirtBrim => "Skirt / Brim",
            Self::Support => "Support",
            Self::Travel => "Travel",
        }
    }

    pub fn gcode_type(self) -> &'static str {
        match self {
            Self::OuterWall => "Outer wall",
            Self::InnerWall => "Inner wall",
            Self::SparseInfill => "Sparse infill",
            Self::SolidInfill => "Internal solid infill",
            Self::TopSurface => "Top surface",
            Self::SkirtBrim => "Skirt",
            Self::Support => "Support",
            Self::Travel => "Travel",
        }
    }

    /// Clean high-contrast engineering color for Preview rendering.
    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            Self::OuterWall => [249, 115, 22],   // Crisp orange
            Self::InnerWall => [250, 204, 21],   // Amber yellow
            Self::SparseInfill => [239, 68, 68], // Signal red
            Self::SolidInfill => [168, 85, 247], // Violet
            Self::TopSurface => [56, 189, 248],  // Cyan blue
            Self::SkirtBrim => [34, 197, 94],    // Emerald green
            Self::Support => [16, 185, 129],     // Teal support
            Self::Travel => [96, 165, 250],      // Light cobalt travel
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
    pub feature_stats: [FeatureStats; 8],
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
            feature_stats: [FeatureStats::default(); 8],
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
            feature_stats: [FeatureStats::default(); 8],
            gcode_preview_lines: vec!["; No visible objects on plate".to_string()],
            total_gcode_lines: 1,
            warnings,
        });
    }

    // Build layer Z heights cleanly.
    let first_h = process.first_layer_height.clamp(0.05, 0.6);
    let layer_h = process.layer_height.clamp(0.04, 0.6);
    let mut layer_specs: Vec<(usize, f32, f32)> = Vec::new();
    let mut z = first_h * 0.5;
    let mut idx = 0usize;
    while z < bounds.max.z && idx < 4000 {
        let h = if idx == 0 { first_h } else { layer_h };
        layer_specs.push((idx, z, h));
        z += layer_h;
        idx += 1;
    }
    let total_layers = layer_specs.len();
    progress.total_layers.store(total_layers, Ordering::Relaxed);

    if progress.cancel.load(Ordering::Relaxed) {
        return None;
    }

    progress.stage.store(1, Ordering::Relaxed);
    let support_plan = SupportPlan::build(&all_tris, &bounds, process, layer_h);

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

    let fil_area = PI * (filament.diameter_mm * 0.5).powi(2);

    progress.stage.store(2, Ordering::Relaxed);
    // Parallel slice all layers across CPU cores with Rayon + live progress & cancellation!
    let layers: Vec<SlicedLayer> = layer_specs
        .par_iter()
        .map(|&(layer_idx, slice_z, lh)| {
            if progress.cancel.load(Ordering::Relaxed) {
                return SlicedLayer {
                    index: layer_idx,
                    z: slice_z,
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
                slice_z,
                lh,
                &all_tris,
                &tri_z_bounds,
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
    let mut feature_stats = [FeatureStats::default(); 8];

    for layer in &layers {
        total_time_s += layer.layer_time_s;
        total_filament_mm += layer.filament_mm;
        for seg in &layer.segments {
            let fi = feature_index(seg.kind);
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

fn feature_index(k: FeatureKind) -> usize {
    match k {
        FeatureKind::OuterWall => 0,
        FeatureKind::InnerWall => 1,
        FeatureKind::SparseInfill => 2,
        FeatureKind::SolidInfill => 3,
        FeatureKind::TopSurface => 4,
        FeatureKind::SkirtBrim => 5,
        FeatureKind::Support => 6,
        FeatureKind::Travel => 7,
    }
}

#[allow(clippy::too_many_arguments)]
fn slice_single_layer(
    layer_idx: usize,
    total_layers: usize,
    z: f32,
    lh: f32,
    tris: &[Triangle],
    tri_z_bounds: &[(f32, f32)],
    support_plan: &SupportPlan,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    calibration: &CalibrationHook,
    fil_area: f32,
) -> SlicedLayer {
    // 1. Intersect triangles with plane Z = z.
    let mut raw_segs: Vec<(Pt2, Pt2)> = Vec::new();
    for (tri, &(zmin, zmax)) in tris.iter().zip(tri_z_bounds.iter()) {
        if z < zmin || z > zmax || (zmax - zmin) < 1e-6 {
            continue;
        }
        if let Some(seg) = intersect_triangle_z(tri, z) {
            if seg.0.dist_sq(seg.1) > 1e-6 {
                raw_segs.push(seg);
            }
        }
    }

    // 2. Stitch raw segments into closed 2D contours.
    let contours = stitch_contours(&raw_segs);

    // 3. Determine calibration volumetric/temp/PA note for this layer.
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
            let travel_seg = make_segment(
                cursor,
                pts[0],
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
            segments.push(travel_seg);
        }
        for pair in pts.windows(2) {
            if pair[0].dist_sq(pair[1]) > 1e-5 {
                segments.push(make_segment(
                    pair[0],
                    pair[1],
                    kind,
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
            if last.dist_sq(pts[0]) > 1e-5 {
                segments.push(make_segment(
                    last,
                    pts[0],
                    kind,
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
            cursor = pts[0];
        } else {
            cursor = *pts.last().unwrap_or(&pts[0]);
        }
        has_cursor = true;
    };

    // 4. Layer 0 Skirt, Brim (Outer / Inner+Outer), or Raft adhesion.
    let first_lw = process.first_layer_line_width.max(0.25);
    if layer_idx == 0 && !contours.is_empty() {
        let (min_x, max_x, min_y, max_y) = contours_bbox(&contours);
        match process.adhesion {
            AdhesionType::Skirt => {
                for loop_i in 0..process.skirt_loops.min(8) {
                    let pad = process.skirt_distance.max(0.5) + loop_i as f32 * (first_lw + 0.05);
                    let rect = [
                        Pt2::new(min_x - pad, min_y - pad),
                        Pt2::new(max_x + pad, min_y - pad),
                        Pt2::new(max_x + pad, max_y + pad),
                        Pt2::new(min_x - pad, max_y + pad),
                    ];
                    push_path(&rect, true, FeatureKind::SkirtBrim, first_lw);
                }
            }
            AdhesionType::Brim | AdhesionType::BrimInnerOuter => {
                let loops = (process.brim_width / first_lw).ceil().clamp(1.0, 18.0) as usize;
                let include_inner = process.adhesion == AdhesionType::BrimInnerOuter;
                for loop_i in 0..loops {
                    let offset = process.brim_object_gap + (loop_i + 1) as f32 * first_lw;
                    for poly in &contours {
                        let area = signed_area_2d(poly);
                        if area > 0.0 {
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
            AdhesionType::Raft => {
                let pad = 4.0_f32;
                let raft_poly = vec![vec![
                    Pt2::new(min_x - pad, min_y - pad),
                    Pt2::new(max_x + pad, min_y - pad),
                    Pt2::new(max_x + pad, max_y + pad),
                    Pt2::new(min_x - pad, max_y + pad),
                ]];
                let lines = hatch_polygons(&raft_poly, &[], first_lw * 1.4, 0.0);
                for (a, b) in lines {
                    push_path(&[a, b], false, FeatureKind::SkirtBrim, first_lw);
                }
            }
            AdhesionType::None => {}
        }
    }

    // 5. Outer wall + Inner wall loops (respecting Spiral Vase, Alternate Extra Wall,
    //    Elephant Foot Compensation on Layer 0, and XY Contour/Hole Compensation).
    let base_walls = if process.spiral_vase_mode {
        1
    } else {
        let extra = usize::from(process.alternate_extra_wall && layer_idx % 2 == 1);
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

    let mut inner_fill_polys: Vec<Vec<Pt2>> = Vec::new();
    for poly in &contours {
        let is_ccw = signed_area_2d(poly) >= 0.0;
        // Apply XY contour/hole compensation and Layer 0 elephant foot compensation.
        let mut comp = if is_ccw {
            process.xy_contour_compensation
                - if layer_idx == 0 {
                    process.elephant_foot_compensation
                } else {
                    0.0
                }
        } else {
            -process.xy_hole_compensation
        };
        let adjusted_outer = if comp.abs() > 1e-3 {
            comp = comp.clamp(-1.5, 1.5);
            let off = offset_polygon(poly, comp);
            if off.len() >= 3 { off } else { poly.clone() }
        } else {
            poly.clone()
        };

        // Outer wall
        push_path(&adjusted_outer, true, FeatureKind::OuterWall, outer_lw);

        // Inner walls (exact OrcaSlicer rounded-rectangle spacing from 0x238c5b0)
        let mut current = adjusted_outer;
        for w in 1..base_walls {
            let delta = if is_ccw {
                -inner_spacing
            } else {
                inner_spacing
            };
            let next = offset_polygon(&current, delta);
            if next.len() >= 3 && signed_area_2d(&next).abs() > 1.5 {
                push_path(&next, true, FeatureKind::InnerWall, inner_lw);
                current = next;
            } else {
                let _ = w;
                break;
            }
        }
        if is_ccw {
            let overlap = (1.0 - (process.infill_wall_overlap_pct / 100.0).clamp(0.0, 0.5)) * 0.5;
            let inset = offset_polygon(&current, -(inner_lw * overlap));
            if inset.len() >= 3 && signed_area_2d(&inset) > 1.0 {
                inner_fill_polys.push(inset);
            }
        }
    }

    // 6. Solid Top/Bottom shells vs Sparse Infill (+ Top Surface Ironing pass).
    let is_bottom = layer_idx < process.bottom_shell_layers;
    let is_top_surface = !process.spiral_vase_mode && layer_idx + 1 >= total_layers;
    let is_top_shell = !process.spiral_vase_mode
        && process.top_shell_layers > 0
        && layer_idx + process.top_shell_layers >= total_layers;

    if !inner_fill_polys.is_empty() {
        let hole_polys: Vec<&Vec<Pt2>> = contours
            .iter()
            .filter(|p| signed_area_2d(p) < -0.5)
            .collect();

        if is_bottom || is_top_shell {
            let kind = if is_top_surface {
                FeatureKind::TopSurface
            } else {
                FeatureKind::SolidInfill
            };
            let lw = if is_top_surface {
                process.top_surface_line_width
            } else {
                process.infill_line_width
            };
            let angle_deg = if layer_idx % 2 == 0 {
                process.infill_direction_deg
            } else {
                process.infill_direction_deg + 90.0
            };
            let spacing = (lw * 1.12).max(0.32);
            let lines = hatch_polygons(&inner_fill_polys, &hole_polys, spacing, angle_deg);
            for (a, b) in lines {
                push_path(&[a, b], false, kind, lw);
            }
            // Optional top-surface ironing pass
            if is_top_surface && process.ironing_enabled {
                let iron_spacing = process.ironing_spacing.clamp(0.10, 0.45);
                let iron_lines = hatch_polygons(
                    &inner_fill_polys,
                    &hole_polys,
                    iron_spacing,
                    angle_deg + 90.0,
                );
                let iron_lw = (lw * (process.ironing_flow_pct / 100.0)).max(0.04);
                for (a, b) in iron_lines {
                    push_path(&[a, b], false, FeatureKind::TopSurface, iron_lw);
                }
            }
        } else if !process.spiral_vase_mode && process.sparse_infill_density > 0.5 {
            let density = (process.sparse_infill_density / 100.0).clamp(0.02, 1.0);
            let spacing = (process.infill_line_width / density)
                .clamp(process.infill_line_width * 1.2, 24.0);
            let lines = generate_infill(
                &inner_fill_polys,
                &hole_polys,
                process.sparse_infill_pattern,
                spacing,
                layer_idx,
                z,
                process.infill_direction_deg,
            );
            for line in lines {
                push_path(
                    &line,
                    false,
                    FeatureKind::SparseInfill,
                    process.infill_line_width,
                );
            }
        }
    }

    // 7. Accurate Support Structures (Tree Auto / Tree Organic / Normal Auto with XY clearance & Interface Roof).
    if process.enable_support {
        let xy_gap = process.support_xy_distance.max(0.20);
        // Inflate outer contours outward by XY clearance so supports NEVER collide or fuse with model walls!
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

        match process.support_type {
            SupportType::TreeAuto | SupportType::TreeOrganic => {
                // Organic tapering hollow tree trunks curving smoothly to each overhang island!
                let segs_per_ring = 18usize;
                for br in &support_plan.branches {
                    if z < br.bot_z || z > br.top_z {
                        continue;
                    }
                    let span = (br.top_z - br.bot_z).max(0.1);
                    let t = ((z - br.bot_z) / span).clamp(0.0, 1.0);
                    // Smooth Hermite S-curve from trunk base to overhang tip
                    let s = t * t * (3.0 - 2.0 * t);
                    let cx = br.base_x + (br.tip_x - br.base_x) * s;
                    let cy = br.base_y + (br.tip_y - br.base_y) * s;
                    let mut radius = br.base_r + (br.tip_r - br.base_r) * t.powf(0.85);
                    if layer_idx == 0 {
                        radius += 1.6; // First-layer tree brim ring for rock-solid bed adhesion
                    }

                    let loops = process.support_wall_loops.clamp(1, 3);
                    for l in 0..loops {
                        let r = (radius - l as f32 * sup_lw).max(0.55);
                        let mut arc_chain: Vec<Pt2> = Vec::with_capacity(segs_per_ring + 1);
                        for k in 0..=segs_per_ring {
                            let ang = (k as f32 / segs_per_ring as f32) * 2.0 * PI;
                            let pt = Pt2::new(cx + r * ang.cos(), cy + r * ang.sin());
                            if point_clear(pt) {
                                arc_chain.push(pt);
                            } else if arc_chain.len() >= 2 {
                                push_path(&arc_chain, false, FeatureKind::Support, sup_lw);
                                arc_chain.clear();
                            } else {
                                arc_chain.clear();
                            }
                        }
                        if arc_chain.len() >= 2 {
                            push_path(&arc_chain, false, FeatureKind::Support, sup_lw);
                        }
                    }

                    // Dense easy-peel support interface cap on the top N layers right below overhang
                    if z >= br.interface_z && process.support_interface_layers > 0 {
                        let iface_step = process.support_interface_spacing.clamp(0.35, 1.2);
                        let mut dy = -radius * 0.85;
                        let mut flip = false;
                        while dy <= radius * 0.85 {
                            let chord = (radius * radius - dy * dy).max(0.0).sqrt() * 0.92;
                            if chord > 0.35 {
                                let a = Pt2::new(cx - chord, cy + dy);
                                let b = Pt2::new(cx + chord, cy + dy);
                                let mid = Pt2::new(cx, cy + dy);
                                if point_clear(a) && point_clear(b) && point_clear(mid) {
                                    let pair = if flip { [b, a] } else { [a, b] };
                                    push_path(&pair, false, FeatureKind::Support, sup_lw);
                                }
                            }
                            dy += iface_step;
                            flip = !flip;
                        }
                    }
                }
            }
            SupportType::NormalAuto => {
                // Exact per-cell Normal supports strictly under actual overhangs (never a giant merged box!)
                let half = support_plan.cell_size * 0.48;
                let density_stride = ((100.0 / process.support_density.clamp(5.0, 60.0)) * 0.25)
                    .round()
                    .clamp(1.0, 4.0) as usize;

                for (ci, cell) in support_plan.cells.iter().enumerate() {
                    if z < cell.bot_z || z > cell.top_z {
                        continue;
                    }
                    let center = Pt2::new(cell.x, cell.y);
                    if !point_clear(center) {
                        continue;
                    }
                    let is_iface = z >= cell.interface_z && process.support_interface_layers > 0;
                    if is_iface {
                        // Crisp dense interface hatch right under overhang
                        let step = process.support_interface_spacing.clamp(0.35, 1.0);
                        let horiz = layer_idx % 2 == 0;
                        let mut off = -half;
                        while off <= half {
                            let (a, b) = if horiz {
                                (Pt2::new(cell.x - half, cell.y + off), Pt2::new(cell.x + half, cell.y + off))
                            } else {
                                (Pt2::new(cell.x + off, cell.y - half), Pt2::new(cell.x + off, cell.y + half))
                            };
                            if point_clear(a) && point_clear(b) {
                                push_path(&[a, b], false, FeatureKind::Support, sup_lw);
                            }
                            off += step;
                        }
                    } else if ci % density_stride == 0 {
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
    }

    // 8. Enforce minimum layer time cooling slowdown.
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
                seg.time_s *= ratio;
            }
        }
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
        FeatureKind::SparseInfill => process.infill_speed,
        FeatureKind::SolidInfill => process.solid_infill_speed,
        FeatureKind::TopSurface => process.top_surface_speed,
        FeatureKind::SkirtBrim => process.first_layer_speed,
        FeatureKind::Support => process.support_speed,
        FeatureKind::Travel => process.travel_speed,
    };
    if is_first_layer && kind.is_extrusion() {
        let cap = if kind == FeatureKind::SolidInfill {
            process.first_layer_infill_speed
        } else {
            process.first_layer_speed
        };
        speed = speed.min(cap);
    }
    speed = speed.min(printer.max_speed_mm_s).max(5.0);

    let (e_delta, flow) = if kind.is_extrusion() && line_w > 0.01 {
        let bead_area = flow_mm3_per_mm(line_w, lh, false);
        let max_v = vol_cap.max(1.0) / bead_area;
        if speed > max_v {
            speed = max_v.max(5.0);
        }
        let flow = bead_area * speed;
        let e = (bead_area * dist / fil_area.max(0.1)) * filament.flow_ratio;
        (e, flow)
    } else {
        (0.0, 0.0)
    };

    // Per-feature trapezoidal acceleration profile timing.
    let feat_accel = if is_first_layer {
        process.first_layer_accel
    } else {
        match kind {
            FeatureKind::OuterWall => process.outer_wall_accel,
            FeatureKind::InnerWall => process.inner_wall_accel,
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

fn stitch_contours(raw_segs: &[(Pt2, Pt2)]) -> Vec<Vec<Pt2>> {
    if raw_segs.is_empty() {
        return Vec::new();
    }
    let mut used = vec![false; raw_segs.len()];
    let mut loops: Vec<Vec<Pt2>> = Vec::new();
    let eps_sq = 0.04_f32; // 0.2 mm snap tolerance for clean watertight stitching

    for start_i in 0..raw_segs.len() {
        if used[start_i] {
            continue;
        }
        used[start_i] = true;
        let mut poly = vec![raw_segs[start_i].0, raw_segs[start_i].1];

        loop {
            let tail = *poly.last().unwrap_or(&poly[0]);
            if poly.len() >= 3 && tail.dist_sq(poly[0]) < eps_sq {
                poly.pop();
                break;
            }
            let mut best: Option<(usize, bool, f32)> = None;
            for (j, &(a, b)) in raw_segs.iter().enumerate() {
                if used[j] {
                    continue;
                }
                let d0 = tail.dist_sq(a);
                if d0 < eps_sq && best.is_none_or(|(_, _, bd)| d0 < bd) {
                    best = Some((j, false, d0));
                }
                let d1 = tail.dist_sq(b);
                if d1 < eps_sq && best.is_none_or(|(_, _, bd)| d1 < bd) {
                    best = Some((j, true, d1));
                }
            }
            if let Some((j, rev, _)) = best {
                used[j] = true;
                let next_pt = if rev { raw_segs[j].0 } else { raw_segs[j].1 };
                if tail.dist_sq(next_pt) > 1e-5 {
                    poly.push(next_pt);
                }
            } else {
                break;
            }
        }

        if poly.len() >= 3 {
            let simplified = simplify_collinear(&poly);
            if simplified.len() >= 3 && signed_area_2d(&simplified).abs() > 0.25 {
                loops.push(simplified);
            }
        }
    }
    loops
}

fn simplify_collinear(poly: &[Pt2]) -> Vec<Pt2> {
    let n = poly.len();
    if n <= 3 {
        return poly.to_vec();
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = poly[(i + n - 1) % n];
        let curr = poly[i];
        let next = poly[(i + 1) % n];
        let ax = curr.x - prev.x;
        let ay = curr.y - prev.y;
        let bx = next.x - curr.x;
        let by = next.y - curr.y;
        let cross = (ax * by - ay * bx).abs();
        let len_prod = ((ax * ax + ay * ay) * (bx * bx + by * by)).sqrt();
        if len_prod < 1e-6 || cross / len_prod > 0.008 {
            out.push(curr);
        }
    }
    out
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

fn point_in_contours(p: Pt2, contours: &[Vec<Pt2>]) -> bool {
    let mut count = 0usize;
    for poly in contours {
        if point_in_poly(p, poly) {
            count += 1;
        }
    }
    count % 2 == 1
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

/// Generate sparse infill polylines supporting Gyroid, Grid, Rectilinear, Honeycomb, Triangles, Lines, Cubic.
fn generate_infill(
    outers: &[Vec<Pt2>],
    holes: &[&Vec<Pt2>],
    pattern: InfillPattern,
    spacing: f32,
    layer_idx: usize,
    z: f32,
    direction_deg: f32,
) -> Vec<Vec<Pt2>> {
    match pattern {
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
/// Rendered PNG thumbnail embedded into exported G-code files for printer screens & web UIs.
#[derive(Debug, Clone)]
pub struct GcodeThumbnail {
    pub width: u32,
    pub height: u32,
    pub png_bytes: Vec<u8>,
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
        if layer.index == 0 || layer.index % 5 == 0 {
            let _ = writeln!(out, "M73 P{pct} R{rem_min}");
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
        if layer.index == process.disable_fan_first_layers {
            let fan_pct = filament.fan_percent.min(process.max_fan_speed_pct);
            let pwm = ((fan_pct / 100.0) * 255.0).round() as u8;
            let _ = writeln!(out, "M106 S{pwm} ; Enable part cooling fan");
        }
        let _ = writeln!(
            out,
            "G1 Z{:.3} F{:.0}",
            layer.z,
            (printer.max_speed_mm_s * 60.0).min(12000.0)
        );

        let mut last_kind: Option<FeatureKind> = None;
        for seg in &layer.segments {
            if last_kind != Some(seg.kind) {
                let _ = writeln!(out, ";TYPE:{}", seg.kind.gcode_type());
                last_kind = Some(seg.kind);
            }
            let x = seg.to.x + ox;
            let y = seg.to.y + oy;
            let f = seg.speed_mm_s * 60.0;
            if seg.kind == FeatureKind::Travel {
                if !retracted && printer.retraction_length > 0.01 {
                    let _ = writeln!(
                        out,
                        "G1 E-{:.4} F{:.0}",
                        printer.retraction_length,
                        printer.retraction_speed * 60.0
                    );
                    if printer.z_hop > 0.01 {
                        let _ = writeln!(out, "G1 Z{:.3} F6000", layer.z + printer.z_hop);
                    }
                    retracted = true;
                }
                let _ = writeln!(out, "G0 X{x:.3} Y{y:.3} F{f:.0}");
            } else {
                if retracted {
                    if printer.z_hop > 0.01 {
                        let _ = writeln!(out, "G1 Z{:.3} F6000", layer.z);
                    }
                    let _ = writeln!(
                        out,
                        "G1 E{:.4} F{:.0}",
                        printer.retraction_length,
                        printer.deretraction_speed * 60.0
                    );
                    retracted = false;
                }
                let _ = writeln!(out, "G1 X{x:.3} Y{y:.3} E{:.5} F{f:.0}", seg.e_delta_mm);
            }
        }
    }

    // Custom Machine End G-code (expanded with printer/filament placeholders)
    let _ = writeln!(out, ";END_GCODE");
    let end_gcode = expand_gcode_template(&printer.machine_end_gcode, printer, filament, None);
    let _ = writeln!(out, "{end_gcode}");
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

    // Embed PNG Base64 thumbnails matching the printer's native display/web UI specification
    if printer.emit_thumbnails && !thumbnails.is_empty() {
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

    // Best-supported firmware dialect commands for acceleration, pressure advance & object exclusion
    let accel = process.normal_accel.min(printer.max_accel_mm_s2);
    let travel_accel = process.travel_accel.min(printer.max_accel_mm_s2);
    match printer.gcode_flavor {
        GcodeFlavor::Klipper => {
            let _ = writeln!(
                out,
                "SET_VELOCITY_LIMIT VELOCITY={:.0} ACCEL={:.0}",
                printer.max_speed_mm_s, accel
            );
            if filament.pressure_advance > 0.0 {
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
            if filament.pressure_advance > 0.0 {
                let _ = writeln!(
                    out,
                    "M900 K{:.4} L1000 M10 ; Bambu pressure advance",
                    filament.pressure_advance
                );
            }
        }
        GcodeFlavor::Marlin => {
            let _ = writeln!(
                out,
                "M204 P{:.0} T{:.0} ; Marlin print/travel acceleration",
                accel, travel_accel
            );
            if filament.pressure_advance > 0.0 {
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
            "[first_layer_bed_temperature]",
            &format!("{:.0}", filament.first_layer_bed_temp),
        )
        .replace(
            "[nozzle_temperature]",
            &format!("{:.0}", filament.nozzle_temp),
        )
        .replace("[bed_temperature]", &format!("{:.0}", filament.bed_temp))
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
}
