use crate::mesh::{Bounds, Triangle};
use crate::profiles::{ProcessProfile, SupportType};
use crate::slicer::Pt2;

/// Single 2D grid column supporting an overhang region.
pub struct SupportCell {
    pub x: f32,
    pub y: f32,
    pub bot_z: f32,
    pub top_z: f32,
    pub interface_z: f32,
}

/// Organic / Tree support branch curving smoothly from base to overhang island.
pub struct TreeBranch {
    pub base_x: f32,
    pub base_y: f32,
    pub tip_x: f32,
    pub tip_y: f32,
    pub bot_z: f32,
    pub top_z: f32,
    pub interface_z: f32,
    pub base_r: f32,
    pub tip_r: f32,
}

/// Precomputed per-cell support height map and Tree/Organic branch plan.
pub struct SupportPlan {
    pub cell_size: f32,
    pub cells: Vec<SupportCell>,
    pub branches: Vec<TreeBranch>,
    pub has_overhangs: bool,
}

impl SupportPlan {
    pub fn build(tris: &[Triangle], bounds: &Bounds, process: &ProcessProfile, lh: f32) -> Self {
        let overhang_tris: Vec<&Triangle> = tris
            .iter()
            .filter(|t| t.is_overhang(process.overhang_threshold_deg))
            .collect();

        if overhang_tris.is_empty() || !process.enable_support {
            return Self {
                cell_size: 1.8,
                cells: Vec::new(),
                branches: Vec::new(),
                has_overhangs: !overhang_tris.is_empty(),
            };
        }

        let cell_size = 1.8_f32;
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
        let mut floor_z = vec![0.0_f32; nx * ny];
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
            let gx0 = (((tx0 - min_x) / cell_size).floor() as isize).clamp(0, nx as isize - 1) as usize;
            let gx1 = (((tx1 - min_x) / cell_size).ceil() as isize).clamp(0, nx as isize - 1) as usize;
            let gy0 = (((ty0 - min_y) / cell_size).floor() as isize).clamp(0, ny as isize - 1) as usize;
            let gy1 = (((ty1 - min_y) / cell_size).ceil() as isize).clamp(0, ny as isize - 1) as usize;

            for gy in gy0..=gy1 {
                for gx in gx0..=gx1 {
                    let idx = gy * nx + gx;
                    if oh_z[idx].is_finite()
                        && tz_max < oh_z[idx] - lh * 1.5
                        && tz_max > floor_z[idx]
                    {
                        floor_z[idx] = tz_max;
                    }
                }
            }
        }

        // 3. Build filtered SupportCell list (removing tiny isolated chamfer specks if requested).
        let top_gap = process.support_top_z_distance.max(lh * 0.5);
        let bot_gap = process.support_bottom_z_distance.max(0.0);
        let iface_h = (process.support_interface_layers as f32) * lh;
        let mut cells = Vec::new();

        for gy in 0..ny {
            for gx in 0..nx {
                let idx = gy * nx + gx;
                if !oh_z[idx].is_finite() {
                    continue;
                }
                if process.remove_small_overhangs {
                    let mut neighbors = 0usize;
                    for dy in -1_isize..=1 {
                        for dx in -1_isize..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx_i = gx as isize + dx;
                            let ny_i = gy as isize + dy;
                            if nx_i >= 0
                                && nx_i < nx as isize
                                && ny_i >= 0
                                && ny_i < ny as isize
                                && oh_z[ny_i as usize * nx + nx_i as usize].is_finite()
                            {
                                neighbors += 1;
                            }
                        }
                    }
                    if neighbors == 0 && oh_area[idx] < 2.5 {
                        continue;
                    }
                }

                let top_z = oh_z[idx] - top_gap;
                let lands_on_model = floor_z[idx] > lh * 1.5;
                if process.support_on_build_plate_only
                    && lands_on_model
                    && process.support_type == SupportType::NormalAuto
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
                cells.push(SupportCell {
                    x,
                    y,
                    bot_z,
                    top_z,
                    interface_z: (top_z - iface_h).max(bot_z),
                });
            }
        }

        // 4. For Tree (Auto) / Tree (Organic), cluster overhang cells into clean branching trunks!
        let mut branches = Vec::new();
        if matches!(
            process.support_type,
            SupportType::TreeAuto | SupportType::TreeOrganic
        ) && !cells.is_empty()
        {
            let cluster_r = (process.tree_branch_diameter * 1.7).clamp(7.0, 18.0);
            let mut visited = vec![false; cells.len()];
            let base_r = (process.tree_branch_diameter * 0.5).clamp(1.6, 8.0);
            let tip_r = (process.tree_tip_diameter * 0.5).clamp(0.7, base_r);
            let max_angle_tan = process.tree_branch_angle.clamp(15.0, 65.0).to_radians().tan();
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
                let mut max_bot = seed.bot_z;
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
                        max_bot = max_bot.max(cells[j].bot_z);
                        count += 1;
                    }
                }

                let tip_x = sum_x / count as f32;
                let tip_y = sum_y / count as f32;

                let mut base_x = tip_x;
                let mut base_y = tip_y;
                let mut bot_z = max_bot;
                if process.support_type == SupportType::TreeOrganic
                    || (process.support_on_build_plate_only && max_bot > lh * 1.5)
                {
                    let dir_x = tip_x - model_cx;
                    let dir_y = tip_y - model_cy;
                    let d = (dir_x * dir_x + dir_y * dir_y).sqrt();
                    if d > 1e-3 {
                        let lean = (min_top * max_angle_tan * 0.35).min(14.0);
                        base_x = tip_x + (dir_x / d) * lean;
                        base_y = tip_y + (dir_y / d) * lean;
                        if process.support_on_build_plate_only {
                            bot_z = 0.0;
                        }
                    }
                }

                let raw_tip_r = tip_r + (count as f32).sqrt() * 0.45;
                // Decompiled from orca-slicer 0x2dab220 (TreeSupport::calc_branch_radius)
                // and 0x2dab280 (TreeSupport::calc_radius):
                // if cur_r > min_r { min_r + (cur_r - min_r) * factor } else { cur_r },
                // clamped to [min_branch_r, max_branch_r], floored by tip_r when walls > 0.
                let cluster_tip_r = tree_calc_branch_radius(
                    tip_r,
                    raw_tip_r,
                    0.85,
                    0.6,
                    base_r * 1.15,
                    tip_r,
                    1,
                );
                branches.push(TreeBranch {
                    base_x,
                    base_y,
                    tip_x,
                    tip_y,
                    bot_z,
                    top_z: min_top,
                    interface_z: (min_top - iface_h).max(bot_z),
                    base_r: base_r.max(cluster_tip_r),
                    tip_r: cluster_tip_r,
                });
            }
        }

        Self {
            cell_size,
            cells,
            branches,
            has_overhangs: true,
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
