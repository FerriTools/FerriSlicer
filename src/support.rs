use crate::mesh::{Bounds, Triangle};
use crate::profiles::{ProcessProfile, SupportStyle, SupportType};
use crate::slicer::{point_in_contours, Pt2};

/// Single 2D grid column supporting an overhang region.
pub struct SupportCell {
    pub x: f32,
    pub y: f32,
    pub bot_z: f32,
    pub top_z: f32,
    pub interface_z: f32,
    pub bot_interface_z: f32,
}

/// Organic / Tree support branch curving smoothly from base to overhang island,
/// with collision-avoiding waypoints computed top-down.
pub struct TreeBranch {
    pub base_x: f32,
    pub base_y: f32,
    pub tip_x: f32,
    pub tip_y: f32,
    pub bot_z: f32,
    pub top_z: f32,
    pub interface_z: f32,
    pub bot_interface_z: f32,
    pub base_r: f32,
    pub tip_r: f32,
    /// Ordered (x, y, z) centerline samples from `bot_z` to `top_z`.
    pub waypoints: Vec<(f32, f32, f32)>,
}

impl TreeBranch {
    /// Interpolate the collision-avoiding branch centerline at height `z`.
    pub fn center_at_z(&self, z: f32) -> (f32, f32) {
        if self.waypoints.len() >= 2 {
            if z <= self.waypoints[0].2 {
                return (self.waypoints[0].0, self.waypoints[0].1);
            }
            let last = self.waypoints[self.waypoints.len() - 1];
            if z >= last.2 {
                return (last.0, last.1);
            }
            for pair in self.waypoints.windows(2) {
                let a = pair[0];
                let b = pair[1];
                if z >= a.2 && z <= b.2 {
                    let dz = (b.2 - a.2).max(1e-4);
                    let t = ((z - a.2) / dz).clamp(0.0, 1.0);
                    return (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                }
            }
        }
        let span = (self.top_z - self.bot_z).max(0.1);
        let t = ((z - self.bot_z) / span).clamp(0.0, 1.0);
        let s = t * t * (3.0 - 2.0 * t);
        (
            self.base_x + (self.tip_x - self.base_x) * s,
            self.base_y + (self.tip_y - self.base_y) * s,
        )
    }
}

/// Precomputed per-cell support height map and Tree/Organic branch plan.
pub struct SupportPlan {
    pub cell_size: f32,
    pub cells: Vec<SupportCell>,
    pub branches: Vec<TreeBranch>,
    pub has_overhangs: bool,
}

impl SupportPlan {
    /// Build a support plan from triangles alone (used by standalone tools & MCP).
    pub fn build(tris: &[Triangle], bounds: &Bounds, process: &ProcessProfile, lh: f32) -> Self {
        Self::build_with_layers(tris, bounds, &[], &[], process, lh)
    }

    /// Build a support plan with optional per-layer 2D contours for bridge detection,
    /// critical-region filtering, and collision-avoiding tree branch routing.
    pub fn build_with_layers(
        tris: &[Triangle],
        bounds: &Bounds,
        layer_contours: &[Vec<Vec<Pt2>>],
        layer_zs: &[f32],
        process: &ProcessProfile,
        lh: f32,
    ) -> Self {
        let overhang_tris: Vec<&Triangle> = tris
            .iter()
            .filter(|t| t.is_overhang(process.overhang_threshold_deg))
            .collect();

        if overhang_tris.is_empty() || !process.enable_support || process.support_type.is_manual() {
            return Self {
                cell_size: 1.6,
                cells: Vec::new(),
                branches: Vec::new(),
                has_overhangs: !overhang_tris.is_empty(),
            };
        }

        let cell_size = 1.6_f32;
        let pad = 2.0_f32;
        let min_x = bounds.min.x - pad;
        let min_y = bounds.min.y - pad;
        let nx = (((bounds.max.x + pad - min_x) / cell_size).ceil() as usize).clamp(4, 240);
        let ny = (((bounds.max.y + pad - min_y) / cell_size).ceil() as usize).clamp(4, 240);

        let mut oh_z = vec![f32::INFINITY; nx * ny];
        let mut oh_area = vec![0.0_f32; nx * ny];

        // 1. Exact per-triangle 2D barycentric rasterization of overhang footprints.
        for t in &overhang_tris {
            let area = t.area();
            if process.remove_small_overhangs && area < 0.35 {
                continue;
            }
            let tx0 = t.v0.x.min(t.v1.x).min(t.v2.x);
            let tx1 = t.v0.x.max(t.v1.x).max(t.v2.x);
            let ty0 = t.v0.y.min(t.v1.y).min(t.v2.y);
            let ty1 = t.v0.y.max(t.v1.y).max(t.v2.y);

            let gx0 = (((tx0 - min_x) / cell_size).floor() as isize).clamp(0, nx as isize - 1) as usize;
            let gx1 = (((tx1 - min_x) / cell_size).ceil() as isize).clamp(0, nx as isize - 1) as usize;
            let gy0 = (((ty0 - min_y) / cell_size).floor() as isize).clamp(0, ny as isize - 1) as usize;
            let gy1 = (((ty1 - min_y) / cell_size).ceil() as isize).clamp(0, ny as isize - 1) as usize;

            let p0 = Pt2::new(t.v0.x, t.v0.y);
            let p1 = Pt2::new(t.v1.x, t.v1.y);
            let p2 = Pt2::new(t.v2.x, t.v2.y);
            let denom = (p1.y - p2.y) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.y - p2.y);

            for gy in gy0..=gy1 {
                let cy = min_y + (gy as f32 + 0.5) * cell_size;
                for gx in gx0..=gx1 {
                    let cx = min_x + (gx as f32 + 0.5) * cell_size;
                    let z_hit = if denom.abs() > 1e-5 {
                        let a = ((p1.y - p2.y) * (cx - p2.x) + (p2.x - p1.x) * (cy - p2.y)) / denom;
                        let b = ((p2.y - p0.y) * (cx - p2.x) + (p0.x - p2.x) * (cy - p2.y)) / denom;
                        let c = 1.0 - a - b;
                        if a >= -0.15 && b >= -0.15 && c >= -0.15 {
                            Some(a * t.v0.z + b * t.v1.z + c * t.v2.z)
                        } else {
                            None
                        }
                    } else {
                        Some(t.v0.z.min(t.v1.z).min(t.v2.z))
                    };

                    if let Some(zh) = z_hit {
                        if zh > lh * 2.0 {
                            let idx = gy * nx + gx;
                            if zh < oh_z[idx] {
                                oh_z[idx] = zh;
                            }
                            oh_area[idx] += area;
                        }
                    }
                }
            }
        }

        // 2. Find highest upward-facing model surface underneath each overhang cell
        //    so supports respect `support_on_build_plate_only` & `support_bottom_z_distance`.
        //    Use exact barycentric point-in-triangle testing and interpolated Z so vertical
        //    walls / window frames never leak their high Z into adjacent empty air cells.
        let mut floor_z = vec![0.0_f32; nx * ny];
        let mut upward_tris: Vec<(f32, f32, f32, f32, &Triangle)> = Vec::new();
        for t in tris {
            if t.normal.z < 0.25 {
                continue;
            }
            let tz_max = t.v0.z.max(t.v1.z).max(t.v2.z);
            if tz_max < lh {
                continue;
            }
            let tx0 = t.v0.x.min(t.v1.x).min(t.v2.x);
            let tx1 = t.v0.x.max(t.v1.x).max(t.v2.x);
            let ty0 = t.v0.y.min(t.v1.y).min(t.v2.y);
            let ty1 = t.v0.y.max(t.v1.y).max(t.v2.y);
            upward_tris.push((tx0, tx1, ty0, ty1, t));

            let v0x = t.v0.x;
            let v0y = t.v0.y;
            let v1x = t.v1.x;
            let v1y = t.v1.y;
            let v2x = t.v2.x;
            let v2y = t.v2.y;
            let denom = (v1y - v2y) * (v0x - v2x) + (v2x - v1x) * (v0y - v2y);
            if denom.abs() <= 1e-6 {
                continue;
            }

            let gx0 = (((tx0 - min_x) / cell_size).floor() as isize).clamp(0, nx as isize - 1) as usize;
            let gx1 = (((tx1 - min_x) / cell_size).ceil() as isize).clamp(0, nx as isize - 1) as usize;
            let gy0 = (((ty0 - min_y) / cell_size).floor() as isize).clamp(0, ny as isize - 1) as usize;
            let gy1 = (((ty1 - min_y) / cell_size).ceil() as isize).clamp(0, ny as isize - 1) as usize;

            for gy in gy0..=gy1 {
                let cy = min_y + (gy as f32 + 0.5) * cell_size;
                for gx in gx0..=gx1 {
                    let idx = gy * nx + gx;
                    if !oh_z[idx].is_finite() {
                        continue;
                    }
                    let cx = min_x + (gx as f32 + 0.5) * cell_size;
                    let a = ((v1y - v2y) * (cx - v2x) + (v2x - v1x) * (cy - v2y)) / denom;
                    let b = ((v2y - v0y) * (cx - v2x) + (v0x - v2x) * (cy - v2y)) / denom;
                    let c = 1.0 - a - b;
                    if a < -0.02 || b < -0.02 || c < -0.02 {
                        continue;
                    }
                    let zh = a * t.v0.z + b * t.v1.z + c * t.v2.z;
                    if zh > lh && zh < oh_z[idx] - lh * 1.5 && zh > floor_z[idx] {
                        floor_z[idx] = zh;
                    }
                }
            }
        }

        // Helper: exact downward raycast against upward-facing model triangles at (x, y)
        // below `max_z`, returning the highest solid surface Z (or 0.0 for the build plate).
        let surface_z_below = |x: f32, y: f32, max_z: f32| -> f32 {
            let mut best = 0.0_f32;
            for &(tx0, tx1, ty0, ty1, t) in &upward_tris {
                if x < tx0 - 0.05 || x > tx1 + 0.05 || y < ty0 - 0.05 || y > ty1 + 0.05 {
                    continue;
                }
                let v0x = t.v0.x;
                let v0y = t.v0.y;
                let v1x = t.v1.x;
                let v1y = t.v1.y;
                let v2x = t.v2.x;
                let v2y = t.v2.y;
                let denom = (v1y - v2y) * (v0x - v2x) + (v2x - v1x) * (v0y - v2y);
                if denom.abs() <= 1e-6 {
                    continue;
                }
                let a = ((v1y - v2y) * (x - v2x) + (v2x - v1x) * (y - v2y)) / denom;
                let b = ((v2y - v0y) * (x - v2x) + (v0x - v2x) * (y - v2y)) / denom;
                let c = 1.0 - a - b;
                if a >= -0.02 && b >= -0.02 && c >= -0.02 {
                    let zh = a * t.v0.z + b * t.v1.z + c * t.v2.z;
                    if zh > lh && zh < max_z - lh * 1.0 && zh > best {
                        best = zh;
                    }
                }
            }
            best
        };

        // Helper: query model occupancy at (x, y, z) using layer contours if available.
        let contours_at = |query_z: f32| -> Option<&[Vec<Pt2>]> {
            if layer_contours.is_empty() || layer_zs.is_empty() {
                return None;
            }
            let idx = layer_zs
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    ((*a - query_z).abs())
                        .partial_cmp(&((*b - query_z).abs()))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)?;
            layer_contours.get(idx).map(Vec::as_slice)
        };

        // 3. Filter cells by overlap with the layer immediately below (layer-to-layer support check).
        if !layer_contours.is_empty() {
            let overlap_frac = (process.support_threshold_overlap_pct / 100.0).clamp(0.1, 0.95);
            let probe = process.line_width * (1.0 - overlap_frac).max(0.15);
            for gy in 0..ny {
                let cy = min_y + (gy as f32 + 0.5) * cell_size;
                for gx in 0..nx {
                    let idx = gy * nx + gx;
                    if !oh_z[idx].is_finite() {
                        continue;
                    }
                    let cx = min_x + (gx as f32 + 0.5) * cell_size;
                    let below_z = (oh_z[idx] - lh).max(lh * 0.5);
                    if let Some(below) = contours_at(below_z) {
                        // If the cell center itself is already supported by the layer directly below,
                        // it does not need external support.
                        if point_in_contours(Pt2::new(cx, cy), below) {
                            oh_z[idx] = f32::INFINITY;
                            continue;
                        }
                        // For critical-regions-only mode, OrcaSlicer skips shallow lip/eave
                        // overhangs attached directly to a supporting wall (like a ~1 mm roof eave),
                        // reserving supports for true floating islands and deep cantilevers.
                        if process.support_critical_regions_only {
                            let crit_probe = (process.line_width * 3.5).max(cell_size * 0.95).max(probe);
                            let diag_probe = crit_probe * std::f32::consts::FRAC_1_SQRT_2;
                            let near_wall = [
                                Pt2::new(cx + crit_probe, cy),
                                Pt2::new(cx - crit_probe, cy),
                                Pt2::new(cx, cy + crit_probe),
                                Pt2::new(cx, cy - crit_probe),
                                Pt2::new(cx + diag_probe, cy + diag_probe),
                                Pt2::new(cx - diag_probe, cy + diag_probe),
                                Pt2::new(cx + diag_probe, cy - diag_probe),
                                Pt2::new(cx - diag_probe, cy - diag_probe),
                            ]
                            .iter()
                            .any(|&p| point_in_contours(p, below));
                            if near_wall {
                                oh_z[idx] = f32::INFINITY;
                            }
                        }
                    }
                }
            }
        }

        // 4. Connected-component island analysis for `dont_support_bridges` & `support_critical_regions_only`.
        let mut island_visited = vec![false; nx * ny];
        let max_bridge = process.max_bridge_length.clamp(2.0, 50.0);
        for sy in 0..ny {
            for sx in 0..nx {
                let sidx = sy * nx + sx;
                if island_visited[sidx] || !oh_z[sidx].is_finite() {
                    continue;
                }
                let mut stack = vec![(sx, sy)];
                let mut island = Vec::new();
                island_visited[sidx] = true;
                while let Some((gx, gy)) = stack.pop() {
                    let idx = gy * nx + gx;
                    let z0 = oh_z[idx];
                    island.push((gx, gy, idx, z0));
                    for dy in -1_isize..=1 {
                        for dx in -1_isize..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx_i = gx as isize + dx;
                            let ny_i = gy as isize + dy;
                            if nx_i >= 0 && nx_i < nx as isize && ny_i >= 0 && ny_i < ny as isize {
                                let nidx = ny_i as usize * nx + nx_i as usize;
                                if !island_visited[nidx]
                                    && oh_z[nidx].is_finite()
                                    && (oh_z[nidx] - z0).abs() <= lh * 6.0
                                {
                                    island_visited[nidx] = true;
                                    stack.push((nx_i as usize, ny_i as usize));
                                }
                            }
                        }
                    }
                }

                let mut ix_min = f32::INFINITY;
                let mut ix_max = f32::NEG_INFINITY;
                let mut iy_min = f32::INFINITY;
                let mut iy_max = f32::NEG_INFINITY;
                let mut z_sum = 0.0_f32;
                let mut total_area = 0.0_f32;
                for &(gx, gy, idx, z0) in &island {
                    let cx = min_x + (gx as f32 + 0.5) * cell_size;
                    let cy = min_y + (gy as f32 + 0.5) * cell_size;
                    ix_min = ix_min.min(cx);
                    ix_max = ix_max.max(cx);
                    iy_min = iy_min.min(cy);
                    iy_max = iy_max.max(cy);
                    z_sum += z0;
                    total_area += oh_area[idx];
                }
                let span_x = (ix_max - ix_min) + cell_size;
                let span_y = (iy_max - iy_min) + cell_size;
                let avg_z = z_sum / island.len().max(1) as f32;
                let island_cx = (ix_min + ix_max) * 0.5;
                let island_cy = (iy_min + iy_max) * 0.5;

                // Small overhang speck removal
                if process.remove_small_overhangs && island.len() <= 2 && total_area < 3.5 {
                    for &(_, _, idx, _) in &island {
                        oh_z[idx] = f32::INFINITY;
                    }
                    continue;
                }

                // Bridge / Arch detection:
                // - When `dont_support_bridges` is enabled, skip overhangs anchored on both
                //   opposite sides along the shorter span within `max_bridge_length`.
                // - When `support_critical_regions_only` is enabled, OrcaSlicer restricts supports
                //   to true floating islands / sharp cantilevers and skips self-supporting arches
                //   & window openings anchored on both opposite sides.
                if process.dont_support_bridges || process.support_critical_regions_only {
                    let min_span = span_x.min(span_y);
                    let span_limit = if process.support_critical_regions_only {
                        max_bridge.max(20.0)
                    } else {
                        max_bridge
                    };
                    if min_span <= span_limit {
                        let below_z = (avg_z - lh * 1.5).max(lh * 0.5);
                        let is_bridged = if let Some(below) = contours_at(below_z) {
                            let anchored_side = |px: f32, py: f32, dx: f32, dy: f32| -> bool {
                                [0.75_f32, 1.5, 2.25].iter().any(|&m| {
                                    point_in_contours(
                                        Pt2::new(px + dx * cell_size * m, py + dy * cell_size * m),
                                        below,
                                    )
                                })
                            };
                            let x_anchored = anchored_side(ix_min, island_cy, -1.0, 0.0)
                                && anchored_side(ix_max, island_cy, 1.0, 0.0);
                            let y_anchored = anchored_side(island_cx, iy_min, 0.0, -1.0)
                                && anchored_side(island_cx, iy_max, 0.0, 1.0);
                            (span_x <= span_limit && x_anchored)
                                || (span_y <= span_limit && y_anchored)
                        } else {
                            // Fallback without layer contours: check if island is enclosed inside model XY bounds
                            // with a short span typical of internal bridges/windows.
                            min_span <= span_limit * 0.75
                                && ix_min > bounds.min.x + 2.0
                                && ix_max < bounds.max.x - 2.0
                                && iy_min > bounds.min.y + 2.0
                                && iy_max < bounds.max.y - 2.0
                        };
                        if is_bridged {
                            for &(_, _, idx, _) in &island {
                                oh_z[idx] = f32::INFINITY;
                            }
                            continue;
                        }
                    }
                }
            }
        }

        // 4b. Normal support horizontal expansion (`support_expansion` in mm).
        if !process.support_type.is_tree() && process.support_expansion > 0.05 {
            let expand_steps = ((process.support_expansion / cell_size).ceil() as usize).clamp(1, 6);
            for _ in 0..expand_steps {
                let prev_oh = oh_z.clone();
                let prev_fl = floor_z.clone();
                for gy in 0..ny {
                    for gx in 0..nx {
                        let idx = gy * nx + gx;
                        if prev_oh[idx].is_finite() {
                            continue;
                        }
                        let mut best_oh = f32::INFINITY;
                        let mut best_fl = 0.0_f32;
                        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                            let nx_i = gx as isize + dx;
                            let ny_i = gy as isize + dy;
                            if nx_i >= 0 && nx_i < nx as isize && ny_i >= 0 && ny_i < ny as isize {
                                let nidx = ny_i as usize * nx + nx_i as usize;
                                if prev_oh[nidx] < best_oh {
                                    best_oh = prev_oh[nidx];
                                    best_fl = prev_fl[nidx];
                                }
                            }
                        }
                        if best_oh.is_finite() {
                            oh_z[idx] = best_oh;
                            floor_z[idx] = best_fl;
                        }
                    }
                }
            }
        }

        // 5. Build filtered SupportCell list.
        //    When `independent_support_layer_height` is false, OrcaSlicer rounds top/bottom Z
        //    distances to exact multiples of the layer height. A value of 0.0 is preserved for
        //    soluble support interfaces (direct contact).
        let snap_gap = |g: f32| -> f32 {
            let g = g.max(0.0);
            if g <= 1e-4 {
                0.0
            } else if process.independent_support_layer_height {
                g
            } else {
                ((g / lh).round().max(1.0)) * lh
            }
        };
        let top_gap = snap_gap(process.support_top_z_distance);
        let bot_gap = snap_gap(process.support_bottom_z_distance);
        let iface_h = (process.support_interface_layers as f32) * lh;
        let bot_iface_h = (process.support_interface_bottom_layers as f32) * lh;
        let mut cells = Vec::new();

        for gy in 0..ny {
            for gx in 0..nx {
                let idx = gy * nx + gx;
                if !oh_z[idx].is_finite() {
                    continue;
                }

                let top_z = oh_z[idx] - top_gap;
                let lands_on_model = floor_z[idx] > lh * 1.5;
                if process.support_on_build_plate_only
                    && lands_on_model
                    && !process.support_type.is_tree()
                {
                    continue;
                }
                let bot_z = if lands_on_model {
                    floor_z[idx] + bot_gap
                } else {
                    0.0
                };
                if top_z - bot_z < lh * 1.5 {
                    continue;
                }
                let x = min_x + (gx as f32 + 0.5) * cell_size;
                let y = min_y + (gy as f32 + 0.5) * cell_size;
                let bot_interface_z = if lands_on_model && bot_iface_h > 0.0 {
                    (bot_z + bot_iface_h).min(top_z)
                } else {
                    bot_z
                };
                cells.push(SupportCell {
                    x,
                    y,
                    bot_z,
                    top_z,
                    interface_z: (top_z - iface_h).max(bot_z),
                    bot_interface_z,
                });
            }
        }

        // 6. For Tree (Auto) / Tree (Organic), cluster overhang cells into collision-avoiding branches.
        let mut branches = Vec::new();
        if process.support_type.is_tree() && !cells.is_empty() {
            let (style_diam_mult, style_cluster_mult, is_organic_style) = match process.support_style {
                SupportStyle::TreeSlim => (0.75_f32, 0.80_f32, true),
                SupportStyle::TreeStrong => (1.30_f32, 1.20_f32, false),
                SupportStyle::Organic => (0.90_f32, 0.85_f32, true),
                SupportStyle::TreeHybrid => (1.10_f32, 1.05_f32, false),
                _ => (1.0_f32, 1.0_f32, process.support_type == SupportType::TreeOrganic),
            };
            let top_rate_scale = (30.0 / process.tree_support_top_rate.clamp(5.0, 100.0))
                .sqrt()
                .clamp(0.45, 2.0);
            let cluster_r = (process.tree_branch_distance.clamp(1.0, 20.0)
                * 1.4
                * style_cluster_mult
                * top_rate_scale)
                .clamp(2.2, 20.0);
            let mut visited = vec![false; cells.len()];
            let base_r_cfg =
                (process.tree_branch_diameter * 0.5 * style_diam_mult).clamp(1.0, 8.0);
            let tip_r = (process.tree_tip_diameter * 0.5).clamp(0.4, base_r_cfg);
            let diam_angle_tan = process
                .tree_branch_diameter_angle
                .clamp(0.0, 20.0)
                .to_radians()
                .tan();
            let max_angle_tan = process.tree_branch_angle.clamp(15.0, 60.0).to_radians().tan();
            let xy_clear = process.support_xy_distance.max(0.30);
            let model_cx = bounds.center().x;
            let model_cy = bounds.center().y;

            for i in 0..cells.len() {
                if visited[i] {
                    continue;
                }
                visited[i] = true;
                let seed = &cells[i];
                let mut sum_x = seed.x;
                let mut sum_y = seed.y;
                let mut min_top = seed.top_z;
                let mut count = 1usize;

                for j in (i + 1)..cells.len() {
                    if visited[j] {
                        continue;
                    }
                    let dx = cells[j].x - seed.x;
                    let dy = cells[j].y - seed.y;
                    let dz = (cells[j].top_z - seed.top_z).abs();
                    if dx * dx + dy * dy <= cluster_r * cluster_r && dz <= 6.0 {
                        visited[j] = true;
                        sum_x += cells[j].x;
                        sum_y += cells[j].y;
                        min_top = min_top.min(cells[j].top_z);
                        count += 1;
                    }
                }

                let tip_x = sum_x / count as f32;
                let tip_y = sum_y / count as f32;
                let est_bot_z = if process.support_on_build_plate_only {
                    0.0
                } else {
                    let s = surface_z_below(tip_x, tip_y, min_top);
                    if s > lh * 1.5 { s + bot_gap } else { 0.0 }
                };
                if min_top - est_bot_z < lh * 1.5 {
                    continue;
                }

                let raw_tip_r = tip_r + (count as f32).sqrt() * 0.35;
                // Decompiled from orca-slicer 0x2dab220 (TreeSupport::calc_branch_radius)
                // and 0x2dab280 (TreeSupport::calc_radius).
                let cluster_tip_r = tree_calc_branch_radius(
                    tip_r,
                    raw_tip_r,
                    0.85,
                    0.4,
                    base_r_cfg * 1.15,
                    tip_r,
                    1,
                );
                let height_grown_r =
                    cluster_tip_r + (min_top - est_bot_z).max(0.0) * diam_angle_tan;
                let final_base_r = base_r_cfg
                    .max(cluster_tip_r)
                    .max(height_grown_r.min(base_r_cfg * 1.6));

                // Route branch top-down from `min_top` toward `0.0`, dodging model contours
                // and (when `support_on_build_plate_only == false`) landing cleanly on the first
                // real upward-facing model surface directly underneath `(cur_x, cur_y)` — never
                // terminating in mid-air.
                let out_dx = tip_x - model_cx;
                let out_dy = tip_y - model_cy;
                let out_len = (out_dx * out_dx + out_dy * out_dy).sqrt();
                let (ux, uy) = if out_len > 1e-3 {
                    (out_dx / out_len, out_dy / out_len)
                } else {
                    (1.0, 0.0)
                };

                let step_z = 1.0_f32;
                let n_steps = ((min_top / step_z).ceil() as usize).clamp(2, 240);
                let mut waypoints_desc: Vec<(f32, f32, f32)> = Vec::with_capacity(n_steps + 1);
                let mut cur_x = tip_x;
                let mut cur_y = tip_y;
                let mut prev_z = min_top;
                waypoints_desc.push((cur_x, cur_y, min_top));

                // 12 escape angles around 360°, ordered outward-first
                const ESCAPE_ANGLES: [f32; 12] = [
                    0.0, 0.52, -0.52, 1.05, -1.05, 1.57, -1.57, 2.09, -2.09, 2.62, -2.62, std::f32::consts::PI,
                ];

                let mut actual_bot_z = 0.0_f32;
                let mut pierced_model = false;
                for s in 1..=n_steps {
                    let frac = s as f32 / n_steps as f32;
                    let z_here = (min_top * (1.0 - frac)).max(0.0);
                    let dz = min_top / n_steps as f32;
                    let max_shift = dz * max_angle_tan;
                    let r_here = cluster_tip_r + (final_base_r - cluster_tip_r) * frac;

                    // When allowed to rest on model geometry (`!support_on_build_plate_only`),
                    // check BEFORE horizontal dodging whether we are crossing an upward-facing
                    // model surface directly below `(cur_x, cur_y)`. If so, land cleanly there!
                    if !process.support_on_build_plate_only {
                        let surf_z = surface_z_below(cur_x, cur_y, prev_z);
                        if surf_z > lh * 1.5 && z_here <= surf_z + bot_gap {
                            let land_z = (surf_z + bot_gap).min(prev_z);
                            waypoints_desc.push((cur_x, cur_y, land_z));
                            actual_bot_z = land_z;
                            break;
                        }
                    }

                    if let Some(layer_c) = contours_at(z_here) {
                        let check_r = (r_here * 0.85 + xy_clear).max(0.6);
                        let diag = check_r * std::f32::consts::FRAC_1_SQRT_2;
                        let center_in_model = |px: f32, py: f32| -> bool {
                            point_in_contours(Pt2::new(px, py), layer_c)
                        };
                        let collides = |px: f32, py: f32| -> bool {
                            center_in_model(px, py)
                                || point_in_contours(Pt2::new(px + check_r, py), layer_c)
                                || point_in_contours(Pt2::new(px - check_r, py), layer_c)
                                || point_in_contours(Pt2::new(px, py + check_r), layer_c)
                                || point_in_contours(Pt2::new(px, py - check_r), layer_c)
                                || point_in_contours(Pt2::new(px + diag, py + diag), layer_c)
                                || point_in_contours(Pt2::new(px - diag, py + diag), layer_c)
                                || point_in_contours(Pt2::new(px + diag, py - diag), layer_c)
                                || point_in_contours(Pt2::new(px - diag, py - diag), layer_c)
                        };

                        // If `!support_on_build_plate_only` and the branch center entered solid
                        // model geometry, ONLY land if there is an actual upward-facing surface
                        // directly underneath `(cur_x, cur_y)` — never invent a mid-air landing
                        // beside a vertical wall!
                        if !process.support_on_build_plate_only && center_in_model(cur_x, cur_y) {
                            let surf_z = surface_z_below(cur_x, cur_y, prev_z + lh);
                            if surf_z > lh * 1.5 {
                                let land_z = (surf_z + bot_gap).min(prev_z);
                                waypoints_desc.push((cur_x, cur_y, land_z));
                                actual_bot_z = land_z;
                                break;
                            }
                        }

                        if collides(cur_x, cur_y) {
                            let mut moved = false;
                            // Try 12 directions at 0.5x and 1.0x max_shift to stay completely clear
                            'escape: for &shift_scale in &[0.6_f32, 1.0_f32] {
                                let shift = max_shift * shift_scale;
                                for &ang_off in &ESCAPE_ANGLES {
                                    let ca = ang_off.cos();
                                    let sa = ang_off.sin();
                                    let dx = ux * ca - uy * sa;
                                    let dy = ux * sa + uy * ca;
                                    let cand_x = cur_x + dx * shift;
                                    let cand_y = cur_y + dy * shift;
                                    if !collides(cand_x, cand_y) {
                                        cur_x = cand_x;
                                        cur_y = cand_y;
                                        moved = true;
                                        break 'escape;
                                    }
                                }
                            }
                            if !moved {
                                // Fallback: try to at least keep the center outside the model
                                let mut center_clear = false;
                                for &ang_off in &ESCAPE_ANGLES {
                                    let ca = ang_off.cos();
                                    let sa = ang_off.sin();
                                    let cand_x = cur_x + (ux * ca - uy * sa) * max_shift;
                                    let cand_y = cur_y + (ux * sa + uy * ca) * max_shift;
                                    if !center_in_model(cand_x, cand_y) {
                                        cur_x = cand_x;
                                        cur_y = cand_y;
                                        center_clear = true;
                                        break;
                                    }
                                }
                                if !center_clear {
                                    if !process.support_on_build_plate_only {
                                        // Only land if there is a real upward-facing model surface
                                        // directly underneath `(cur_x, cur_y)` (never float beside a vertical wall).
                                        let surf_z = surface_z_below(cur_x, cur_y, prev_z + lh);
                                        if surf_z > lh * 1.5 {
                                            let land_z = (surf_z + bot_gap).min(prev_z);
                                            if min_top - land_z >= lh * 1.5 {
                                                waypoints_desc.push((cur_x, cur_y, land_z));
                                                actual_bot_z = land_z;
                                                break;
                                            }
                                        }
                                    }
                                    // Cannot route without piercing the model -> reject branch!
                                    pierced_model = true;
                                    break;
                                }
                            }
                        } else if is_organic_style {
                            let gentle = (max_shift * 0.15).min(0.5);
                            let cand_x = cur_x + ux * gentle;
                            let cand_y = cur_y + uy * gentle;
                            if !collides(cand_x, cand_y) {
                                cur_x = cand_x;
                                cur_y = cand_y;
                            }
                        }
                    } else if is_organic_style {
                        cur_x += ux * (max_shift * 0.25).min(0.6);
                        cur_y += uy * (max_shift * 0.25).min(0.6);
                    }

                    // Re-check surface after horizontal dodging so a branch that stepped onto
                    // a model ledge lands cleanly instead of piercing into it.
                    if !process.support_on_build_plate_only {
                        let surf_z = surface_z_below(cur_x, cur_y, prev_z);
                        if surf_z > lh * 1.5 && z_here <= surf_z + bot_gap {
                            let land_z = (surf_z + bot_gap).min(prev_z);
                            waypoints_desc.push((cur_x, cur_y, land_z));
                            actual_bot_z = land_z;
                            break;
                        }
                    }

                    waypoints_desc.push((cur_x, cur_y, z_here));
                    prev_z = z_here;
                }

                if pierced_model {
                    continue;
                }
                if min_top - actual_bot_z < lh * 1.5 {
                    continue;
                }

                let bot_z = actual_bot_z;
                waypoints_desc.reverse();
                let (base_x, base_y, _) = waypoints_desc[0];
                let bot_interface_z = if bot_z > lh * 1.5 && bot_iface_h > 0.0 {
                    (bot_z + bot_iface_h).min(min_top)
                } else {
                    bot_z
                };

                branches.push(TreeBranch {
                    base_x,
                    base_y,
                    tip_x,
                    tip_y,
                    bot_z,
                    top_z: min_top,
                    interface_z: (min_top - iface_h).max(bot_z),
                    bot_interface_z,
                    base_r: final_base_r,
                    tip_r: cluster_tip_r,
                    waypoints: waypoints_desc,
                });
            }
        }

        let has_overhangs = !cells.is_empty();
        Self {
            cell_size,
            cells,
            branches,
            has_overhangs,
        }
    }
}

/// Decompiled from OrcaSlicer 2.5.2 `Slic3r::TreeSupport::calc_branch_radius` (`0x2dab220`)
/// and `Slic3r::TreeSupport::calc_radius` (`0x2dab280`).
#[inline]
pub fn tree_calc_branch_radius(
    min_r: f32,
    cur_r: f32,
    growth_factor: f32,
    min_branch_r: f32,
    max_branch_r: f32,
    tip_r: f32,
    wall_loops: usize,
) -> f32 {
    let grown = if cur_r > min_r {
        min_r + (cur_r - min_r) * growth_factor
    } else {
        cur_r
    };
    let clamped = grown.max(min_branch_r).min(max_branch_r);
    if wall_loops > 0 {
        clamped.max(tip_r)
    } else {
        clamped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::make_benchmark_boat;
    use crate::profiles::ProcessProfile;

    #[test]
    fn tree_branches_never_float_when_build_plate_only_disabled() {
        let boat = make_benchmark_boat();
        let tris = &boat.triangles;
        let bounds = &boat.bounds;

        let mut process = ProcessProfile::presets()[2].clone(); // 0.20mm Standard
        process.enable_support = true;
        process.support_type = SupportType::TreeAuto;
        process.support_on_build_plate_only = false;

        let plan = SupportPlan::build(tris, bounds, &process, process.layer_height);
        assert!(
            !plan.branches.is_empty(),
            "benchmark boat should generate at least one tree support branch"
        );

        let bot_gap = process.support_bottom_z_distance.max(0.0);
        for b in &plan.branches {
            if b.bot_z <= 0.01 {
                continue; // cleanly grounded on build plate
            }
            // Must sit directly above an actual upward-facing model triangle at (base_x, base_y)
            let mut best_surface_z = 0.0_f32;
            for t in tris {
                if t.normal.z < 0.25 {
                    continue;
                }
                let denom = (t.v1.y - t.v2.y) * (t.v0.x - t.v2.x)
                    + (t.v2.x - t.v1.x) * (t.v0.y - t.v2.y);
                if denom.abs() <= 1e-6 {
                    continue;
                }
                let a = ((t.v1.y - t.v2.y) * (b.base_x - t.v2.x)
                    + (t.v2.x - t.v1.x) * (b.base_y - t.v2.y))
                    / denom;
                let bb = ((t.v2.y - t.v0.y) * (b.base_x - t.v2.x)
                    + (t.v0.x - t.v2.x) * (b.base_y - t.v2.y))
                    / denom;
                let c = 1.0 - a - bb;
                if a >= -0.02 && bb >= -0.02 && c >= -0.02 {
                    let zh = a * t.v0.z + bb * t.v1.z + c * t.v2.z;
                    if zh < b.bot_z + 0.05 && zh > best_surface_z {
                        best_surface_z = zh;
                    }
                }
            }
            assert!(
                best_surface_z > 0.0 && (b.bot_z - (best_surface_z + bot_gap)).abs() < 0.35,
                "floating tree branch detected at ({:.2}, {:.2}): bot_z={:.2}, surface_below={:.2}, bot_gap={:.2}",
                b.base_x,
                b.base_y,
                b.bot_z,
                best_surface_z,
                bot_gap
            );
        }
    }
}
