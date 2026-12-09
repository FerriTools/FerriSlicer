# FerriSlicer MCP Tools Reference

The `ferrislicer-mcp` binary speaks **MCP over stdio (JSON-RPC 2.0)** and exposes 10 tools backed directly by `ferrislicer`'s Rust library crate.

| Tool | Purpose | Key Parameters |
|---|---|---|
| `list_printers` | Search 114 built-in 3D printers | `query`, `vendor`, `kinematics` (`CoreXY`/`BedSlinger`/`CoreXZ`/`IDEX`/`Delta`), `gcode_flavor` (`Klipper`/`Marlin`/`Bambu`), `enclosed`, `limit` |
| `list_filaments` | Search 155 built-in filaments | `query`, `vendor`, `material`, `abrasive`, `needs_enclosure`, `limit` |
| `list_process_profiles` | List 6 built-in process presets | *(none)* |
| `inspect_mesh` | Load `.stl`/`.obj`/`.3mf` or sample and run `MeshSafetyReport` | `mesh_path` or `sample`, `printer`, `overhang_threshold_deg`, `scale`, `rotation_deg` |
| `auto_orient_mesh` | Compute optimal face-down orientation via `auto_orient_and_fit` | `mesh_path` or `sample`, `printer`, `overhang_threshold_deg`, `rotation_deg` |
| `analyze_supports` | Build `SupportPlan` (Normal / Tree Auto / Tree Organic) | `mesh_path` or `sample`, `process`, `support_type` (`tree_auto`/`tree_organic`/`normal_auto`), `overhang_threshold_deg`, `build_plate_only` |
| `slice_model` | Parallel multi-threaded slicing + optional G-code export with thumbnails | `mesh_path` or `sample`, `printer`, `filament`, `process`, `layer_height`, `wall_loops`, `infill_density`, `infill_pattern`, `enable_support`, `support_type`, `adhesion`, `nozzle_temp`, `bed_temp`, `scale`, `rotation_deg`, `auto_orient`, `output_gcode_path` |
| `generate_calibration` | Generate & slice calibration tests with per-band G-code hooks | `test` *(required)*: `temp_tower` / `flow_chips` / `pressure_advance` / `retraction` / `volumetric_speed`, `printer`, `filament`, `process`, `start`, `end`, `step`, `count`, `output_gcode_path` |
| `calculate_extrusion_physics` | Compute OrcaSlicer-verified bead area, spacing, E/mm, and volumetric flow | `line_width_mm`, `layer_height_mm`, `speed_mm_s`, `is_bridge`, `filament_diameter_mm`, `flow_ratio`, `max_volumetric_speed_mm3_s` |
| `launch_gui` | Launch desktop GUI (async) or render PNG screenshot (sync) | `mesh_path`, `sample`, `mode` (`start`/`prepare`/`preview`/`calibration`/`device`), `theme` (`dark`/`light`), `screenshot_path` |

## Built-in Sample IDs

`boat`, `cube`, `bracket`, `cylinder`, `temp`, `flow`, `retraction`, `pa`, `volumetric`, `overhang`.

## Smoke-Testing `ferrislicer-mcp` from the Terminal

```bash
printf '%s\n%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"inspect_mesh","arguments":{"sample":"boat"}}}' \
  | ./target/release/ferrislicer-mcp
```
