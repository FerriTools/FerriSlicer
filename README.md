# FerriSlicer

A fast, memory-safe 3D printing slicer written in pure Rust (`egui` / `eframe` + `rayon`).

## Highlights

- **Parallel multi-threaded slicing** with non-blocking background execution, live layer progress bar, and instant cancellation.
- **Hybrid 3D viewport**: GPU-accelerated interactive orbiting/zooming paired with pixel-exact cached Z-buffer rendering when idle.
- **Organic Tree & Normal supports** with per-triangle overhang detection, XY keepout clearance, and dense interface roofs.
- **114 3D printers & 155 filaments** sorted alphabetically with sticky-search dropdowns, multi-favorites pinned to top, persistent last-used config, and one-click material reset.
- **OrcaSlicer-style Printer Settings** (Basic Info, Machine Start/End/First-Layer/Layer-Change G-code with variable placeholders, Motion limits, and Extruder settings).
- **Native G-code export** with firmware-optimal dialects (`Klipper`, `Bambu`, `Marlin 2` / `Prusa`) and embedded Base64 PNG thumbnails.
- **Smart Auto-Orient**, side millimeter rulers, front printer/plate nameplate, editable plate names, and built-in calibration generators.

## Quick Start

```bash
# Run GUI
cargo run --release

# Headless CLI slicing
cargo run --release -- --slice model.stl -o output.gcode

# Run unit tests
cargo test
```

## Landing Page

Open `landing/index.html` in any modern browser to view the FerriSlicer showcase page with screenshots.
