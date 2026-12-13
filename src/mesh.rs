use std::collections::HashMap;
use std::f32::consts::PI;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Errors that can occur when loading or validating 3D meshes.
#[derive(Debug, Error)]
pub enum MeshError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unsupported file format '{0}' (supported: .stl, .obj, .3mf)")]
    UnsupportedFormat(String),
    #[error("Invalid or truncated STL data: {0}")]
    InvalidStl(String),
    #[error("Invalid OBJ data: {0}")]
    InvalidObj(String),
    #[error("Invalid 3MF archive: {0}")]
    Invalid3mf(String),
    #[error("Mesh contains no valid triangles")]
    EmptyMesh,
}

/// 3D vector with single-precision floating point coordinates (millimeters).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-7 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 0.0, 1.0)
        }
    }

    #[inline]
    pub fn min(self, o: Self) -> Self {
        Self::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    #[inline]
    pub fn max(self, o: Self) -> Self {
        Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
}

/// A single 3D triangle with precomputed unit normal.
#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub v0: Vec3,
    pub v1: Vec3,
    pub v2: Vec3,
    pub normal: Vec3,
}

impl Triangle {
    pub fn new(v0: Vec3, v1: Vec3, v2: Vec3) -> Self {
        let e1 = v1.sub(v0);
        let e2 = v2.sub(v0);
        let normal = e1.cross(e2).normalized();
        Self { v0, v1, v2, normal }
    }

    pub fn area(&self) -> f32 {
        let e1 = self.v1.sub(self.v0);
        let e2 = self.v2.sub(self.v0);
        0.5 * e1.cross(e2).length()
    }

    pub fn centroid(&self) -> Vec3 {
        Vec3::new(
            (self.v0.x + self.v1.x + self.v2.x) / 3.0,
            (self.v0.y + self.v1.y + self.v2.y) / 3.0,
            (self.v0.z + self.v1.z + self.v2.z) / 3.0,
        )
    }

    pub fn is_overhang(&self, threshold_deg: f32) -> bool {
        // OrcaSlicer convention: `threshold_deg` is measured from horizontal
        // (0 deg = horizontal ceiling where normal.z == -1.0; 30 deg = 60 deg from vertical).
        // A surface is an overhang when angle_from_horizontal < threshold_deg,
        // i.e. -normal.z > cos(threshold_deg).
        if self.normal.z >= -0.05 {
            return false;
        }
        let z_min = self.v0.z.min(self.v1.z).min(self.v2.z);
        if z_min <= 0.15 {
            return false; // Resting on the build plate
        }
        let cos_thresh = threshold_deg.clamp(5.0, 85.0).to_radians().cos();
        -self.normal.z > cos_thresh
    }
}

/// Axis-aligned bounding box in millimeters.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn empty() -> Self {
        Self {
            min: Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
            max: Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
        }
    }

    pub fn expand(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    pub fn size(&self) -> Vec3 {
        if !self.min.is_finite() || !self.max.is_finite() {
            return Vec3::ZERO;
        }
        self.max.sub(self.min)
    }

    pub fn center(&self) -> Vec3 {
        if !self.min.is_finite() || !self.max.is_finite() {
            return Vec3::ZERO;
        }
        self.min.add(self.max).scale(0.5)
    }
}

/// Safety and manifold diagnostic report for a 3D mesh.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct MeshSafetyReport {
    pub triangle_count: usize,
    pub volume_cm3: f32,
    pub surface_area_cm2: f32,
    pub non_manifold_edges: usize,
    pub open_boundary_edges: usize,
    pub degenerate_triangles: usize,
    pub overhang_triangles: usize,
    pub is_watertight: bool,
    pub fits_build_plate: bool,
}

/// Raw triangle mesh centered in local coordinates (origin at X/Y center, Z bottom = 0).
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Mesh {
    pub triangles: Vec<Triangle>,
    pub bounds: Bounds,
}

impl Mesh {
    pub fn from_triangles(mut triangles: Vec<Triangle>) -> Result<Self, MeshError> {
        triangles.retain(|t| {
            t.v0.is_finite() && t.v1.is_finite() && t.v2.is_finite() && t.area() > 1e-12
        });
        if triangles.is_empty() {
            return Err(MeshError::EmptyMesh);
        }

        let mut bounds = Bounds::empty();
        for t in &triangles {
            bounds.expand(t.v0);
            bounds.expand(t.v1);
            bounds.expand(t.v2);
        }

        // Normalize local coordinates: X/Y centered at 0, Z min at 0.
        let center = bounds.center();
        let offset = Vec3::new(center.x, center.y, bounds.min.z);
        let mut new_bounds = Bounds::empty();
        for t in &mut triangles {
            t.v0 = t.v0.sub(offset);
            t.v1 = t.v1.sub(offset);
            t.v2 = t.v2.sub(offset);
            new_bounds.expand(t.v0);
            new_bounds.expand(t.v1);
            new_bounds.expand(t.v2);
        }

        Ok(Self {
            triangles,
            bounds: new_bounds,
        })
    }

    /// Flip winding order if total signed volume is negative (inverted normals).
    pub fn fix_winding(&mut self) -> bool {
        let vol = self.signed_volume_mm3();
        if vol < -1e-3 {
            for t in &mut self.triangles {
                std::mem::swap(&mut t.v1, &mut t.v2);
                t.normal = t.normal.scale(-1.0);
            }
            true
        } else {
            false
        }
    }

    pub fn signed_volume_mm3(&self) -> f32 {
        let mut vol6 = 0.0_f64;
        for t in &self.triangles {
            let v0 = [t.v0.x as f64, t.v0.y as f64, t.v0.z as f64];
            let v1 = [t.v1.x as f64, t.v1.y as f64, t.v1.z as f64];
            let v2 = [t.v2.x as f64, t.v2.y as f64, t.v2.z as f64];
            let cross = [
                v1[1] * v2[2] - v1[2] * v2[1],
                v1[2] * v2[0] - v1[0] * v2[2],
                v1[0] * v2[1] - v1[1] * v2[0],
            ];
            vol6 += v0[0] * cross[0] + v0[1] * cross[1] + v0[2] * cross[2];
        }
        (vol6 / 6.0) as f32
    }
}

/// Object transform on the build plate (millimeters and degrees).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec3,
    pub rotation_deg: Vec3,
    pub scale: Vec3,
    pub uniform_scale: bool,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation_deg: Vec3::ZERO,
            scale: Vec3::new(1.0, 1.0, 1.0),
            uniform_scale: true,
        }
    }
}

impl Transform {
    /// Precompute sin/cos once so transforming large STLs (30k-500k tris) is blazingly fast.
    pub fn to_fast(&self) -> FastTransform {
        let (rx, ry, rz) = (
            self.rotation_deg.x.to_radians(),
            self.rotation_deg.y.to_radians(),
            self.rotation_deg.z.to_radians(),
        );
        let (cx, s_x) = (rx.cos(), rx.sin());
        let (cy, s_y) = (ry.cos(), ry.sin());
        let (cz, s_z) = (rz.cos(), rz.sin());
        FastTransform {
            scale: Vec3::new(
                self.scale.x.max(0.01),
                self.scale.y.max(0.01),
                self.scale.z.max(0.01),
            ),
            pos: self.position,
            cx,
            s_x,
            cy,
            s_y,
            cz,
            s_z,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FastTransform {
    scale: Vec3,
    pos: Vec3,
    cx: f32,
    s_x: f32,
    cy: f32,
    s_y: f32,
    cz: f32,
    s_z: f32,
}

impl FastTransform {
    #[inline]
    pub fn apply_point(&self, p: Vec3) -> Vec3 {
        let sx = p.x * self.scale.x;
        let sy = p.y * self.scale.y;
        let sz = p.z * self.scale.z;

        let y1 = sy * self.cx - sz * self.s_x;
        let z1 = sy * self.s_x + sz * self.cx;
        let x1 = sx;

        let x2 = x1 * self.cy + z1 * self.s_y;
        let z2 = -x1 * self.s_y + z1 * self.cy;
        let y2 = y1;

        let x3 = x2 * self.cz - y2 * self.s_z;
        let y3 = x2 * self.s_z + y2 * self.cz;
        let z3 = z2;

        Vec3::new(x3 + self.pos.x, y3 + self.pos.y, z3 + self.pos.z)
    }
}

/// An object placed on a build plate.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SceneObject {
    pub id: usize,
    pub name: String,
    pub mesh: Mesh,
    pub transform: Transform,
    pub visible: bool,
    pub color: [u8; 3],
    pub filament_slot: usize,
}

impl SceneObject {
    pub fn world_triangles(&self) -> Vec<Triangle> {
        let ft = self.transform.to_fast();
        let mut tris = Vec::with_capacity(self.mesh.triangles.len());
        let mut min_z = f32::INFINITY;
        for t in &self.mesh.triangles {
            let v0 = ft.apply_point(t.v0);
            let v1 = ft.apply_point(t.v1);
            let v2 = ft.apply_point(t.v2);
            min_z = min_z.min(v0.z).min(v1.z).min(v2.z);
            tris.push(Triangle::new(v0, v1, v2));
        }
        // Automatically drop object to build plate Z = position.z when rotated
        let drop = min_z - self.transform.position.z.max(0.0);
        if drop.abs() > 1e-4 && min_z.is_finite() {
            for t in &mut tris {
                t.v0.z -= drop;
                t.v1.z -= drop;
                t.v2.z -= drop;
            }
        }
        tris
    }

    pub fn world_bounds(&self) -> Bounds {
        let mut b = Bounds::empty();
        for t in self.world_triangles() {
            b.expand(t.v0);
            b.expand(t.v1);
            b.expand(t.v2);
        }
        b
    }

    /// Evaluates canonical face-down orientations using physical printability heuristics:
    /// 1. Flat bed contact area (first-layer adhesion)
    /// 2. Base footprint & center-of-mass stability (prevents balancing on a narrow tip/edge)
    /// 3. Height-weighted overhang area (minimizes support volume)
    /// 4. Low center of gravity & plate-bounds fit
    /// Drops the object cleanly onto Z = 0 and clamps it inside the build plate.
    pub fn auto_orient_and_fit(
        &mut self,
        plate_size: Vec3,
        overhang_threshold_deg: f32,
    ) -> (Vec3, f32, f32) {
        let candidates = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(180.0, 0.0, 0.0),
            Vec3::new(90.0, 0.0, 0.0),
            Vec3::new(-90.0, 0.0, 0.0),
            Vec3::new(0.0, 90.0, 0.0),
            Vec3::new(0.0, -90.0, 0.0),
        ];

        let overhang_cos = -(overhang_threshold_deg.clamp(1.0, 89.0).to_radians().cos());
        let step = (self.mesh.triangles.len() / 12_000).max(1);
        let cur_rot = self.transform.rotation_deg;

        let mut best_rot = cur_rot;
        let mut best_score = f32::NEG_INFINITY;
        let mut best_contact = 0.0_f32;
        let mut best_overhang = 0.0_f32;

        for rot in candidates {
            let trial_tf = Transform {
                position: Vec3::ZERO,
                rotation_deg: rot,
                scale: self.transform.scale,
                uniform_scale: self.transform.uniform_scale,
            };
            let ft = trial_tf.to_fast();

            let mut min_z = f32::INFINITY;
            let mut max_z = f32::NEG_INFINITY;
            let mut min_x = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_y = f32::NEG_INFINITY;

            for t in self.mesh.triangles.iter().step_by(step) {
                let v0 = ft.apply_point(t.v0);
                let v1 = ft.apply_point(t.v1);
                let v2 = ft.apply_point(t.v2);
                min_z = min_z.min(v0.z).min(v1.z).min(v2.z);
                max_z = max_z.max(v0.z).max(v1.z).max(v2.z);
                min_x = min_x.min(v0.x).min(v1.x).min(v2.x);
                max_x = max_x.max(v0.x).max(v1.x).max(v2.x);
                min_y = min_y.min(v0.y).min(v1.y).min(v2.y);
                max_y = max_y.max(v0.y).max(v1.y).max(v2.y);
            }
            if !min_z.is_finite() {
                continue;
            }

            let mut contact_area = 0.0_f32;
            let mut overhang_area = 0.0_f32;
            let mut weighted_overhang = 0.0_f32;
            let mut total_area = 0.0_f32;
            let mut com_x = 0.0_f32;
            let mut com_y = 0.0_f32;
            let mut com_z = 0.0_f32;

            let mut base_min_x = f32::INFINITY;
            let mut base_max_x = f32::NEG_INFINITY;
            let mut base_min_y = f32::INFINITY;
            let mut base_max_y = f32::NEG_INFINITY;

            for t in self.mesh.triangles.iter().step_by(step) {
                let v0 = ft.apply_point(t.v0);
                let v1 = ft.apply_point(t.v1);
                let v2 = ft.apply_point(t.v2);
                let cross = v1.sub(v0).cross(v2.sub(v0));
                let area = cross.length() * 0.5 * step as f32;
                if area <= 1e-6 {
                    continue;
                }
                let cx = (v0.x + v1.x + v2.x) * (1.0 / 3.0);
                let cy = (v0.y + v1.y + v2.y) * (1.0 / 3.0);
                let cz = (v0.z + v1.z + v2.z) * (1.0 / 3.0);
                total_area += area;
                com_x += cx * area;
                com_y += cy * area;
                com_z += cz * area;

                let n = cross.normalized();
                let tri_min_z = v0.z.min(v1.z).min(v2.z);
                let tri_max_z = v0.z.max(v1.z).max(v2.z);

                // Track all vertices resting on the build plate for base-footprint stability
                for v in [v0, v1, v2] {
                    if v.z <= min_z + 0.5 {
                        base_min_x = base_min_x.min(v.x);
                        base_max_x = base_max_x.max(v.x);
                        base_min_y = base_min_y.min(v.y);
                        base_max_y = base_max_y.max(v.y);
                    }
                }

                if n.z < -0.94 && tri_max_z <= min_z + 0.45 {
                    contact_area += area;
                } else if n.z < overhang_cos && tri_min_z > min_z + 0.45 {
                    overhang_area += area;
                    let height_above_bed = (cz - min_z).max(0.0);
                    weighted_overhang += area * (1.0 + 0.025 * height_above_bed);
                }
            }

            if total_area > 1e-4 {
                com_x /= total_area;
                com_y /= total_area;
                com_z /= total_area;
            }

            let height = (max_z - min_z).max(0.1);
            let width = (max_x - min_x).max(0.1);
            let depth = (max_y - min_y).max(0.1);
            let bbox_xy_area = (width * depth).max(1.0);

            let base_w = if base_min_x.is_finite() {
                (base_max_x - base_min_x).max(0.0)
            } else {
                0.0
            };
            let base_d = if base_min_y.is_finite() {
                (base_max_y - base_min_y).max(0.0)
            } else {
                0.0
            };
            let base_span = base_w.min(base_d);
            let base_footprint_area = base_w * base_d;
            let com_h = (com_z - min_z).max(0.1);

            // Severe penalty if the part balances on a tiny tip/edge or if CoM overhangs the base!
            let mut stability_penalty = 0.0_f32;
            if contact_area < 25.0 && base_footprint_area < bbox_xy_area * 0.12 {
                stability_penalty += 8_000.0;
            }
            if base_min_x.is_finite()
                && (com_x < base_min_x - 2.0
                    || com_x > base_max_x + 2.0
                    || com_y < base_min_y - 2.0
                    || com_y > base_max_y + 2.0)
            {
                stability_penalty += 4_500.0;
            }
            // Tip-over slenderness penalty (tall & skinny base)
            let slenderness = com_h / base_span.max(1.0);
            if slenderness > 1.8 {
                stability_penalty += (slenderness - 1.8) * 650.0;
            }

            let fit_penalty = if width > plate_size.x
                || depth > plate_size.y
                || height > plate_size.z
            {
                50_000.0
            } else {
                0.0
            };

            // Small hysteresis bonus for keeping current orientation when scores are nearly tied
            let is_current = (rot.x - cur_rot.x).abs() < 1.0
                && (rot.y - cur_rot.y).abs() < 1.0
                && (rot.z - cur_rot.z).abs() < 1.0;
            let current_bonus = if is_current { 40.0 } else { 0.0 };

            let score = contact_area * 4.2
                + (base_footprint_area / bbox_xy_area).clamp(0.0, 1.0) * 600.0
                - weighted_overhang * 2.2
                - com_h * 4.0
                - stability_penalty
                - fit_penalty
                + current_bonus;

            if score > best_score {
                best_score = score;
                best_rot = rot;
                best_contact = contact_area;
                best_overhang = overhang_area;
            }
        }

        // Apply best rotation, drop cleanly onto bed Z=0, and recenter/fit inside build plate
        self.transform.rotation_deg = best_rot;
        self.transform.position = Vec3::ZERO;
        let b = self.world_bounds();
        let center = b.center();
        self.transform.position.x = -center.x;
        self.transform.position.y = -center.y;
        self.transform.position.z = 0.0;

        // Clamp within build plate bounds if needed
        let b2 = self.world_bounds();
        let half_x = plate_size.x * 0.5 - 2.0;
        let half_y = plate_size.y * 0.5 - 2.0;
        if b2.min.x < -half_x {
            self.transform.position.x += -half_x - b2.min.x;
        } else if b2.max.x > half_x {
            self.transform.position.x -= b2.max.x - half_x;
        }
        if b2.min.y < -half_y {
            self.transform.position.y += -half_y - b2.min.y;
        } else if b2.max.y > half_y {
            self.transform.position.y -= b2.max.y - half_y;
        }

        (best_rot, best_contact, best_overhang)
    }

    pub fn analyze_safety(
        &self,
        plate_size: Vec3,
        overhang_threshold_deg: f32,
    ) -> MeshSafetyReport {
        let tris = self.world_triangles();
        let mut bounds = Bounds::empty();
        let mut area = 0.0_f32;
        let mut vol6 = 0.0_f64;
        let mut degenerate = 0usize;
        let mut overhangs = 0usize;
        let mut edge_counts: HashMap<([i32; 3], [i32; 3]), usize> = HashMap::new();

        let quant = |v: Vec3| -> [i32; 3] {
            [
                (v.x * 100.0).round() as i32,
                (v.y * 100.0).round() as i32,
                (v.z * 100.0).round() as i32,
            ]
        };

        for t in &tris {
            bounds.expand(t.v0);
            bounds.expand(t.v1);
            bounds.expand(t.v2);
            let a = t.area();
            if a < 1e-5 {
                degenerate += 1;
            }
            area += a;
            if t.is_overhang(overhang_threshold_deg) {
                overhangs += 1;
            }
            let v0 = [t.v0.x as f64, t.v0.y as f64, t.v0.z as f64];
            let v1 = [t.v1.x as f64, t.v1.y as f64, t.v1.z as f64];
            let v2 = [t.v2.x as f64, t.v2.y as f64, t.v2.z as f64];
            let cross = [
                v1[1] * v2[2] - v1[2] * v2[1],
                v1[2] * v2[0] - v1[0] * v2[2],
                v1[0] * v2[1] - v1[1] * v2[0],
            ];
            vol6 += v0[0] * cross[0] + v0[1] * cross[1] + v0[2] * cross[2];

            // Skip full edge hash map for gigantic meshes > 60k tris to keep UI 60fps
            if tris.len() <= 60_000 {
                let q = [quant(t.v0), quant(t.v1), quant(t.v2)];
                for &(i, j) in &[(0, 1), (1, 2), (2, 0)] {
                    let key = if q[i] <= q[j] {
                        (q[i], q[j])
                    } else {
                        (q[j], q[i])
                    };
                    *edge_counts.entry(key).or_insert(0) += 1;
                }
            }
        }

        let mut open_edges = 0usize;
        let mut non_manifold = 0usize;
        for &count in edge_counts.values() {
            if count == 1 {
                open_edges += 1;
            } else if count > 2 {
                non_manifold += 1;
            }
        }

        let half_x = plate_size.x * 0.5;
        let half_y = plate_size.y * 0.5;
        let fits = bounds.min.x >= -half_x - 0.1
            && bounds.max.x <= half_x + 0.1
            && bounds.min.y >= -half_y - 0.1
            && bounds.max.y <= half_y + 0.1
            && bounds.min.z >= -0.1
            && bounds.max.z <= plate_size.z + 0.1;

        MeshSafetyReport {
            triangle_count: tris.len(),
            volume_cm3: (vol6.abs() / 6000.0) as f32,
            surface_area_cm2: area / 100.0,
            non_manifold_edges: non_manifold,
            open_boundary_edges: open_edges,
            degenerate_triangles: degenerate,
            overhang_triangles: overhangs,
            is_watertight: open_edges == 0 && non_manifold == 0,
            fits_build_plate: fits,
        }
    }
}

/// Safely load an STL, OBJ, or 3MF mesh from disk.
pub fn load_mesh_file(path: &Path) -> Result<Mesh, MeshError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "stl" => load_stl(path),
        "obj" => load_obj(path),
        "3mf" => load_3mf(path),
        other => Err(MeshError::UnsupportedFormat(other.to_string())),
    }
}

fn load_stl(path: &Path) -> Result<Mesh, MeshError> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    load_stl_bytes(&bytes)
}

fn load_stl_bytes(bytes: &[u8]) -> Result<Mesh, MeshError> {
    if bytes.len() < 84 {
        return parse_ascii_stl(bytes);
    }

    // Check binary STL header size consistency first (safer than trusting "solid" prefix,
    // and tolerates up to 16 bytes of trailing padding emitted by some CAD exporters).
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    if let Some(expected_len) = 84usize.checked_add(count.saturating_mul(50)) {
        if count > 0 && bytes.len() >= expected_len && bytes.len() <= expected_len + 16 {
            return parse_binary_stl(bytes, count);
        }
    }

    // Otherwise try ASCII, falling back to binary if ASCII finds nothing
    if let Ok(mesh) = parse_ascii_stl(bytes) {
        return Ok(mesh);
    }
    if count > 0 && bytes.len() >= 84 + count.saturating_mul(50) {
        return parse_binary_stl(bytes, count);
    }
    Err(MeshError::InvalidStl(
        "Unrecognized or corrupted STL file".to_string(),
    ))
}

fn parse_binary_stl(bytes: &[u8], count: usize) -> Result<Mesh, MeshError> {
    const MAX_TRIANGLES: usize = 5_000_000;
    if count > MAX_TRIANGLES {
        return Err(MeshError::InvalidStl(format!(
            "Triangle count {count} exceeds safety limit ({MAX_TRIANGLES})"
        )));
    }
    let mut tris = Vec::with_capacity(count);
    let mut cursor = 84usize;
    let read_f32 = |slice: &[u8], off: usize| -> f32 {
        f32::from_le_bytes([
            slice[off],
            slice[off + 1],
            slice[off + 2],
            slice[off + 3],
        ])
    };
    for _ in 0..count {
        if cursor + 50 > bytes.len() {
            break;
        }
        let chunk = &bytes[cursor..cursor + 50];
        let v0 = Vec3::new(
            read_f32(chunk, 12),
            read_f32(chunk, 16),
            read_f32(chunk, 20),
        );
        let v1 = Vec3::new(
            read_f32(chunk, 24),
            read_f32(chunk, 28),
            read_f32(chunk, 32),
        );
        let v2 = Vec3::new(
            read_f32(chunk, 36),
            read_f32(chunk, 40),
            read_f32(chunk, 44),
        );
        tris.push(Triangle::new(v0, v1, v2));
        cursor += 50;
    }
    Mesh::from_triangles(tris)
}

fn parse_ascii_stl(bytes: &[u8]) -> Result<Mesh, MeshError> {
    let text = String::from_utf8_lossy(bytes);
    let mut tris = Vec::new();
    let mut verts: Vec<Vec3> = Vec::with_capacity(3);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("vertex") {
            let mut parts = rest.split_whitespace();
            if let (Some(x), Some(y), Some(z)) = (parts.next(), parts.next(), parts.next()) {
                if let (Ok(x), Ok(y), Ok(z)) = (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>())
                {
                    verts.push(Vec3::new(x, y, z));
                    if verts.len() == 3 {
                        tris.push(Triangle::new(verts[0], verts[1], verts[2]));
                        verts.clear();
                    }
                }
            }
        }
    }
    Mesh::from_triangles(tris)
}

fn load_obj(path: &Path) -> Result<Mesh, MeshError> {
    let text = std::fs::read_to_string(path)?;
    let mut verts: Vec<Vec3> = Vec::new();
    let mut tris: Vec<Triangle> = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("v ") {
            let mut it = rest.split_whitespace();
            if let (Some(x), Some(y), Some(z)) = (it.next(), it.next(), it.next()) {
                if let (Ok(x), Ok(y), Ok(z)) = (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>())
                {
                    verts.push(Vec3::new(x, y, z));
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("f ") {
            let mut face_idx: Vec<usize> = Vec::new();
            for token in rest.split_whitespace() {
                let first = token.split('/').next().unwrap_or("");
                if let Ok(raw) = first.parse::<isize>() {
                    let idx = if raw > 0 {
                        (raw - 1) as usize
                    } else if raw < 0 {
                        verts.len().saturating_sub((-raw) as usize)
                    } else {
                        continue;
                    };
                    if idx < verts.len() {
                        face_idx.push(idx);
                    }
                }
            }
            if face_idx.len() >= 3 {
                for i in 1..(face_idx.len() - 1) {
                    tris.push(Triangle::new(
                        verts[face_idx[0]],
                        verts[face_idx[i]],
                        verts[face_idx[i + 1]],
                    ));
                }
            }
        }
    }
    if tris.is_empty() {
        return Err(MeshError::InvalidObj("No faces found in OBJ".to_string()));
    }
    Mesh::from_triangles(tris)
}

fn load_3mf(path: &Path) -> Result<Mesh, MeshError> {
    let file = File::open(path)?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|e| MeshError::Invalid3mf(e.to_string()))?;

    let mut xml_contents = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
        let name = entry
            .name()
            .map_err(|e| MeshError::Invalid3mf(e.to_string()))?
            .to_ascii_lowercase();
        if name.ends_with(".model") {
            let mut content = String::new();
            entry.read_to_string(&mut content)?;
            xml_contents.push(content);
        }
    }

    if xml_contents.is_empty() {
        return Err(MeshError::Invalid3mf(
            "No .model XML entry found inside 3MF archive".to_string(),
        ));
    }

    let mut all_tris: Vec<Triangle> = Vec::new();
    for xml in &xml_contents {
        let mut reader = Reader::from_str(xml);
        let mut verts: Vec<Vec3> = Vec::new();
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                    let tag = e.local_name();
                    if tag.as_ref() == "mesh" {
                        verts.clear();
                    } else if tag.as_ref() == "vertex" {
                        let (mut x, mut y, mut z) = (0.0_f32, 0.0_f32, 0.0_f32);
                        for attr in e.attributes().flatten() {
                            let val = attr.value.as_ref();
                            match attr.key.as_ref() {
                                "x" => x = val.parse().unwrap_or(0.0),
                                "y" => y = val.parse().unwrap_or(0.0),
                                "z" => z = val.parse().unwrap_or(0.0),
                                _ => {}
                            }
                        }
                        verts.push(Vec3::new(x, y, z));
                    } else if tag.as_ref() == "triangle" {
                        let (mut v1, mut v2, mut v3) = (0usize, 0usize, 0usize);
                        for attr in e.attributes().flatten() {
                            let val = attr.value.as_ref();
                            match attr.key.as_ref() {
                                "v1" => v1 = val.parse().unwrap_or(0),
                                "v2" => v2 = val.parse().unwrap_or(0),
                                "v3" => v3 = val.parse().unwrap_or(0),
                                _ => {}
                            }
                        }
                        if v1 < verts.len() && v2 < verts.len() && v3 < verts.len() {
                            all_tris.push(Triangle::new(verts[v1], verts[v2], verts[v3]));
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(MeshError::Invalid3mf(e.to_string())),
                _ => {}
            }
            buf.clear();
        }
    }

    Mesh::from_triangles(all_tris)
}

/// A full 3MF project bundle (multiple separated scene objects + optional FerriSlicer project metadata).
#[derive(Debug, Clone)]
pub struct Project3mf {
    pub objects: Vec<SceneObject>,
    pub metadata_ini: Option<String>,
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Save a complete FerriSlicer project as a standards-compliant `.3mf` archive containing
/// `3D/3dmodel.model` (readable by OrcaSlicer, PrusaSlicer, Blender, etc.) and
/// `Metadata/ferrislicer_project.ini` (preserving active printer, filament, process & transforms).
pub fn save_project_3mf(
    path: &Path,
    objects: &[SceneObject],
    metadata_ini: &str,
) -> Result<(), MeshError> {
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(BufWriter::new(file));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // 1. [Content_Types].xml
    zip.start_file("[Content_Types].xml", opts)
        .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
  <Default Extension="ini" ContentType="text/plain"/>
</Types>
"#,
    )?;

    // 2. _rels/.rels
    zip.start_file("_rels/.rels", opts)
        .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#,
    )?;

    // 3. 3D/3dmodel.model (each SceneObject as its own <object> + <build><item>)
    zip.start_file("3D/3dmodel.model", opts)
        .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <metadata name="Application">FerriSlicer 0.0.1</metadata>
  <resources>
"#,
    )?;

    for (idx, obj) in objects.iter().enumerate() {
        let obj_id = idx + 1;
        let escaped_name = xml_escape(&obj.name);
        writeln!(
            zip,
            "    <object id=\"{obj_id}\" name=\"{escaped_name}\" type=\"model\">\n      <mesh>\n        <vertices>"
        )?;
        // Deduplicate vertices per object for compact 3MF size
        let mut vert_map: HashMap<(i32, i32, i32), usize> =
            HashMap::with_capacity(obj.mesh.triangles.len());
        let mut verts: Vec<Vec3> = Vec::with_capacity(obj.mesh.triangles.len());
        let mut tri_indices: Vec<(usize, usize, usize)> =
            Vec::with_capacity(obj.mesh.triangles.len());
        let mut intern = |v: Vec3| -> usize {
            let key = (
                (v.x * 1000.0).round() as i32,
                (v.y * 1000.0).round() as i32,
                (v.z * 1000.0).round() as i32,
            );
            if let Some(&id) = vert_map.get(&key) {
                id
            } else {
                let id = verts.len();
                verts.push(v);
                vert_map.insert(key, id);
                id
            }
        };
        for t in &obj.mesh.triangles {
            let i0 = intern(t.v0);
            let i1 = intern(t.v1);
            let i2 = intern(t.v2);
            tri_indices.push((i0, i1, i2));
        }
        for v in &verts {
            writeln!(
                zip,
                "          <vertex x=\"{:.4}\" y=\"{:.4}\" z=\"{:.4}\"/>",
                v.x, v.y, v.z
            )?;
        }
        zip.write_all(b"        </vertices>\n        <triangles>\n")?;
        for (i0, i1, i2) in tri_indices {
            writeln!(
                zip,
                "          <triangle v1=\"{i0}\" v2=\"{i1}\" v3=\"{i2}\"/>"
            )?;
        }
        zip.write_all(b"        </triangles>\n      </mesh>\n    </object>\n")?;
    }

    zip.write_all(b"  </resources>\n  <build>\n")?;
    for (idx, obj) in objects.iter().enumerate() {
        let obj_id = idx + 1;
        let p = obj.transform.position;
        let s = obj.transform.scale;
        // Standard 3MF 3x4 affine transform matrix (row-major 12 floats)
        writeln!(
            zip,
            "    <item objectid=\"{obj_id}\" transform=\"{:.4} 0 0 0 {:.4} 0 0 0 {:.4} {:.4} {:.4} {:.4}\"/>",
            s.x, s.y, s.z, p.x, p.y, p.z
        )?;
    }
    zip.write_all(b"  </build>\n</model>\n")?;

    // 4. Metadata/ferrislicer_project.ini (project settings + per-object transforms/colors)
    zip.start_file("Metadata/ferrislicer_project.ini", opts)
        .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
    zip.write_all(metadata_ini.as_bytes())?;

    zip.finish()
        .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
    Ok(())
}

/// Load a `.3mf` file as a full project: extracts each `<object>` separately AND reads
/// `Metadata/ferrislicer_project.ini` if present.
pub fn load_project_3mf(path: &Path) -> Result<Project3mf, MeshError> {
    let file = File::open(path)?;
    let mut archive =
        ZipArchive::new(BufReader::new(file)).map_err(|e| MeshError::Invalid3mf(e.to_string()))?;

    let mut xml_contents = Vec::new();
    let mut metadata_ini: Option<String> = None;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| MeshError::Invalid3mf(e.to_string()))?;
        let name = entry
            .name()
            .map_err(|e| MeshError::Invalid3mf(e.to_string()))?
            .to_string();
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".model") {
            let mut content = String::new();
            entry.read_to_string(&mut content)?;
            xml_contents.push(content);
        } else if lower.ends_with("ferrislicer_project.ini") {
            let mut content = String::new();
            entry.read_to_string(&mut content)?;
            metadata_ini = Some(content);
        }
    }

    if xml_contents.is_empty() {
        return Err(MeshError::Invalid3mf(
            "No .model XML entry found inside 3MF archive".to_string(),
        ));
    }

    let fallback_stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Model")
        .to_string();

    let mut objects = Vec::new();
    let mut next_id = 1usize;

    for xml in &xml_contents {
        let mut reader = Reader::from_str(xml);
        let mut verts: Vec<Vec3> = Vec::new();
        let mut obj_tris: Vec<Triangle> = Vec::new();
        let mut cur_name: Option<String> = None;
        let mut in_mesh = false;
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) => {
                    let tag = e.local_name();
                    match tag.as_ref() {
                        "object" => {
                            cur_name = None;
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == "name" {
                                    cur_name = Some(attr.value.to_string());
                                }
                            }
                        }
                        "mesh" => {
                            in_mesh = true;
                            verts.clear();
                            obj_tris.clear();
                        }
                        "vertex" if in_mesh => {
                            let (mut x, mut y, mut z) = (0.0_f32, 0.0_f32, 0.0_f32);
                            for attr in e.attributes().flatten() {
                                let val = attr.value.as_ref();
                                match attr.key.as_ref() {
                                    "x" => x = val.parse().unwrap_or(0.0),
                                    "y" => y = val.parse().unwrap_or(0.0),
                                    "z" => z = val.parse().unwrap_or(0.0),
                                    _ => {}
                                }
                            }
                            verts.push(Vec3::new(x, y, z));
                        }
                        "triangle" if in_mesh => {
                            let (mut v1, mut v2, mut v3) = (0usize, 0usize, 0usize);
                            for attr in e.attributes().flatten() {
                                let val = attr.value.as_ref();
                                match attr.key.as_ref() {
                                    "v1" => v1 = val.parse().unwrap_or(0),
                                    "v2" => v2 = val.parse().unwrap_or(0),
                                    "v3" => v3 = val.parse().unwrap_or(0),
                                    _ => {}
                                }
                            }
                            if v1 < verts.len() && v2 < verts.len() && v3 < verts.len() {
                                obj_tris.push(Triangle::new(verts[v1], verts[v2], verts[v3]));
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::Empty(ref e)) => {
                    let tag = e.local_name();
                    if in_mesh && tag.as_ref() == "vertex" {
                        let (mut x, mut y, mut z) = (0.0_f32, 0.0_f32, 0.0_f32);
                        for attr in e.attributes().flatten() {
                            let val = attr.value.as_ref();
                            match attr.key.as_ref() {
                                "x" => x = val.parse().unwrap_or(0.0),
                                "y" => y = val.parse().unwrap_or(0.0),
                                "z" => z = val.parse().unwrap_or(0.0),
                                _ => {}
                            }
                        }
                        verts.push(Vec3::new(x, y, z));
                    } else if in_mesh && tag.as_ref() == "triangle" {
                        let (mut v1, mut v2, mut v3) = (0usize, 0usize, 0usize);
                        for attr in e.attributes().flatten() {
                            let val = attr.value.as_ref();
                            match attr.key.as_ref() {
                                "v1" => v1 = val.parse().unwrap_or(0),
                                "v2" => v2 = val.parse().unwrap_or(0),
                                "v3" => v3 = val.parse().unwrap_or(0),
                                _ => {}
                            }
                        }
                        if v1 < verts.len() && v2 < verts.len() && v3 < verts.len() {
                            obj_tris.push(Triangle::new(verts[v1], verts[v2], verts[v3]));
                        }
                    }
                }
                Ok(Event::End(ref e)) => {
                    if e.local_name().as_ref() == "mesh" && in_mesh {
                        in_mesh = false;
                        if !obj_tris.is_empty() {
                            if let Ok(mut mesh) = Mesh::from_triangles(std::mem::take(&mut obj_tris)) {
                                mesh.fix_winding();
                                let name = cur_name
                                    .clone()
                                    .unwrap_or_else(|| format!("{fallback_stem}_{next_id}"));
                                objects.push(SceneObject {
                                    id: next_id,
                                    name,
                                    mesh,
                                    transform: Transform::default(),
                                    visible: true,
                                    color: [79, 156, 249],
                                    filament_slot: 0,
                                });
                                next_id += 1;
                            }
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(MeshError::Invalid3mf(e.to_string())),
                _ => {}
            }
            buf.clear();
        }
    }

    if objects.is_empty() {
        return Err(MeshError::EmptyMesh);
    }

    Ok(Project3mf {
        objects,
        metadata_ini,
    })
}

// =============================================================================
// Procedural CAD-Style Models & Calibration Test Geometry
// =============================================================================

fn push_quad_subdivided(tris: &mut Vec<Triangle>, a: Vec3, b: Vec3, c: Vec3, d: Vec3, divs: usize) {
    let n = divs.max(1);
    let lerp = |u: Vec3, v: Vec3, t: f32| u.add(v.sub(u).scale(t));
    for i in 0..n {
        let u0 = i as f32 / n as f32;
        let u1 = (i + 1) as f32 / n as f32;
        for j in 0..n {
            let v0 = j as f32 / n as f32;
            let v1 = (j + 1) as f32 / n as f32;
            let p00 = lerp(lerp(a, b, u0), lerp(d, c, u0), v0);
            let p10 = lerp(lerp(a, b, u1), lerp(d, c, u1), v0);
            let p11 = lerp(lerp(a, b, u1), lerp(d, c, u1), v1);
            let p01 = lerp(lerp(a, b, u0), lerp(d, c, u0), v1);
            tris.push(Triangle::new(p00, p10, p11));
            tris.push(Triangle::new(p00, p11, p01));
        }
    }
}

fn push_box(tris: &mut Vec<Triangle>, min: Vec3, max: Vec3) {
    let p000 = Vec3::new(min.x, min.y, min.z);
    let p100 = Vec3::new(max.x, min.y, min.z);
    let p110 = Vec3::new(max.x, max.y, min.z);
    let p010 = Vec3::new(min.x, max.y, min.z);
    let p001 = Vec3::new(min.x, min.y, max.z);
    let p101 = Vec3::new(max.x, min.y, max.z);
    let p111 = Vec3::new(max.x, max.y, max.z);
    let p011 = Vec3::new(min.x, max.y, max.z);

    // Subdivide large box faces into 4x4 quads for clean painter depth-sorting around adjoining CAD features.
    let quads = [
        // Bottom (-Z)
        (p000, p010, p110, p100),
        // Top (+Z)
        (p001, p101, p111, p011),
        // Front (-Y)
        (p000, p100, p101, p001),
        // Back (+Y)
        (p010, p011, p111, p110),
        // Left (-X)
        (p000, p001, p011, p010),
        // Right (+X)
        (p100, p110, p111, p101),
    ];
    for (a, b, c, d) in quads {
        push_quad_subdivided(tris, a, b, c, d, 4);
    }
}

fn push_cylinder(
    tris: &mut Vec<Triangle>,
    center: Vec3,
    radius: f32,
    height: f32,
    segments: usize,
) {
    let z0 = center.z;
    let z1 = center.z + height;
    let bot_c = Vec3::new(center.x, center.y, z0);
    let top_c = Vec3::new(center.x, center.y, z1);

    for i in 0..segments {
        let a0 = (i as f32 / segments as f32) * 2.0 * PI;
        let a1 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;
        let b0 = Vec3::new(center.x + radius * a0.cos(), center.y + radius * a0.sin(), z0);
        let b1 = Vec3::new(center.x + radius * a1.cos(), center.y + radius * a1.sin(), z0);
        let t0 = Vec3::new(b0.x, b0.y, z1);
        let t1 = Vec3::new(b1.x, b1.y, z1);

        // Side quad
        tris.push(Triangle::new(b0, b1, t1));
        tris.push(Triangle::new(b0, t1, t0));
        // Top cap
        tris.push(Triangle::new(top_c, t0, t1));
        // Bottom cap
        tris.push(Triangle::new(bot_c, b1, b0));
    }
}

/// Build an extruded hollow ring (annulus / flanged boss) for realistic CAD parts.
fn push_hollow_cylinder(
    tris: &mut Vec<Triangle>,
    center: Vec3,
    outer_r: f32,
    inner_r: f32,
    height: f32,
    segments: usize,
) {
    let z0 = center.z;
    let z1 = center.z + height;
    for i in 0..segments {
        let a0 = (i as f32 / segments as f32) * 2.0 * PI;
        let a1 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;

        let ob0 = Vec3::new(center.x + outer_r * a0.cos(), center.y + outer_r * a0.sin(), z0);
        let ob1 = Vec3::new(center.x + outer_r * a1.cos(), center.y + outer_r * a1.sin(), z0);
        let ot0 = Vec3::new(ob0.x, ob0.y, z1);
        let ot1 = Vec3::new(ob1.x, ob1.y, z1);

        let ib0 = Vec3::new(center.x + inner_r * a0.cos(), center.y + inner_r * a0.sin(), z0);
        let ib1 = Vec3::new(center.x + inner_r * a1.cos(), center.y + inner_r * a1.sin(), z0);
        let it0 = Vec3::new(ib0.x, ib0.y, z1);
        let it1 = Vec3::new(ib1.x, ib1.y, z1);

        // Outer wall
        tris.push(Triangle::new(ob0, ob1, ot1));
        tris.push(Triangle::new(ob0, ot1, ot0));
        // Inner wall (inward normal)
        tris.push(Triangle::new(ib0, it1, ib1));
        tris.push(Triangle::new(ib0, it0, it1));
        // Top annulus
        tris.push(Triangle::new(ot0, ot1, it1));
        tris.push(Triangle::new(ot0, it1, it0));
        // Bottom annulus
        tris.push(Triangle::new(ob0, ib1, ob1));
        tris.push(Triangle::new(ob0, ib0, ib1));
    }
}

/// Parametric CAD-style L-Bracket with central bearing hub and stiffening gussets.
/// Immediately showcases SolidCraft-style mechanical parts on startup.
pub fn make_parametric_bracket() -> Mesh {
    let mut tris = Vec::new();
    // Base mounting flange (76 x 54 x 8 mm)
    push_box(&mut tris, Vec3::new(-38.0, -27.0, 0.0), Vec3::new(38.0, 27.0, 8.0));
    // Vertical back wall (76 x 10 x 44 mm)
    push_box(&mut tris, Vec3::new(-38.0, 17.0, 8.0), Vec3::new(38.0, 27.0, 44.0));
    // Twin triangular reinforcement ribs (approximated via stepped gussets)
    for &x_off in &[-28.0_f32, 22.0_f32] {
        let rib_w = 6.0;
        let x0 = x_off;
        let x1 = x_off + rib_w;
        let a = Vec3::new(x0, -14.0, 8.0);
        let b = Vec3::new(x0, 17.0, 8.0);
        let c = Vec3::new(x0, 17.0, 38.0);
        let a2 = Vec3::new(x1, -14.0, 8.0);
        let b2 = Vec3::new(x1, 17.0, 8.0);
        let c2 = Vec3::new(x1, 17.0, 38.0);
        // Left & right triangle faces
        tris.push(Triangle::new(a, c, b));
        tris.push(Triangle::new(a2, b2, c2));
        // Sloped top hypotenuse
        tris.push(Triangle::new(a, a2, c2));
        tris.push(Triangle::new(a, c2, c));
        // Back vertical face
        tris.push(Triangle::new(b, c, c2));
        tris.push(Triangle::new(b, c2, b2));
        // Bottom face
        tris.push(Triangle::new(a, b, b2));
        tris.push(Triangle::new(a, b2, a2));
    }
    // Central hollow bearing boss on base flange
    push_hollow_cylinder(&mut tris, Vec3::new(0.0, -4.0, 8.0), 15.0, 7.5, 16.0, 28);
    // Two alignment pins
    push_cylinder(&mut tris, Vec3::new(-25.0, -14.0, 8.0), 4.0, 6.0, 16);
    push_cylinder(&mut tris, Vec3::new(25.0, -14.0, 8.0), 4.0, 6.0, 16);
    // Upper cantilever ledge (shows overhang detection!)
    push_box(&mut tris, Vec3::new(-16.0, 4.0, 36.0), Vec3::new(16.0, 17.0, 44.0));

    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// Standard 20x20x20mm calibration cube with stepped chamfered top.
pub fn make_calibration_cube(size: f32) -> Mesh {
    let mut tris = Vec::new();
    let h = size * 0.5;
    push_box(&mut tris, Vec3::new(-h, -h, 0.0), Vec3::new(h, h, size * 0.85));
    push_box(
        &mut tris,
        Vec3::new(-h * 0.85, -h * 0.85, size * 0.85),
        Vec3::new(h * 0.85, h * 0.85, size),
    );
    Mesh::from_triangles(tris).expect("non-empty cube")
}

/// Precision hollow flange cylinder for wall/concentricity testing.
pub fn make_cylinder_part(radius: f32, height: f32) -> Mesh {
    let mut tris = Vec::new();
    push_hollow_cylinder(&mut tris, Vec3::ZERO, radius, radius * 0.52, height, 36);
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// Stepped OrcaSlicer-style Temperature Calibration Tower.
pub fn make_temp_tower(steps: usize) -> Mesh {
    let mut tris = Vec::new();
    let steps = steps.clamp(3, 12);
    let band_h = 8.0_f32;
    // Base raft pad
    push_box(&mut tris, Vec3::new(-24.0, -8.0, 0.0), Vec3::new(24.0, 8.0, 1.4));
    for s in 0..steps {
        let z0 = 1.4 + s as f32 * band_h;
        let z1 = z0 + band_h;
        // Left tower pillar
        push_box(&mut tris, Vec3::new(-22.0, -6.0, z0), Vec3::new(-10.0, 6.0, z1));
        // Right tower pillar
        push_box(&mut tris, Vec3::new(10.0, -6.0, z0), Vec3::new(22.0, 6.0, z1));
        // Bridging span at top of each band
        push_box(&mut tris, Vec3::new(-10.0, -4.0, z1 - 2.0), Vec3::new(10.0, 4.0, z1));
    }
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// OrcaSlicer-style Flow Rate Calibration Chip Array (Pass 1 or Pass 2).
pub fn make_flow_chips(count: usize) -> Mesh {
    let mut tris = Vec::new();
    let count = count.clamp(4, 10);
    let cols = 3usize;
    let spacing_x = 26.0_f32;
    let spacing_y = 22.0_f32;
    for i in 0..count {
        let col = i % cols;
        let row = i / cols;
        let cx = (col as f32 - 1.0) * spacing_x;
        let cy = (row as f32 - ((count / cols) as f32 * 0.5)) * spacing_y;
        push_box(
            &mut tris,
            Vec3::new(cx - 10.0, cy - 7.5, 0.0),
            Vec3::new(cx + 10.0, cy + 7.5, 4.0),
        );
    }
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// OrcaSlicer-style Retraction Stringing Test Tower.
pub fn make_retraction_tower(height: f32) -> Mesh {
    let mut tris = Vec::new();
    let height = height.clamp(12.0, 60.0);
    push_box(&mut tris, Vec3::new(-22.0, -8.0, 0.0), Vec3::new(22.0, 8.0, 1.6));
    push_cylinder(&mut tris, Vec3::new(-14.0, 0.0, 1.6), 4.0, height, 20);
    push_cylinder(&mut tris, Vec3::new(14.0, 0.0, 1.6), 4.0, height, 20);
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// OrcaSlicer-style Pressure Advance Corner Chevron Tower.
pub fn make_pa_tower(height: f32) -> Mesh {
    let mut tris = Vec::new();
    let height = height.clamp(12.0, 50.0);
    // Sharp-cornered chevron shell to inspect corner bulging
    push_box(&mut tris, Vec3::new(-24.0, -14.0, 0.0), Vec3::new(24.0, -8.0, height));
    push_box(&mut tris, Vec3::new(-24.0, -8.0, 0.0), Vec3::new(-18.0, 16.0, height));
    push_box(&mut tris, Vec3::new(18.0, -8.0, 0.0), Vec3::new(24.0, 16.0, height));
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// OrcaSlicer-style Max Volumetric Speed Stepped Wall Test.
pub fn make_volumetric_test(height: f32) -> Mesh {
    let mut tris = Vec::new();
    let height = height.clamp(15.0, 50.0);
    push_box(&mut tris, Vec3::new(-32.0, -14.0, 0.0), Vec3::new(32.0, 14.0, 1.2));
    push_box(&mut tris, Vec3::new(-30.0, -12.0, 1.2), Vec3::new(30.0, -9.0, height));
    push_box(&mut tris, Vec3::new(-30.0, 9.0, 1.2), Vec3::new(30.0, 12.0, height));
    push_box(&mut tris, Vec3::new(-30.0, -9.0, 1.2), Vec3::new(-27.0, 9.0, height));
    push_box(&mut tris, Vec3::new(27.0, -9.0, 1.2), Vec3::new(30.0, 9.0, height));
    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

/// High-detail Benchmark Boat (`assets/samples/boat.stl.zip`, 225,706 triangles, ~60 × 31 × 48 mm),
/// embedded as DEFLATE-compressed STL and cached in memory on first load.
pub fn make_benchmark_boat() -> Mesh {
    static BOAT_MESH: std::sync::OnceLock<Mesh> = std::sync::OnceLock::new();
    BOAT_MESH
        .get_or_init(|| {
            const ZIP_BYTES: &[u8] = include_bytes!("../assets/samples/boat.stl.zip");
            let cursor = std::io::Cursor::new(ZIP_BYTES);
            if let Ok(mut archive) = ZipArchive::new(cursor) {
                if let Ok(mut entry) = archive.by_index(0) {
                    let mut stl_bytes = Vec::with_capacity(entry.size() as usize);
                    if entry.read_to_end(&mut stl_bytes).is_ok() {
                        if let Ok(mut mesh) = load_stl_bytes(&stl_bytes) {
                            mesh.fix_winding();
                            return mesh;
                        }
                    }
                }
            }
            make_calibration_cube(20.0)
        })
        .clone()
}

/// Multi-angle Overhang & Clearance Test Plate (35° / 45° / 55° / 65° arches + tolerance pegs).
pub fn make_overhang_test() -> Mesh {
    let mut tris = Vec::new();
    // Base bar
    push_box(&mut tris, Vec3::new(-38.0, -14.0, 0.0), Vec3::new(38.0, 14.0, 3.0));
    // Four stepped overhang fins at progressively steeper angles
    let angles: [(f32, f32); 4] = [(-28.0, 35.0), (-10.0, 45.0), (8.0, 55.0), (26.0, 65.0)];
    for &(cx, deg) in &angles {
        let w = 6.5;
        let h = 22.0;
        let lean = h * deg.to_radians().tan().min(2.1);
        let a = Vec3::new(cx - w, -10.0, 3.0);
        let b = Vec3::new(cx + w, -10.0, 3.0);
        let c = Vec3::new(cx + w, -4.0, 3.0);
        let d = Vec3::new(cx - w, -4.0, 3.0);
        let a2 = Vec3::new(cx - w, -10.0 + lean, 3.0 + h);
        let b2 = Vec3::new(cx + w, -10.0 + lean, 3.0 + h);
        let c2 = Vec3::new(cx + w, -4.0 + lean, 3.0 + h);
        let d2 = Vec3::new(cx - w, -4.0 + lean, 3.0 + h);

        // Front underside (overhang face!)
        push_quad_subdivided(&mut tris, a, b, b2, a2, 2);
        // Back upper slope
        push_quad_subdivided(&mut tris, c, d, d2, c2, 2);
        // Left & right sides
        push_quad_subdivided(&mut tris, d, a, a2, d2, 2);
        push_quad_subdivided(&mut tris, b, c, c2, b2, 2);
        // Top cap
        push_quad_subdivided(&mut tris, a2, b2, c2, d2, 1);
    }
    // Reference calibration pin on the front edge
    push_cylinder(&mut tris, Vec3::new(0.0, -10.5, 3.0), 3.0, 12.0, 18);

    Mesh::from_triangles(tris).unwrap_or_else(|_| make_calibration_cube(20.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_orient_keeps_boat_upright_and_recovers_flipped_boat() {
        let plate = Vec3::new(256.0, 256.0, 256.0);
        let mut boat = SceneObject {
            id: 1,
            name: "Benchmark_Boat.stl".to_string(),
            mesh: make_benchmark_boat(),
            transform: Transform::default(),
            visible: true,
            color: [79, 156, 249],
            filament_slot: 0,
        };

        // Already upright on its flat hull -> must stay (0, 0, 0)
        let (rot, contact, _oh) = boat.auto_orient_and_fit(plate, 45.0);
        assert!(
            rot.x.abs() < 1.0 && rot.y.abs() < 1.0,
            "Upright boat should stay flat on its hull, got rot={rot:?} (contact={contact})"
        );

        // Upside-down boat -> must flip back upright to (0, 0, 0)
        boat.transform.rotation_deg = Vec3::new(180.0, 0.0, 0.0);
        let (rot2, contact2, _oh2) = boat.auto_orient_and_fit(plate, 45.0);
        assert!(
            rot2.x.abs() < 1.0 && rot2.y.abs() < 1.0,
            "Flipped boat should return upright on its hull, got rot={rot2:?} (contact={contact2})"
        );
    }

    #[test]
    fn project_3mf_save_and_load_roundtrip_preserves_objects_and_metadata() {
        let cube = SceneObject {
            id: 1,
            name: "CubeA".to_string(),
            mesh: make_calibration_cube(16.0),
            transform: Transform {
                position: Vec3::new(-20.0, 10.0, 0.0),
                ..Transform::default()
            },
            visible: true,
            color: [232, 106, 51],
            filament_slot: 0,
        };
        let cyl = SceneObject {
            id: 2,
            name: "RingB".to_string(),
            mesh: make_cylinder_part(10.0, 12.0),
            transform: Transform {
                position: Vec3::new(25.0, -5.0, 0.0),
                ..Transform::default()
            },
            visible: true,
            color: [56, 189, 248],
            filament_slot: 0,
        };
        let tmp = std::env::temp_dir().join("ferrislicer_test_project.3mf");
        let meta = "[project]\nprinter=Artillery|Sidewinder X3 Pro\n[process]\nlayer_height=0.16\n";
        save_project_3mf(&tmp, &[cube, cyl], meta).expect("save 3mf project");

        let loaded = load_project_3mf(&tmp).expect("load 3mf project");
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(loaded.objects.len(), 2);
        assert_eq!(loaded.objects[0].name, "CubeA");
        assert_eq!(loaded.objects[1].name, "RingB");
        assert!(loaded.objects[0].mesh.triangles.len() >= 12);
        let ini = loaded.metadata_ini.expect("metadata ini preserved");
        assert!(ini.contains("layer_height=0.16"));
    }
}
