# AGENTS.md — FerriSlicer Engineering Guide

FerriSlicer (`v0.0.1`) is a fast, memory-safe 3D printing slicer written in pure Rust (`egui` / `eframe` + `rayon`), modeled on OrcaSlicer's slicing physics, preset architecture, and desktop workflow.

## Repository Layout

- [Cargo.toml](Cargo.toml) — Package manifest (`ferrislicer` GUI/CLI binary, `ferrislicer` library crate, and `ferrislicer-mcp` stdio MCP server binary).
- [src/lib.rs](src/lib.rs) — Shared library root exposing core modules (`mesh`, `profiles`, `slicer`, `support`, `theme`, `icons`, `viewport`, `ui`) to both `ferrislicer` and `ferrislicer-mcp`.
- [src/main.rs](src/main.rs) — Desktop GUI entry point, CLI argument parser (`--slice`, `--screenshot`, `--mode`, `--sample`, `--theme`, `--version`, `--help`), procedural 128x128 RGBA app icon, and Linux Wayland `.desktop` icon registration.
- [src/bin/ferrislicer-mcp.rs](src/bin/ferrislicer-mcp.rs) — Zero-extra-dependency JSON-RPC 2.0 stdio MCP server exposing FerriSlicer's slicing, mesh analysis, support planning, profile databases, calibration generators, and GUI/screenshot launcher.
- [src/mesh.rs](src/mesh.rs) — Binary/ASCII STL, OBJ, and 3MF mesh loaders, `Vec3`/`Triangle`/`Bounds`/`Transform`/`FastTransform`/`SceneObject`, `fix_winding`, `auto_orient_and_fit`, `analyze_safety` (`MeshSafetyReport`), and procedural sample/calibration mesh generators (`make_benchmark_boat`, `make_calibration_cube`, `make_parametric_bracket`, `make_cylinder_part`, `make_temp_tower`, `make_flow_chips`, `make_retraction_tower`, `make_pa_tower`, `make_volumetric_test`, `make_overhang_test`).
- [src/profiles.rs](src/profiles.rs) — Three-pillar preset architecture:
  - `PrinterProfile::presets()` — 114 real-world 3D printers (sorted alphabetically by `(vendor, name)`), kinematics, motion/extruder limits, firmware dialects (`Klipper`, `Marlin`, `Bambu`), and G-code templates with placeholders.
  - `FilamentProfile::presets()` — 155 filaments (sorted alphabetically by `(vendor, name)`), thermal/flow/volumetric/PA/shrinkage parameters.
  - `ProcessProfile::presets()` — 6 tuned process presets (`0.08mm Extra Fine`, `0.12mm Fine`, `0.20mm Standard`, `0.20mm Strength`, `0.24mm Draft`, `0.28mm Extra Draft`) covering Quality, Strength, Speed, Support, Cooling, and Others.
  - `CalibrationHook` — Per-band G-code injection rules for calibration tests.
- [src/slicer.rs](src/slicer.rs) — Parallel multi-threaded slicing engine (`rayon`), lock-free `SliceProgress` cancellation/progress reporting, OrcaSlicer-verified extrusion math (`flow_mm3_per_mm`, `rounded_rectangle_extrusion_spacing`, `bridge_extrusion_spacing`), G-code generation (`generate_full_gcode_with_thumbnails`, `expand_gcode_template`), and Base64 PNG thumbnail encoding.
- [src/support.rs](src/support.rs) — Overhang barycentric rasterization, normal and organic/tree support planning (`SupportPlan::build`), and `tree_calc_branch_radius`.
- [src/viewport.rs](src/viewport.rs) — Hybrid 3D viewport (interactive orbital `Camera3D` + cached Z-buffer rasterizer when idle), toolpath preview color schemes (`LineType`, `Speed`, `VolumetricFlow`, `LayerHeight`), and off-screen thumbnail renderers (`render_mesh_thumbnail`, `render_plate_gcode_thumbnails`).
- [src/ui.rs](src/ui.rs) — Full `eframe::App` desktop UI (`FerriSlicerApp`), multi-plate management (`PlateDocument`), Start screen, Prepare/Preview/Calibration/Device workspaces, sticky-search dropdowns, command palette (`Ctrl+K`), keyboard shortcuts overlay, and persistent preferences (`~/.config/ferrislicer/prefs.tsv`, `recent.tsv`).
- [src/theme.rs](src/theme.rs) — Decoupled `UiTheme` (`SolidDark`, `SolidLight`) and `ViewportTheme` (`FollowUi`, `StudioDark`, `DraftingLight`, `BlueprintSlate`) design token contract (`ThemeTokens`).
- [src/icons.rs](src/icons.rs) — Procedural and animated vector icons (`animateicons-egui`).
- [MECHANICS.md](MECHANICS.md) & [mechanics.json](mechanics.json) — Physical formulas and decompiled OrcaSlicer 2.5.2 reference constants.
- [landing/](landing/) — Static multilingual (ES / EN / CA) showcase page (`index.html`, `styles.css`, `script.js`, `assets/`).
- [packaging/](packaging/) — Linux desktop entry (`io.ferrislicer.app.desktop`), SVG icon, and Arch `PKGBUILD`.
- [.github/workflows/ci.yml](.github/workflows/ci.yml) & [.github/workflows/release.yml](.github/workflows/release.yml) — Cross-platform CI (Ubuntu 24.04, Windows, macOS 14) and release automation.
- [.agents/skills/ferrislicer/SKILL.md](.agents/skills/ferrislicer/SKILL.md) — Workspace skill teaching AI agents how to interact with FerriSlicer via MCP and CLI.
- [mcp_config.json](mcp_config.json) — Ready-to-use MCP server configuration for `ferrislicer-mcp`.

## Build, Test, and Lint Commands

CI enforces `--locked` builds and zero Clippy regressions across all targets:

```bash
# Run unit tests (fast, < 1s)
cargo test --locked

# Lint all targets (lib, main bin, MCP bin, tests)
cargo clippy --all-targets

# Build release binaries (ferrislicer + ferrislicer-mcp)
cargo build --release --locked

# Run GUI
cargo run --release --bin ferrislicer

# Headless CLI slicing
cargo run --release --bin ferrislicer -- --slice model.stl -o output.gcode

# Launch GUI with specific sample, mode, theme, or headless screenshot
cargo run --release --bin ferrislicer -- --sample boat --mode preview --theme dark --screenshot shots/out.png

# Run MCP server over stdio
cargo run --release --bin ferrislicer-mcp
```

Supported `--sample` IDs: `boat`, `cube`, `temp`, `retraction`, `flow`, `overhang`, `bracket` (default fallback).
Supported `--mode` values: `start`/`home`, `prepare`, `preview`, `calibration`, `device`.
Supported `--theme` values: `dark`, `light`.

## Core Invariants & Engineering Rules

1. **Preserve OrcaSlicer-Verified Physics**:
   - Do not alter the mathematical constants in `slicer::flow_mm3_per_mm` (`PI/4 - 1.0 ≈ -0.21460183660255172`, bridge factor `0.25 * PI`), `slicer::rounded_rectangle_extrusion_spacing`, `slicer::bridge_extrusion_spacing` (`+ 0.05`), or `support::tree_calc_branch_radius` without updating [MECHANICS.md](MECHANICS.md), [mechanics.json](mechanics.json), and their unit tests.
2. **Keep Profile Databases Sorted & Valid**:
   - `PrinterProfile::presets()` (114 entries) and `FilamentProfile::presets()` (155 entries) MUST stay sorted alphabetically by `(vendor, name)` (case-insensitive) with positive physical dimensions, temperatures, densities, and flow rates. Verified by `profiles::tests::printer_and_filament_databases_should_be_sorted_alphabetically_and_valid`.
3. **Coordinate & Mesh Conventions**:
   - `Mesh::from_triangles` normalizes local coordinates so X/Y are centered at `0.0` and `min.z == 0.0`.
   - Always call `mesh.fix_winding()` after loading external meshes to correct inverted normals.
   - `SceneObject::world_triangles()` automatically drops rotated geometry onto the build plate (`Z >= position.z.max(0.0)`).
   - Edge manifold checks in `Mesh::analyze_safety` skip the edge hash map above 60,000 triangles to preserve 60 FPS UI responsiveness.
4. **Non-Blocking UI & Thread Safety**:
   - Never run `slice_plate` synchronously on the `egui` UI thread during interactive sessions; spawn background work using `SliceProgress` atomics (`completed_layers`, `total_layers`, `stage`, `cancel`) and poll `mpsc::Receiver`.
5. **Strict Safety & Dependency Hygiene**:
   - Pure safe Rust (no `unsafe` blocks).
   - Avoid adding new crates unless necessary; whenever `Cargo.toml` changes, keep `Cargo.lock` committed and verify `cargo test --locked` and `cargo build --release --locked`.
   - Keep `cargo clippy --all-targets` clean.
6. **MCP & Agent Integration**:
   - For AI-assisted slicing, mesh inspection, profile queries, calibration generation, or automated GUI screenshots, prefer the `ferrislicer-mcp` server ([src/bin/ferrislicer-mcp.rs](src/bin/ferrislicer-mcp.rs)) and follow [.agents/skills/ferrislicer/SKILL.md](.agents/skills/ferrislicer/SKILL.md).
   - Never write non-JSON-RPC output to `stdout` in `ferrislicer-mcp` (use `stderr` for any diagnostics).
