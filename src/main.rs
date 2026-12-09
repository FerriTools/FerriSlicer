use std::env;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use ferrislicer::mesh::{load_mesh_file, SceneObject, Transform};
use ferrislicer::profiles::{CalibrationHook, FilamentProfile, PrinterProfile, ProcessProfile};
use ferrislicer::slicer::{generate_full_gcode_with_thumbnails, slice_plate, SliceResult};
use ferrislicer::theme::UiTheme;
use ferrislicer::ui::{FerriSlicerApp, LaunchConfig, WorkspaceMode};
use ferrislicer::viewport::render_plate_gcode_thumbnails;

const VERSION: &str = "0.0.1";
const APP_ID: &str = "io.ferrislicer.app";

/// Procedurally render a crisp 128x128 RGBA app icon (layered isometric prism on rounded dark-cobalt tile).
fn build_app_icon() -> egui::IconData {
    let size: usize = 128;
    let mut rgba = vec![0u8; size * size * 4];
    let s = size as f32;

    let set_px = |buf: &mut [u8], x: usize, y: usize, r: u8, g: u8, b: u8, a: u8| {
        if x < size && y < size {
            let idx = (y * size + x) * 4;
            buf[idx] = r;
            buf[idx + 1] = g;
            buf[idx + 2] = b;
            buf[idx + 3] = a;
        }
    };

    // Signed distance to rounded rectangle for crisp anti-aliased squircle badge
    let half = s * 0.45;
    let rad = s * 0.19;
    let cx = s * 0.5;
    let cy = s * 0.5;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - cx;
            let py = y as f32 + 0.5 - cy;
            let qx = px.abs() - (half - rad);
            let qy = py.abs() - (half - rad);
            let dist = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - rad;
            let alpha = (0.5 - dist).clamp(0.0, 1.0);
            if alpha <= 0.001 {
                continue;
            }
            // Deep forged charcoal-copper gradient background with warm top rim sheen
            let t = ((py + half) / (2.0 * half)).clamp(0.0, 1.0);
            let mut r = 64.0 + (26.0 - 64.0) * t;
            let mut g = 30.0 + (15.0 - 30.0) * t;
            let mut b = 18.0 + (12.0 - 18.0) * t;

            // Subtle 2px ForgeDark orange (#e86a33) border around badge
            if dist > -2.4 {
                r = 232.0;
                g = 106.0;
                b = 51.0;
            }

            // Isometric layered cube prism centered at (0, 0)
            let ux = px / (s * 0.30);
            let uy = py / (s * 0.30);
            // Hexagonal bounds: |ux| <= 0.866, |uy + 0.5*ux| <= 1.0, |uy - 0.5*ux| <= 1.0
            let in_hex = ux.abs() <= 0.866
                && (uy + 0.5 * ux).abs() <= 0.98
                && (uy - 0.5 * ux).abs() <= 0.98;
            if in_hex {
                // Top diamond face: uy <= -0.02 + 0.5 * (0.866 - |ux|) -> uy + 0.5*|ux| <= 0.43
                if uy < -0.5 * ux.abs() + 0.06 {
                    // Bright warm apricot-orange top face
                    r = 255.0;
                    g = 166.0;
                    b = 112.0;
                } else if ux < 0.0 {
                    // Left shaded face with crisp horizontal 3D-print slice grooves
                    let stripe = ((uy - 0.5 * ux) * 7.0).rem_euclid(1.0);
                    if stripe > 0.78 {
                        r = 255.0;
                        g = 196.0;
                        b = 154.0;
                    } else {
                        r = 232.0;
                        g = 106.0;
                        b = 51.0;
                    }
                } else {
                    // Right darker face with crisp horizontal 3D-print slice grooves
                    let stripe = ((uy + 0.5 * ux) * 7.0).rem_euclid(1.0);
                    if stripe > 0.78 {
                        r = 224.0;
                        g = 122.0;
                        b = 72.0;
                    } else {
                        r = 164.0;
                        g = 62.0;
                        b = 24.0;
                    }
                }
            }

            set_px(
                &mut rgba,
                x,
                y,
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
                (alpha * 255.0).round() as u8,
            );
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

/// On Linux Wayland (KDE Plasma / GNOME), compositors resolve the taskbar icon via
/// `app_id` -> `$XDG_DATA_HOME/applications/<app_id>.desktop` -> `Icon=<app_id>`.
/// Registering our own icon & desktop entry on interactive startup replaces the generic Wayland 'W'.
#[cfg(target_os = "linux")]
fn register_linux_wayland_icon(icon: &egui::IconData) {
    let data_dir = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let Some(data_dir) = data_dir else {
        return;
    };

    let icon_dir = data_dir.join("icons/hicolor/128x128/apps");
    let icon_path = icon_dir.join(format!("{APP_ID}.png"));
    if std::fs::create_dir_all(&icon_dir).is_ok() {
        if let Ok(file) = File::create(&icon_path) {
            let mut enc = png::Encoder::new(BufWriter::new(file), icon.width, icon.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            if let Ok(mut writer) = enc.write_header() {
                let _ = writer.write_image_data(&icon.rgba);
            }
        }
    }

    let apps_dir = data_dir.join("applications");
    let desktop_path = apps_dir.join(format!("{APP_ID}.desktop"));
    let exec_path = env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "ferrislicer".to_string());
    if std::fs::create_dir_all(&apps_dir).is_ok() {
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=FerriSlicer\nComment=Fast, Memory-Safe Rust 3D Slicer\nExec=\"{exec_path}\" %F\nIcon={icon_path}\nTerminal=false\nCategories=Graphics;3DGraphics;Engineering;\nStartupWMClass={APP_ID}\nNoDisplay=true\n",
            icon_path = icon_path.to_string_lossy()
        );
        let _ = std::fs::write(&desktop_path, desktop);
    }
}

fn print_help() {
    println!("FerriSlicer v{VERSION} — Fast, Memory-Safe Rust 3D Slicer");
    println!();
    println!("USAGE:");
    println!("  ferrislicer [OPTIONS] [MODEL.(stl|3mf|obj)]");
    println!();
    println!("OPTIONS:");
    println!("  --screenshot <file.png>   Render ~120 frames off-focus, save PNG screenshot, and exit");
    println!("  --slice <input> -o <out>  Headless parallel CLI slicing to G-code");
    println!("  --mode <name>             Initial workspace: prepare | preview | calibration | device");
    println!("  --theme <name>            Initial UI theme: dark | light");
    println!("  --version                 Print version and exit");
    println!("  --help                    Print this help message and exit");
}

fn run_headless_slice(input: &PathBuf, output: &PathBuf) -> Result<(), String> {
    let mut loaded = load_mesh_file(input).map_err(|e| format!("Failed to load model: {e}"))?;
    loaded.fix_winding();
    let printer = PrinterProfile::presets().remove(0);
    let filament = FilamentProfile::presets().remove(0);
    let process = ProcessProfile::presets().remove(2); // 0.20mm Standard

    let obj = SceneObject {
        id: 1,
        name: input
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("model")
            .to_string(),
        mesh: loaded,
        transform: Transform::default(),
        visible: true,
        color: filament.color,
        filament_slot: 0,
    };

    let objects = [obj];
    let result = slice_plate(&objects, &printer, &filament, &process, &CalibrationHook::None);
    let thumbs = render_plate_gcode_thumbnails(&objects, &printer);
    let gcode =
        generate_full_gcode_with_thumbnails(&result, &printer, &filament, &process, &thumbs);
    std::fs::write(output, gcode).map_err(|e| format!("Failed to write G-code: {e}"))?;

    println!(
        "Sliced {} layers in {:.2} ms ({} threads)",
        result.layers.len(),
        result.slice_duration_ms,
        result.threads_used
    );
    println!(
        "Estimated time: {} | Filament: {:.2} g ({:.2} m) | Cost: ${:.2}",
        SliceResult::format_duration(result.total_time_s),
        result.total_filament_g,
        result.total_filament_mm / 1000.0,
        result.estimated_cost
    );
    println!("Wrote G-code to {}", output.display());
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut config = LaunchConfig::default();
    let mut headless_input: Option<PathBuf> = None;
    let mut headless_output: Option<PathBuf> = None;
    let mut window_size: [f32; 2] = [1360.0, 840.0];

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                process::exit(0);
            }
            "--version" | "-V" => {
                println!("FerriSlicer {VERSION}");
                process::exit(0);
            }
            "--screenshot" => {
                let Some(path) = args.get(i + 1) else {
                    eprintln!("Error: --screenshot requires a <file.png> path.");
                    process::exit(1);
                };
                config.screenshot_path = Some(PathBuf::from(path));
                i += 2;
            }
            "--slice" => {
                let Some(path) = args.get(i + 1) else {
                    eprintln!("Error: --slice requires an input mesh path.");
                    process::exit(1);
                };
                headless_input = Some(PathBuf::from(path));
                i += 2;
            }
            "-o" | "--output" => {
                let Some(path) = args.get(i + 1) else {
                    eprintln!("Error: -o/--output requires an output G-code path.");
                    process::exit(1);
                };
                headless_output = Some(PathBuf::from(path));
                i += 2;
            }
            "--mode" => {
                if let Some(m) = args.get(i + 1) {
                    config.start_on_home = false;
                    config.initial_mode = match m.to_ascii_lowercase().as_str() {
                        "start" | "home" => {
                            config.start_on_home = true;
                            WorkspaceMode::Prepare
                        }
                        "preview" => WorkspaceMode::Preview,
                        "calibration" => WorkspaceMode::Calibration,
                        "device" => WorkspaceMode::Device,
                        _ => WorkspaceMode::Prepare,
                    };
                }
                i += 2;
            }
            "--sample" => {
                if let Some(s) = args.get(i + 1) {
                    config.initial_sample = Some(s.to_ascii_lowercase());
                    config.start_on_home = false;
                }
                i += 2;
            }
            "--printer-settings" => {
                config.open_printer_settings = true;
                config.start_on_home = false;
                i += 1;
            }
            "--filament-settings" => {
                config.open_filament_settings = true;
                config.start_on_home = false;
                i += 1;
            }
            "--size" => {
                if let Some(sz) = args.get(i + 1) {
                    if let Some((w, h)) = sz.split_once('x').or_else(|| sz.split_once('X')) {
                        if let (Ok(wf), Ok(hf)) = (w.parse::<f32>(), h.parse::<f32>()) {
                            window_size = [wf.clamp(960.0, 3840.0), hf.clamp(620.0, 2160.0)];
                        }
                    }
                }
                i += 2;
            }
            "--theme" => {
                if let Some(t) = args.get(i + 1) {
                    config.initial_theme = match t.to_ascii_lowercase().as_str() {
                        "light" => UiTheme::SolidLight,
                        "solid" | "blue" => UiTheme::SolidDark,
                        _ => UiTheme::ForgeDark,
                    };
                }
                i += 2;
            }
            other if !other.starts_with('-') => {
                config.initial_mesh = Some(PathBuf::from(other));
                i += 1;
            }
            unknown => {
                eprintln!("Unknown option: {unknown} (use --help for usage)");
                process::exit(1);
            }
        }
    }

    if let Some(input) = headless_input {
        let output = headless_output.unwrap_or_else(|| input.with_extension("gcode"));
        if let Err(err) = run_headless_slice(&input, &output) {
            eprintln!("Error: {err}");
            process::exit(1);
        }
        process::exit(0);
    }

    let is_screenshot = config.screenshot_path.is_some();
    let app_icon = build_app_icon();

    #[cfg(target_os = "linux")]
    if !is_screenshot {
        register_linux_wayland_icon(&app_icon);
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(window_size)
        .with_min_inner_size([960.0, 620.0])
        .with_title("FerriSlicer — 3D Slicer")
        .with_app_id(APP_ID)
        .with_icon(Arc::new(app_icon))
        .with_decorations(false);

    if is_screenshot {
        // Open without stealing focus; never lower window on Linux/macOS so compositors keep drawing.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let native_options = eframe::NativeOptions {
        viewport,
        #[cfg(target_os = "macos")]
        event_loop_builder: if is_screenshot {
            Some(Box::new(|builder| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }))
        } else {
            None
        },
        ..Default::default()
    };

    let app_result = eframe::run_native(
        APP_ID,
        native_options,
        Box::new(move |_cc| Ok(Box::new(FerriSlicerApp::new(config)))),
    );

    if let Err(err) = app_result {
        eprintln!("Failed to launch FerriSlicer GUI: {err}");
        process::exit(1);
    }
}
