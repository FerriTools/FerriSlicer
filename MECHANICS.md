# FerriSlicer v0.0.1 — Slicing Mechanics & Decompiled Reference

This sheet records the physical formulas, verified OrcaSlicer 2.5.2 binary mechanics, slicing defaults, printer/material databases (114 printers, 155 filaments), and calibration generators implemented in FerriSlicer v0.0.1 (a memory-safe, parallel Rust desktop 3D slicer in the ArtCraft / SolidCraft visual style).

> **Deep-Mode Evidence Note:** Opened `/home/victor/Applications/OrcaSlicer.AppImage` (`t_9f267beb0d62`, SHA-256 `9f267beb0d6264d0326c888616d2a5a81461acb847de1c44a5a3178b3049b89a`) in Craft Anything Deep mode (Ghidra 12.2 `native_function_pseudocode`: `FUN_0010520a` at `0x520a` / `ev_3e0cf23e3ee8a9d099a4bbb33e247679230655ff3cab957693deac777396ae03`, `FUN_001054e2` at `0x54e2` / `ev_3f9d4930b9bfb503c50c2e9b0d4687aac9619554b4585b8ca62a0e3fd88de51d`, `AppRun` string at `0x89153` / `ev_bf6ab12c6e8228fc235bad0d1b88bbf31895f21a86c6ebd4f28de2ad114a2668`), and its extracted main ELF program `orca-slicer` (`t_28d272024125`, 178,160,624 bytes, SHA-256 `28d272024125196580824c46d9080de921cb60c2ead08fe12ac1e0c6388fb686`). String references were located via `native_strings_find` (`ev_aa23d0877aaf9fe47f6e28d221a2e6deec5993ff951b4a188b04a0b4a5756824`, `ev_87f1f50768c4b5921d2ba70b18cacdb614a47ebc03f94746ca12416a969c7fc5`, `ev_7c22562aeb333bcf628dd7a6c1fe6c8dd414ac68e31018717b7f79644b229ce3`) and `native_functions_search` (`ev_4586bfe00d099381af88c4c5ecaf291d3d73d8b371b6596352c897796f1a2abf`), and the core C++ math functions below were verified directly from `orca-slicer` `.text` and `.rodata` addresses.

## 1. Extrusion & Volumetric Flow Physics (Verified from `orca-slicer`)

- **Rounded-rectangle bead cross-sectional area** — `Slic3r::Flow::mm3_per_mm() const` at **`0x238c9b0`** (`orca-slicer`):
  - **Normal extrusion** (`bridge == false`, `[rdi+0x10] == 0`):
    `A_bead = (line_width + (-0.21460183660255172) * layer_height) * layer_height`
    where `.rodata 0x821bf8 = -0.21460183660255172` (`PI/4 - 1.0`). Throws `Slic3r::FlowErrorNegativeFlow` (`0x238b810`) if `<= 0`.
  - **Bridge extrusion** (`bridge == true`, `[rdi+0x10] != 0`):
    `A_bridge = line_width^2 * 0.25 * PI`
    where `.rodata 0x822e00 = 0.25` and `.rodata 0x824348 = 3.141592653589793`.
  - Implemented in FerriSlicer `app/src/slicer.rs::flow_mm3_per_mm()`.
- **Extrusion center-to-center spacing** — `Slic3r::Flow::rounded_rectangle_extrusion_spacing(float, float)` at **`0x238c5b0`**:
  - `spacing = line_width + (-0.21460183_f32) * layer_height`
    where `.rodata 0x821074 = -0.214601829648_f32` (`PI/4 - 1.0`). Throws `Slic3r::FlowErrorNegativeSpacing` (`0x238b700`) if `<= 0`.
  - Inverse: `Slic3r::Flow::rounded_rectangle_extrusion_width_from_spacing(float, float)` at **`0x238ca60`**.
  - Implemented in FerriSlicer `app/src/slicer.rs::rounded_rectangle_extrusion_spacing()` for adjacent wall loops.
- **Bridge extrusion spacing** — `Slic3r::Flow::bridge_extrusion_spacing(float)` at **`0x238ca80`**:
  - `spacing = line_width + 0.05` where `.rodata 0x822160 = 0.05`.
  - Implemented in FerriSlicer `app/src/slicer.rs::bridge_extrusion_spacing()`.
- **Filament cross-sectional area** (`filament_diameter = 1.75 mm`):
  `A_fil = pi * (filament_diameter / 2)^2 ≈ 2.40528 mm^2`.
- **Extrusion length `E` (mm of filament)** — `Slic3r::Extruder::extrude(double)` at **`0x23b0b30`** (shared E-axis state `m_share_E` at `0x84b55a0`):
  `E = (A_bead * L / A_fil) * flow_ratio`.
- **Volumetric flow rate `Q` (mm³/s)**:
  `Q = A_bead * feedrate_mm_s`.
- **Volumetric speed capping**:
  If `Q > max_volumetric_speed`, feedrate is clamped to `max_volumetric_speed / A_bead`.
- **Filament mass (g)**:
  `mass_g = (E_total_mm * A_fil / 1000.0) * material_density_g_cm3`.
- **Segment travel time with trapezoidal acceleration**:
  Given distance `d`, target speed `v`, and machine acceleration `a`:
  - `d_accel = v^2 / a`
  - If `d >= d_accel`: `t = d / v + v / a`
  - Else (triangular profile): `t = 2 * sqrt(d / a)`

## 2. Support, Cooling & Infill Mechanics (Verified from `orca-slicer`)

- **Tree Support branch radius growth** — `Slic3r::TreeSupport::calc_branch_radius(double, double, double, bool)` at **`0x2dab220`** and `Slic3r::TreeSupport::calc_radius(double)` at **`0x2dab280`**:
  - When `cur_r > min_r`, grows linearly: `r = min_r + (cur_r - min_r) * factor`, else `r = cur_r`.
  - Clamped to `[min_branch_radius, max_branch_radius]` (`[rdi+0x3c8]`, `[rdi+0x3c0]`), and when support wall loops `[rax+0x2e0] > 0`, floored to `max(r, tip_radius)`.
  - Implemented in FerriSlicer `app/src/support.rs::tree_calc_branch_radius()`.
- **Overhang threshold & detection** — `support_threshold_angle` string at `.rodata 0x94ef9e` (referenced at `0x26875a9`, `0x371aaa2`, `0x371d0dc`), `Slic3r::TreeSupport::detect_overhangs(bool)` at **`0x2d96020`**, `Slic3r::PrintObject::detect_overhangs_for_lift()` at **`0x2c45a90`**.
- **Layer cooling slowdown** — `Slic3r::CoolingBuffer::calculate_layer_slowdown(...)` at **`0x2b7bf50`** (sort helper at **`0x2b7ee10`**, `ev_4586bfe00d099381af88c4c5ecaf291d3d73d8b371b6596352c897796f1a2abf`).
- **Elephant-foot compensation** — `Slic3r::elephant_foot_compensation(...)` at **`0x2d248f0`** (`.rodata 0x9fb61c`, `ev_87f1f50768c4b5921d2ba70b18cacdb614a47ebc03f94746ca12416a969c7fc5`).
- **Gyroid infill** — `Slic3r::FillGyroid::_fill_surface_single(...)` at **`0x29f3320`** (`sparse_infill_density` string at `.rodata 0xa0ce8b`, `ev_7c22562aeb333bcf628dd7a6c1fe6c8dd414ac68e31018717b7f79644b229ce3`).

## 3. Default Printer Profiles

| Preset | Build Volume (mm) | Nozzle (mm) | Max Speed (mm/s) | Max Accel (mm/s²) | G-code Flavor |
|---|---|---|---|---|---|
| CoreXY 256 (Default) | 256 × 256 × 256 | 0.40 | 500 | 10000 | Klipper |
| Bed Slinger 220 | 220 × 220 × 250 | 0.40 | 250 | 3000 | Marlin |
| Large CoreXY 300 | 300 × 300 × 300 | 0.40 | 500 | 12000 | Klipper |
| Compact Mini 180 | 180 × 180 × 180 | 0.40 | 350 | 6000 | Klipper |

## 4. Default Filament Profiles

| Material | Nozzle (°C) | Bed (°C) | Flow Ratio | Max Vol. Speed (mm³/s) | Density (g/cm³) | Fan (%) |
|---|---|---|---|---|---|---|
| Generic PLA | 215 | 60 | 0.98 | 21.0 | 1.24 | 100 |
| Generic PETG | 245 | 75 | 0.95 | 14.0 | 1.27 | 50 |
| Generic ABS | 260 | 100 | 0.94 | 18.0 | 1.04 | 25 |
| Generic ASA | 265 | 100 | 0.95 | 18.0 | 1.07 | 20 |
| Generic TPU 95A | 225 | 45 | 1.00 | 4.0 | 1.21 | 60 |

## 5. Default Process Profile (0.20mm Standard — Best Defaults)

- **Layer height**: `0.20 mm` (First layer: `0.20 mm`)
- **Line width**: `0.42 mm` (Outer wall: `0.42 mm`, Inner wall: `0.45 mm`, Infill: `0.45 mm`)
- **Wall loops**: `3` (Arachne wall generator, Scarf joint seam)
- **Top / Bottom shell layers**: `4` / `4` (Monotonic Line top surface)
- **Sparse infill**: `15%`, pattern `Gyroid` (options: Gyroid, Grid, Rectilinear, Honeycomb, Triangles, Lines, Cubic)
- **Speeds**: First layer `50 mm/s`, Outer wall `120 mm/s`, Inner wall `200 mm/s`, Sparse infill `250 mm/s`, Top surface `100 mm/s`, Support `120 mm/s`, Travel `400 mm/s`
- **Retraction**: `0.8 mm` at `35 mm/s`, Z-hop `0.4 mm`
- **Supports**: Type `Tree (Auto)`, Overhang threshold `45°`, Z top/bottom distance `0.20 mm`, XY distance `0.40 mm`, 2 interface layers, on build plate only
- **Adhesion**: Skirt loops `2` (distance `3.0 mm`) or Brim width `5.0 mm`

## 6. Calibration Generators

- **Temperature Tower**: Stepped 5°C bands (default 230°C → 190°C) with per-band `M104 S<temp>` G-code injection.
- **Flow Rate Pass**: Multi-chip calibration plate stepping flow multipliers (`-20%` to `+20%` in Pass 1; `-9%` to `0%` in Pass 2).
- **Pressure Advance (PA)**: Pattern/tower stepping PA factor (default `0.000` → `0.100`, step `0.005`) using `SET_PRESSURE_ADVANCE` (Klipper) or `M900 K` (Marlin).
- **Retraction Test**: Dual-pillar stringing tower stepping retraction length (`0.0 mm` → `2.0 mm`, step `0.2 mm`).
- **Max Volumetric Speed**: Stepped wall tower increasing volumetric flow (`5` → `25 mm³/s`).
