---
name: ferrislicer
description: >-
  Interact with the FerriSlicer 3D printing slicer via its MCP server (`ferrislicer-mcp`)
  and CLI (`ferrislicer`). Use when inspecting STL/OBJ/3MF meshes, checking printability
  or overhangs, auto-orienting parts, planning tree/normal supports, searching the 114
  printers or 155 filaments, slicing models to G-code, generating calibration towers,
  computing extrusion physics, or launching/screenshotting the FerriSlicer desktop UI.
---

# FerriSlicer Interaction Skill

Use this skill whenever the user wants to inspect, orient, slice, calibrate, or preview 3D models with **FerriSlicer**.

## 1. Prefer the `ferrislicer` MCP Server

When the `ferrislicer` MCP server is connected, use its 10 tools directly instead of manually building CLI flags. See [references/mcp-tools.md](./references/mcp-tools.md) for full parameter schemas.

### Standard Print-Preparation Workflow

1. **Select profiles** (optional if defaults are fine):
   - Call `list_printers` to find the exact printer preset (e.g. `query: "Bambu"`, `gcode_flavor: "Klipper"`).
   - Call `list_filaments` to find the filament preset (e.g. `material: "PETG"`, `needs_enclosure: true`).
   - Call `list_process_profiles` to pick a layer-height preset (`0.08mm Extra Fine` .. `0.28mm Extra Draft`).
2. **Inspect & validate geometry**:
   - Call `inspect_mesh` with `mesh_path` (`.stl`, `.obj`, `.3mf`) or `sample` (`boat`, `cube`, `bracket`, `cylinder`, `overhang`, etc.) and `printer`.
   - Check `is_watertight`, `non_manifold_edges`, `fits_build_plate`, and `overhang_triangles`.
3. **Orient & plan supports** (when overhangs or stability matter):
   - Call `auto_orient_mesh` to get the optimal face-down `recommended_rotation_deg`.
   - Call `analyze_supports` with `support_type: "tree_organic"` or `"tree_auto"` if `overhang_triangles > 0`.
4. **Slice & export G-code**:
   - Call `slice_model` with `mesh_path` or `sample`, chosen `printer`/`filament`/`process`, optional overrides (`layer_height`, `wall_loops`, `infill_density`, `infill_pattern`, `enable_support`, `adhesion`, `auto_orient`), and `output_gcode_path` if the user wants the `.gcode` file saved (includes embedded PNG thumbnails).
   - Report estimated print time, filament usage (grams & meters), estimated cost, layer count, peak volumetric flow, and any `warnings`.
5. **Calibration prints**:
   - Call `generate_calibration` with `test` set to `temp_tower`, `flow_chips`, `pressure_advance`, `retraction`, or `volumetric_speed` and optional `start`/`end`/`step`/`output_gcode_path`.
6. **Visual preview or GUI launch**:
   - Call `launch_gui` to open the desktop app (`mode`: `prepare` | `preview` | `calibration` | `device`, `theme`: `dark` | `light`), or pass `screenshot_path` to render and save a PNG screenshot automatically.

## 2. Building & Registering the MCP Server

If `ferrislicer` MCP tools are not yet active in the session, build the release binaries first:

```bash
cargo build --release --locked
```

This produces:
- `target/release/ferrislicer` (GUI & headless CLI)
- `target/release/ferrislicer-mcp` (stdio JSON-RPC 2.0 MCP server)

Register `ferrislicer` in `~/.gemini/config/mcp_config.json` (or copy the entry from the repository root `mcp_config.json`):

```json
{
  "mcpServers": {
    "ferrislicer": {
      "command": "/path/to/ferrislicer/target/release/ferrislicer-mcp",
      "args": []
    }
  }
}
```

## 3. CLI Fallback (When MCP Is Not Connected)

If MCP is unavailable, invoke the binary directly:

```bash
# Headless parallel slicing to G-code
./target/release/ferrislicer --slice path/to/model.stl -o output.gcode

# Capture an off-focus GUI screenshot
./target/release/ferrislicer --sample boat --mode preview --theme dark --screenshot shots/preview.png

# Open a model in the GUI
./target/release/ferrislicer --mode prepare path/to/model.stl
```

## 4. Verification

After slicing or modifying FerriSlicer code:
- Confirm `cargo test --locked` passes (covers physics formulas, sorted databases, auto-orient, slicing, and all MCP tools).
- Confirm `cargo clippy --all-targets` reports no warnings.
- When exporting G-code, verify the output file exists, is non-empty, and contains layer comments and `M104`/`M140` thermal commands matching the selected filament.
