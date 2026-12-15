use std::collections::HashSet;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use egui::{
    vec2, Align, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin, RichText, ScrollArea,
    Stroke, Ui, ViewportCommand,
};

use crate::icons::{draw_animated_icon, draw_icon, paint_inline_icon, Icon};
use crate::mesh::{
    load_mesh_file, load_project_3mf, make_benchmark_boat, make_calibration_cube,
    make_cylinder_part, make_flow_chips, make_overhang_test, make_pa_tower,
    make_parametric_bracket, make_retraction_tower, make_temp_tower, make_volumetric_test,
    save_project_3mf, Bounds, SceneObject, Transform, Vec3,
};
use crate::profiles::{
    apply_staged_imports, recompute_staged_diffs, stage_external_config_file, AdhesionType,
    BedShape, BrimType, CalibrationHook, CounterboreBridging, DraftShieldMode, ExtruderType,
    FilamentProfile, FuzzySkinMode, FuzzySkinNoise, GcodeFlavor, ImportKind, ImportTargetMode,
    InfillPattern, IroningPattern, IroningType, Kinematics, LabelObjectsMode, NozzleType,
    PrintSequence, PrinterProfile, ProcessProfile, ScarfSeamMode, SeamPosition, SkirtType,
    SlicingMode, StagedImportItem, SupportInterfacePattern, SupportIroningPattern, SupportPattern,
    SupportStyle, SupportType, SurfacePattern, ThumbnailFormat, WallGenerator, WallOrder, ZHopType,
};
use crate::slicer::{
    generate_full_gcode_with_thumbnails, generate_gcode_snippet, slice_plate,
    slice_plate_with_progress, FeatureKind, SliceProgress, SliceResult,
};
use crate::theme::{ThemeTokens, UiTheme};
use crate::viewport::{
    render_mesh_thumbnail, render_plate_gcode_thumbnails, render_viewport, Camera3D,
    PreviewColorScheme, ViewportSettings,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMode {
    Prepare,
    Preview,
    Calibration,
    Device,
}

impl WorkspaceMode {
    pub const ALL: [Self; 4] = [
        Self::Prepare,
        Self::Preview,
        Self::Calibration,
        Self::Device,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Prepare => "Prepare",
            Self::Preview => "Preview",
            Self::Calibration => "Calibration",
            Self::Device => "Device",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProcessTab {
    Quality,
    Strength,
    Speed,
    Support,
    Cooling,
    Multimaterial,
    Others,
}

impl ProcessTab {
    const ALL: [Self; 7] = [
        Self::Quality,
        Self::Strength,
        Self::Speed,
        Self::Support,
        Self::Cooling,
        Self::Multimaterial,
        Self::Others,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Quality => "Quality",
            Self::Strength => "Strength",
            Self::Speed => "Speed",
            Self::Support => "Support",
            Self::Cooling => "Cooling",
            Self::Multimaterial => "Multimaterial",
            Self::Others => "Others",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DbModalKind {
    Printers,
    Filaments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinterSettingsTab {
    BasicInfo,
    Extruder,
    Motion,
    Multimaterial,
    MachineGcode,
}

impl PrinterSettingsTab {
    const ALL: [Self; 5] = [
        Self::BasicInfo,
        Self::Extruder,
        Self::Motion,
        Self::Multimaterial,
        Self::MachineGcode,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::BasicInfo => "Basic Info",
            Self::Extruder => "Extruder",
            Self::Motion => "Motion",
            Self::Multimaterial => "Multimaterial",
            Self::MachineGcode => "Machine G-code",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::BasicInfo => "Volume, hardware & firmware",
            Self::Extruder => "Nozzle, retraction & Z-hop",
            Self::Motion => "Speeds, accel & jerk limits",
            Self::Multimaterial => "Toolheads & AMS / MMU",
            Self::MachineGcode => "Start, end & hook scripts",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::BasicInfo => Icon::Printer,
            Self::Extruder => Icon::Thermometer,
            Self::Motion => Icon::Move,
            Self::Multimaterial => Icon::Layers,
            Self::MachineGcode => Icon::Settings,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilamentSettingsTab {
    Filament,
    Cooling,
    Overrides,
    Multimaterial,
    Gcode,
}

impl FilamentSettingsTab {
    const ALL: [Self; 5] = [
        Self::Filament,
        Self::Cooling,
        Self::Overrides,
        Self::Multimaterial,
        Self::Gcode,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Filament => "Filament",
            Self::Cooling => "Cooling",
            Self::Overrides => "Setting Overrides",
            Self::Multimaterial => "Multimaterial",
            Self::Gcode => "Filament G-code",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::Filament => "Temps, flow, PA & shrinkage",
            Self::Cooling => "Part, overhang, aux & exhaust fans",
            Self::Overrides => "Per-material retract & Z-hop",
            Self::Multimaterial => "Purge, ramming & tip cooling",
            Self::Gcode => "Custom start & end scripts",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Filament => Icon::Thermometer,
            Self::Cooling => Icon::SunMoon,
            Self::Overrides => Icon::Settings,
            Self::Multimaterial => Icon::Layers,
            Self::Gcode => Icon::Play,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalibrationKind {
    TempTower,
    FlowPass1,
    PressureAdvance,
    Retraction,
    MaxVolumetric,
}

impl CalibrationKind {
    const ALL: [Self; 5] = [
        Self::TempTower,
        Self::FlowPass1,
        Self::PressureAdvance,
        Self::Retraction,
        Self::MaxVolumetric,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::TempTower => "Temperature Tower",
            Self::FlowPass1 => "Flow Rate Pass",
            Self::PressureAdvance => "Pressure Advance",
            Self::Retraction => "Retraction Test",
            Self::MaxVolumetric => "Max Volumetric Speed",
        }
    }
}

/// Independent plate document (SolidCraft multi-tab architecture).
pub struct PlateDocument {
    pub title: String,
    pub objects: Vec<SceneObject>,
    pub selected_id: Option<usize>,
    pub next_obj_id: usize,
    pub camera: Camera3D,
    pub slice_result: Option<SliceResult>,
    pub calibration_hook: CalibrationHook,
    pub undo_stack: Vec<Vec<SceneObject>>,
    pub redo_stack: Vec<Vec<SceneObject>>,
}

impl PlateDocument {
    fn new_empty(title: String) -> Self {
        Self {
            title,
            objects: Vec::new(),
            selected_id: None,
            next_obj_id: 1,
            camera: Camera3D::default(),
            slice_result: None,
            calibration_hook: CalibrationHook::None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.objects.clone());
        if self.undo_stack.len() > 24 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.objects.clone());
            self.objects = prev;
            self.slice_result = None;
            true
        } else {
            false
        }
    }

    fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.objects.clone());
            self.objects = next;
            self.slice_result = None;
            true
        } else {
            false
        }
    }
}

struct DevicePanelState {
    host_url: String,
    api_key: String,
    backend: usize, // 0 = Klipper/Moonraker, 1 = OctoPrint
    connected: bool,
    nozzle_cur: f32,
    nozzle_target: f32,
    bed_cur: f32,
    bed_target: f32,
    fan_pct: f32,
    speed_pct: f32,
    flow_pct: f32,
    console_input: String,
    console_log: Vec<String>,
}

impl Default for DevicePanelState {
    fn default() -> Self {
        Self {
            host_url: "http://192.168.1.50:7125".to_string(),
            api_key: String::new(),
            backend: 0,
            connected: false,
            nozzle_cur: 26.4,
            nozzle_target: 0.0,
            bed_cur: 24.8,
            bed_target: 0.0,
            fan_pct: 0.0,
            speed_pct: 100.0,
            flow_pct: 100.0,
            console_input: String::new(),
            console_log: vec![
                "[FerriSlicer Device] Ready. Configure Moonraker or OctoPrint URL to connect."
                    .to_string(),
                "[Safety] Offline telemetry simulation active (no live printer connected)."
                    .to_string(),
            ],
        }
    }
}

/// A recently opened 3D model stored in FerriSlicer's persistent history.
#[derive(Debug, Clone)]
struct RecentEntry {
    path: PathBuf,
    name: String,
    format: String,
    date_label: String,
}

fn recent_store_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join(".config")
            .join("ferrislicer")
            .join("recent.tsv")
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppSettingsTab {
    General,
    Printers,
    Materials,
    Import,
    Help,
    About,
}

impl AppSettingsTab {
    const ALL: [Self; 6] = [
        Self::General,
        Self::Printers,
        Self::Materials,
        Self::Import,
        Self::Help,
        Self::About,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::General => "General & Appearance",
            Self::Printers => "Printers Database",
            Self::Materials => "Materials Database",
            Self::Import => "Import & Presets",
            Self::Help => "Shortcuts & Help",
            Self::About => "About FerriSlicer",
        }
    }
}

/// Persistent user preferences saved in `~/.config/ferrislicer/prefs.tsv`:
/// last used printer & material, favorites, theme, window startup & viewport defaults.
#[derive(Debug, Clone)]
struct AppPrefs {
    last_printer: Option<String>,
    last_filament: Option<String>,
    favorite_printers: HashSet<String>,
    favorite_filaments: HashSet<String>,
    start_maximized: bool,
    show_start_on_launch: bool,
    ui_theme: Option<UiTheme>,
    viewport_theme: Option<crate::theme::ViewportTheme>,
    show_grid: bool,
    show_rulers: bool,
    show_overhangs: bool,
    show_build_cage: bool,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            last_printer: None,
            last_filament: None,
            favorite_printers: HashSet::new(),
            favorite_filaments: HashSet::new(),
            start_maximized: false,
            show_start_on_launch: true,
            ui_theme: None,
            viewport_theme: None,
            show_grid: true,
            show_rulers: true,
            show_overhangs: true,
            show_build_cage: false,
        }
    }
}

fn profile_key(vendor: &str, name: &str) -> String {
    format!("{vendor}|{name}")
}

fn prefs_store_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join(".config")
            .join("ferrislicer")
            .join("prefs.tsv")
    })
}

fn parse_prefs_str(text: &str) -> AppPrefs {
    let mut prefs = AppPrefs::default();
    for line in text.lines() {
        let mut parts = line.splitn(2, '\t');
        let (Some(k), Some(v)) = (parts.next(), parts.next()) else {
            continue;
        };
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        match k {
            "last_printer" => prefs.last_printer = Some(v.to_string()),
            "last_filament" => prefs.last_filament = Some(v.to_string()),
            "fav_printer" => {
                prefs.favorite_printers.insert(v.to_string());
            }
            "fav_filament" => {
                prefs.favorite_filaments.insert(v.to_string());
            }
            "start_maximized" => {
                if let Ok(b) = v.parse() {
                    prefs.start_maximized = b;
                }
            }
            "show_start_on_launch" => {
                if let Ok(b) = v.parse() {
                    prefs.show_start_on_launch = b;
                }
            }
            "ui_theme" => {
                prefs.ui_theme = match v {
                    "ForgeDark" => Some(UiTheme::ForgeDark),
                    "SolidDark" => Some(UiTheme::SolidDark),
                    "SolidLight" => Some(UiTheme::SolidLight),
                    _ => None,
                };
            }
            "viewport_theme" => {
                prefs.viewport_theme = match v {
                    "FollowUi" => Some(crate::theme::ViewportTheme::FollowUi),
                    "StudioDark" => Some(crate::theme::ViewportTheme::StudioDark),
                    "DraftingLight" => Some(crate::theme::ViewportTheme::DraftingLight),
                    "BlueprintSlate" => Some(crate::theme::ViewportTheme::BlueprintSlate),
                    _ => None,
                };
            }
            "show_grid" => {
                if let Ok(b) = v.parse() {
                    prefs.show_grid = b;
                }
            }
            "show_rulers" => {
                if let Ok(b) = v.parse() {
                    prefs.show_rulers = b;
                }
            }
            "show_overhangs" => {
                if let Ok(b) = v.parse() {
                    prefs.show_overhangs = b;
                }
            }
            "show_build_cage" => {
                if let Ok(b) = v.parse() {
                    prefs.show_build_cage = b;
                }
            }
            _ => {}
        }
    }
    prefs
}

fn serialize_prefs_str(prefs: &AppPrefs) -> String {
    let mut out = String::new();
    if let Some(ref p) = prefs.last_printer {
        out.push_str("last_printer\t");
        out.push_str(p);
        out.push('\n');
    }
    if let Some(ref f) = prefs.last_filament {
        out.push_str("last_filament\t");
        out.push_str(f);
        out.push('\n');
    }
    out.push_str(&format!("start_maximized\t{}\n", prefs.start_maximized));
    out.push_str(&format!(
        "show_start_on_launch\t{}\n",
        prefs.show_start_on_launch
    ));
    if let Some(t) = prefs.ui_theme {
        out.push_str(&format!("ui_theme\t{t:?}\n"));
    }
    if let Some(vt) = prefs.viewport_theme {
        out.push_str(&format!("viewport_theme\t{vt:?}\n"));
    }
    out.push_str(&format!("show_grid\t{}\n", prefs.show_grid));
    out.push_str(&format!("show_rulers\t{}\n", prefs.show_rulers));
    out.push_str(&format!("show_overhangs\t{}\n", prefs.show_overhangs));
    out.push_str(&format!("show_build_cage\t{}\n", prefs.show_build_cage));
    let mut fav_p: Vec<&String> = prefs.favorite_printers.iter().collect();
    fav_p.sort();
    for p in fav_p {
        out.push_str("fav_printer\t");
        out.push_str(p);
        out.push('\n');
    }
    let mut fav_f: Vec<&String> = prefs.favorite_filaments.iter().collect();
    fav_f.sort();
    for f in fav_f {
        out.push_str("fav_filament\t");
        out.push_str(f);
        out.push('\n');
    }
    out
}

fn load_app_prefs() -> AppPrefs {
    let Some(store) = prefs_store_path() else {
        return AppPrefs::default();
    };
    let Ok(text) = std::fs::read_to_string(store) else {
        return AppPrefs::default();
    };
    parse_prefs_str(&text)
}

fn save_app_prefs(prefs: &AppPrefs) {
    let Some(store) = prefs_store_path() else {
        return;
    };
    if let Some(parent) = store.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(store, serialize_prefs_str(prefs));
}

fn load_recent_files() -> Vec<RecentEntry> {
    let Some(store) = recent_store_path() else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(store) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(path_s), Some(fmt), Some(date)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let path = PathBuf::from(path_s);
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(path_s)
            .to_string();
        out.push(RecentEntry {
            path,
            name,
            format: fmt.to_string(),
            date_label: date.to_string(),
        });
    }
    out
}

fn save_recent_files(entries: &[RecentEntry]) {
    let Some(store) = recent_store_path() else {
        return;
    };
    if let Some(parent) = store.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut buf = String::new();
    for e in entries.iter().take(15) {
        buf.push_str(&e.path.to_string_lossy());
        buf.push('\t');
        buf.push_str(&e.format);
        buf.push('\t');
        buf.push_str(&e.date_label);
        buf.push('\n');
    }
    let _ = std::fs::write(store, buf);
}

fn shorten_home_path(path: &std::path::Path) -> String {
    let s = path.to_string_lossy();
    if let Ok(home) = std::env::var("HOME") {
        if let Some(rest) = s.strip_prefix(&home) {
            return format!("~{rest}");
        }
    }
    s.into_owned()
}

/// Optional launch configuration passed from CLI flags.
#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub screenshot_path: Option<PathBuf>,
    pub initial_mode: WorkspaceMode,
    pub initial_theme: UiTheme,
    pub initial_mesh: Option<PathBuf>,
    pub start_on_home: bool,
    pub initial_sample: Option<String>,
    pub open_printer_settings: bool,
    pub open_filament_settings: bool,
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            screenshot_path: None,
            initial_mode: WorkspaceMode::Prepare,
            initial_theme: UiTheme::ForgeDark,
            initial_mesh: None,
            start_on_home: true,
            initial_sample: None,
            open_printer_settings: false,
            open_filament_settings: false,
        }
    }
}

/// Active background slicing task (runs off the UI thread with live progress & cancellation).
struct SliceJob {
    plate_idx: usize,
    switch_to_preview: bool,
    progress: SliceProgress,
    rx: mpsc::Receiver<Option<SliceResult>>,
    started_at: Instant,
}

/// Main FerriSlicer desktop application state.
pub struct FerriSlicerApp {
    // Workspace & tabs
    plates: Vec<PlateDocument>,
    active_plate: usize,
    mode: WorkspaceMode,
    show_start_screen: bool,
    recent_files: Vec<RecentEntry>,
    sample_thumbs: Vec<egui::TextureHandle>,
    sample_thumbs_dark: Option<bool>,
    about_open: bool,
    app_settings_open: bool,
    app_settings_tab: AppSettingsTab,
    import_review_open: bool,
    import_review_file: String,
    import_review_items: Vec<StagedImportItem>,
    import_review_selected_idx: usize,
    import_review_filter: String,
    start_maximized: bool,
    show_start_on_launch: bool,
    applied_initial_maximize: bool,

    // Theme & layout panels
    ui_theme: UiTheme,
    left_panel_open: bool,
    right_panel_open: bool,
    profiles_expanded: bool,
    printer_card_expanded: bool,
    filament_card_expanded: bool,
    browser_expanded: bool,
    process_tab: ProcessTab,

    // 3-pillar presets (OrcaSlicer V2.4.2 architecture) + persisted favorites
    printers: Vec<PrinterProfile>,
    factory_printers: Vec<PrinterProfile>,
    active_printer: usize,
    db_selected_printer: usize,
    favorite_printers: HashSet<String>,
    filaments: Vec<FilamentProfile>,
    factory_filaments: Vec<FilamentProfile>,
    active_filament: usize,
    db_selected_filament: usize,
    favorite_filaments: HashSet<String>,
    processes: Vec<ProcessProfile>,
    active_process: usize,

    // Viewport & preview state
    vp: ViewportSettings,

    // Calibration parameters
    cal_kind: CalibrationKind,
    cal_temp_start: f32,
    cal_temp_end: f32,
    cal_temp_step: f32,
    cal_pa_start: f32,
    cal_pa_end: f32,
    cal_pa_step: f32,
    cal_retr_start: f32,
    cal_retr_end: f32,
    cal_retr_step: f32,
    cal_vol_start: f32,
    cal_vol_end: f32,

    // Device state
    device: DevicePanelState,

    // Command search palette (Ctrl+K), Shortcuts overlay (? / F1), DB browser, and inline search filters
    command_palette_open: bool,
    command_query: String,
    shortcuts_open: bool,
    db_modal: Option<DbModalKind>,
    printer_settings_open: bool,
    printer_settings_tab: PrinterSettingsTab,
    printer_gcode_hook: usize,
    printer_copy_name: Option<String>,
    filament_settings_open: bool,
    filament_settings_tab: FilamentSettingsTab,
    filament_gcode_hook: usize,
    filament_copy_name: Option<String>,
    project_path: Option<PathBuf>,
    project_dirty: bool,
    process_project_only: bool,
    process_copy_name: Option<String>,
    pending_open_project: Option<PathBuf>,
    db_search: String,
    db_filter: String,
    printer_combo_search: String,
    filament_combo_search: String,
    settings_filter: String,

    // Status notification toast
    status_message: String,

    // Active background slicing job (never freezes the UI!)
    slice_job: Option<SliceJob>,

    // Screenshot automation state (--screenshot <file.png>)
    screenshot_path: Option<PathBuf>,
    frame_count: u32,
    screenshot_requested: bool,
    screenshot_saved: bool,
}

impl FerriSlicerApp {
    pub fn new(config: LaunchConfig) -> Self {
        let mut printers = PrinterProfile::presets();
        let mut filaments = FilamentProfile::presets();
        let mut processes = ProcessProfile::presets();
        let prefs = if config.screenshot_path.is_some() {
            AppPrefs::default()
        } else {
            PrinterProfile::load_overrides_into(&mut printers);
            FilamentProfile::load_overrides_into(&mut filaments);
            ProcessProfile::load_overrides_into(&mut processes);
            load_app_prefs()
        };
        let active_printer = prefs
            .last_printer
            .as_deref()
            .and_then(|key| {
                printers
                    .iter()
                    .position(|p| profile_key(&p.vendor, &p.name) == key)
            })
            .or_else(|| {
                printers
                    .iter()
                    .position(|p| p.vendor == "Bambu Lab" && p.name == "X1-Carbon")
            })
            .unwrap_or(0);
        let active_filament = prefs
            .last_filament
            .as_deref()
            .and_then(|key| {
                filaments
                    .iter()
                    .position(|f| profile_key(&f.vendor, &f.name) == key)
            })
            .or_else(|| {
                filaments
                    .iter()
                    .position(|f| f.vendor == "Generic" && f.name == "PLA")
            })
            .unwrap_or(0);
        let favorite_printers = prefs.favorite_printers;
        let favorite_filaments = prefs.favorite_filaments;
        let start_maximized = prefs.start_maximized;
        let show_start_on_launch = prefs.show_start_on_launch;
        let saved_ui_theme = prefs.ui_theme;
        let saved_vp_theme = prefs.viewport_theme;
        let active_process = 2; // 0.20mm Standard

        // Start with a clean EMPTY build plate (no auto-loaded example model!)
        let mut plate1 = PlateDocument::new_empty("Plate 1".to_string());
        let mut show_start_screen = if config.screenshot_path.is_some() {
            config.start_on_home
        } else {
            config.start_on_home && show_start_on_launch
        };
        let mut recent_files = if config.screenshot_path.is_some() {
            Vec::new()
        } else {
            load_recent_files()
        };
        let mut status_message = "Ready — open a model or pick a starter calibration sample".to_string();

        // If user passed an initial mesh on CLI, load it onto Plate 1 and skip Start screen.
        if let Some(ref mesh_path) = config.initial_mesh {
            if let Ok(mut mesh) = load_mesh_file(mesh_path) {
                mesh.fix_winding();
                let name = mesh_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imported_Mesh")
                    .to_string();
                let fmt = mesh_path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("MESH")
                    .to_ascii_uppercase();
                plate1.objects = vec![SceneObject {
                    id: 1,
                    name: name.clone(),
                    mesh,
                    transform: Transform::default(),
                    visible: true,
                    color: filaments[active_filament].color,
                    filament_slot: active_filament,
                }];
                plate1.selected_id = Some(1);
                plate1.next_obj_id = 2;
                let b = plate1.objects[0].world_bounds();
                plate1.camera.fit_bounds(b);
                show_start_screen = false;
                recent_files.retain(|r| r.path != *mesh_path);
                recent_files.insert(
                    0,
                    RecentEntry {
                        path: mesh_path.clone(),
                        name: name.clone(),
                        format: fmt,
                        date_label: "Today".to_string(),
                    },
                );
                save_recent_files(&recent_files);
                status_message = format!("Loaded '{name}'");
            }
        }

        let mut vp = ViewportSettings::default();
        if !plate1.objects.is_empty() {
            let initial_slice = slice_plate(
                &plate1.objects,
                &printers[active_printer],
                &filaments[active_filament],
                &processes[active_process],
                &plate1.calibration_hook,
            );
            let init_layers = initial_slice.layers.len();
            let init_ms = initial_slice.slice_duration_ms;
            let init_threads = initial_slice.threads_used;
            plate1.slice_result = Some(initial_slice);
            if init_layers > 0 {
                vp.current_layer = ((init_layers as f32) * 0.68) as usize;
            }
            status_message = format!(
                "Sliced {init_layers} layers in {init_ms:.1} ms ({init_threads} threads)"
            );
        }

        let initial_sample = config.initial_sample.clone();

        if config.screenshot_path.is_none() {
            if let Some(vt) = saved_vp_theme {
                vp.viewport_theme = vt;
            }
            vp.show_grid = prefs.show_grid;
            vp.show_rulers = prefs.show_rulers;
            vp.show_overhangs = prefs.show_overhangs;
            vp.show_build_cage = prefs.show_build_cage;
        }
        let initial_ui_theme = if config.screenshot_path.is_some() {
            config.initial_theme
        } else {
            saved_ui_theme.unwrap_or(config.initial_theme)
        };

        let mut app = Self {
            plates: vec![plate1],
            active_plate: 0,
            mode: config.initial_mode,
            show_start_screen,
            recent_files,
            sample_thumbs: Vec::new(),
            sample_thumbs_dark: None,
            about_open: false,
            app_settings_open: false,
            app_settings_tab: AppSettingsTab::General,
            import_review_open: false,
            import_review_file: String::new(),
            import_review_items: Vec::new(),
            import_review_selected_idx: 0,
            import_review_filter: String::new(),
            start_maximized,
            show_start_on_launch,
            applied_initial_maximize: false,
            ui_theme: initial_ui_theme,
            left_panel_open: true,
            right_panel_open: true,
            profiles_expanded: true,
            printer_card_expanded: false,
            filament_card_expanded: false,
            browser_expanded: true,
            process_tab: ProcessTab::Quality,
            printers,
            factory_printers: PrinterProfile::presets(),
            active_printer,
            db_selected_printer: active_printer,
            favorite_printers,
            filaments,
            factory_filaments: FilamentProfile::presets(),
            active_filament,
            db_selected_filament: active_filament,
            favorite_filaments,
            processes,
            active_process,
            vp,
            cal_kind: CalibrationKind::TempTower,
            cal_temp_start: 230.0,
            cal_temp_end: 190.0,
            cal_temp_step: 5.0,
            cal_pa_start: 0.0,
            cal_pa_end: 0.10,
            cal_pa_step: 0.005,
            cal_retr_start: 0.0,
            cal_retr_end: 2.0,
            cal_retr_step: 0.2,
            cal_vol_start: 5.0,
            cal_vol_end: 25.0,
            device: DevicePanelState::default(),
            command_palette_open: false,
            command_query: String::new(),
            shortcuts_open: false,
            db_modal: None,
            printer_settings_open: config.open_printer_settings,
            printer_settings_tab: PrinterSettingsTab::BasicInfo,
            printer_gcode_hook: 0,
            printer_copy_name: None,
            filament_settings_open: config.open_filament_settings,
            filament_settings_tab: FilamentSettingsTab::Filament,
            filament_gcode_hook: 0,
            filament_copy_name: None,
            project_path: None,
            project_dirty: false,
            process_project_only: false,
            process_copy_name: None,
            pending_open_project: None,
            db_search: String::new(),
            db_filter: "All".to_string(),
            printer_combo_search: String::new(),
            filament_combo_search: String::new(),
            settings_filter: String::new(),
            status_message,
            slice_job: None,
            screenshot_path: config.screenshot_path,
            frame_count: 0,
            screenshot_requested: false,
            screenshot_saved: false,
        };

        if let Some(sample_id) = initial_sample {
            app.load_starter_sample(&sample_id, config.initial_mode == WorkspaceMode::Preview);
        }
        app
    }

    fn load_path_into_plate(&mut self, path: &std::path::Path) {
        match load_mesh_file(path) {
            Ok(mut mesh) => {
                let flipped = mesh.fix_winding();
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Model")
                    .to_string();
                let fmt = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("MESH")
                    .to_ascii_uppercase();
                let color = self.filaments[self.active_filament].color;
                let fil_slot = self.active_filament;
                let plate = self.current_plate_mut();
                plate.push_undo();
                let id = plate.next_obj_id;
                plate.next_obj_id += 1;
                let obj = SceneObject {
                    id,
                    name: name.clone(),
                    mesh,
                    transform: Transform::default(),
                    visible: true,
                    color,
                    filament_slot: fil_slot,
                };
                let b = obj.world_bounds();
                plate.objects.push(obj);
                plate.selected_id = Some(id);
                plate.slice_result = None;
                plate.camera.fit_bounds(b);
                self.show_start_screen = false;
                self.mode = WorkspaceMode::Prepare;

                self.recent_files.retain(|r| r.path != path);
                self.recent_files.insert(
                    0,
                    RecentEntry {
                        path: path.to_path_buf(),
                        name: name.clone(),
                        format: fmt,
                        date_label: "Today".to_string(),
                    },
                );
                save_recent_files(&self.recent_files);

                self.status_message = if flipped {
                    format!("Imported '{name}' (auto-repaired inverted normals)")
                } else {
                    format!("Imported '{name}'")
                };
            }
            Err(err) => {
                self.status_message = format!("Import failed: {err}");
            }
        }
    }

    fn load_starter_sample(&mut self, sample_id: &str, switch_preview: bool) {
        let color = self.filaments[self.active_filament].color;
        let fil_slot = self.active_filament;
        let (name, mesh, hook) = match sample_id {
            "boat" => (
                "Benchmark_Boat.stl".to_string(),
                make_benchmark_boat(),
                CalibrationHook::None,
            ),
            "cube" => (
                "Calibration_Cube_20mm.stl".to_string(),
                make_calibration_cube(20.0),
                CalibrationHook::None,
            ),
            "temp" => (
                "TempTower_230-190C.stl".to_string(),
                make_temp_tower(6),
                CalibrationHook::TempTower {
                    start_temp: 230.0,
                    end_temp: 190.0,
                    step_temp: 5.0,
                    band_height_mm: 8.0,
                },
            ),
            "retraction" => (
                "Retraction_Tower.stl".to_string(),
                make_retraction_tower(32.0),
                CalibrationHook::Retraction {
                    start_mm: 0.0,
                    end_mm: 2.0,
                    step_mm: 0.2,
                    band_height_mm: 3.2,
                },
            ),
            "flow" => (
                "FlowRate_Pass1_Chips.stl".to_string(),
                make_flow_chips(9),
                CalibrationHook::None,
            ),
            "overhang" => (
                "Overhang_Test_35-65deg.stl".to_string(),
                make_overhang_test(),
                CalibrationHook::None,
            ),
            _ => (
                "Parametric_Bracket.stl".to_string(),
                make_parametric_bracket(),
                CalibrationHook::None,
            ),
        };

        let plate = self.current_plate_mut();
        plate.push_undo();
        let obj = SceneObject {
            id: 1,
            name: name.clone(),
            mesh,
            transform: Transform::default(),
            visible: true,
            color,
            filament_slot: fil_slot,
        };
        let b = obj.world_bounds();
        plate.objects = vec![obj];
        plate.selected_id = Some(1);
        plate.next_obj_id = 2;
        plate.calibration_hook = hook;
        plate.camera.fit_bounds(b);
        self.show_start_screen = false;
        self.run_slice(switch_preview);
        if !switch_preview {
            self.mode = WorkspaceMode::Prepare;
        }
        self.status_message = format!("Loaded starter sample '{name}'");
    }

    fn current_plate(&self) -> &PlateDocument {
        &self.plates[self.active_plate]
    }

    fn current_plate_mut(&mut self) -> &mut PlateDocument {
        &mut self.plates[self.active_plate]
    }

    fn persist_prefs(&self) {
        if self.screenshot_path.is_some() {
            return;
        }
        let last_printer = self
            .printers
            .get(self.active_printer)
            .map(|p| profile_key(&p.vendor, &p.name));
        let last_filament = self
            .filaments
            .get(self.active_filament)
            .map(|f| profile_key(&f.vendor, &f.name));
        save_app_prefs(&AppPrefs {
            last_printer,
            last_filament,
            favorite_printers: self.favorite_printers.clone(),
            favorite_filaments: self.favorite_filaments.clone(),
            start_maximized: self.start_maximized,
            show_start_on_launch: self.show_start_on_launch,
            ui_theme: Some(self.ui_theme),
            viewport_theme: Some(self.vp.viewport_theme),
            show_grid: self.vp.show_grid,
            show_rulers: self.vp.show_rulers,
            show_overhangs: self.vp.show_overhangs,
            show_build_cage: self.vp.show_build_cage,
        });
    }

    fn persist_printer_overrides(&self) {
        if self.screenshot_path.is_some() {
            return;
        }
        PrinterProfile::save_overrides(&self.printers);
    }

    fn persist_filament_overrides(&self) {
        if self.screenshot_path.is_some() {
            return;
        }
        FilamentProfile::save_overrides(&self.filaments);
    }

    fn persist_process_overrides(&self) {
        if self.screenshot_path.is_some() {
            return;
        }
        ProcessProfile::save_overrides(&self.processes);
    }

    fn serialize_project_metadata(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::from("# FerriSlicer 3MF Project Metadata\n");
        let p = &self.printers[self.active_printer];
        let f = &self.filaments[self.active_filament];
        let proc = &self.processes[self.active_process];
        let _ = writeln!(out, "\n[project]");
        let _ = writeln!(out, "printer={}|{}", p.vendor, p.name);
        let _ = writeln!(out, "filament={}|{}", f.vendor, f.name);
        let _ = writeln!(out, "process_name={}", proc.name);

        let _ = writeln!(out, "\n[process]");
        proc.serialize_fields(&mut out);

        for (idx, obj) in self.current_plate().objects.iter().enumerate() {
            let _ = writeln!(out, "\n[object:{idx}]");
            let _ = writeln!(out, "name={}", obj.name);
            let _ = writeln!(
                out,
                "pos={},{},{}",
                obj.transform.position.x, obj.transform.position.y, obj.transform.position.z
            );
            let _ = writeln!(
                out,
                "rot={},{},{}",
                obj.transform.rotation_deg.x,
                obj.transform.rotation_deg.y,
                obj.transform.rotation_deg.z
            );
            let _ = writeln!(
                out,
                "scale={},{},{}",
                obj.transform.scale.x, obj.transform.scale.y, obj.transform.scale.z
            );
            let _ = writeln!(out, "color={},{},{}", obj.color[0], obj.color[1], obj.color[2]);
            let _ = writeln!(out, "visible={}", obj.visible);
        }
        out
    }

    /// Save the active project (meshes + transforms + project process settings) as a standard `.3mf`.
    fn save_project_dialog(&mut self, force_save_as: bool) -> bool {
        let target_path = if !force_save_as {
            self.project_path.clone()
        } else {
            None
        };
        let path = match target_path {
            Some(p) => Some(p),
            None => {
                let default_name = self
                    .current_plate()
                    .objects
                    .first()
                    .map(|o| {
                        let stem = o.name.rsplit_once('.').map_or(o.name.as_str(), |(s, _)| s);
                        format!("{stem}.3mf")
                    })
                    .unwrap_or_else(|| "project.3mf".to_string());
                rfd::FileDialog::new()
                    .set_title("Save FerriSlicer Project (.3mf)")
                    .set_file_name(&default_name)
                    .add_filter("3MF Project (*.3mf)", &["3mf", "3MF"])
                    .save_file()
            }
        };
        let Some(mut path) = path else {
            return false;
        };
        if path.extension().is_none() {
            path.set_extension("3mf");
        }
        let meta = self.serialize_project_metadata();
        let objects = self.current_plate().objects.clone();
        match save_project_3mf(&path, &objects, &meta) {
            Ok(()) => {
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project.3mf")
                    .to_string();
                self.project_path = Some(path.clone());
                self.project_dirty = false;
                self.recent_files.retain(|r| r.path != path);
                self.recent_files.insert(
                    0,
                    RecentEntry {
                        path,
                        name: name.clone(),
                        format: "3MF".to_string(),
                        date_label: "Today".to_string(),
                    },
                );
                self.recent_files.truncate(10);
                save_recent_files(&self.recent_files);
                self.status_message = format!("Saved project '{name}'");
                true
            }
            Err(err) => {
                self.status_message = format!("Failed to save 3MF project: {err}");
                false
            }
        }
    }

    fn open_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Open 3MF Project (starts new project)")
            .add_filter("3MF Project (*.3mf)", &["3mf", "3MF"])
            .pick_file()
        {
            self.request_open_project_3mf(path);
        }
    }

    fn request_open_project_3mf(&mut self, path: PathBuf) {
        if self.project_dirty && !self.current_plate().objects.is_empty() {
            self.pending_open_project = Some(path);
        } else {
            self.open_project_3mf_now(&path);
        }
    }

    fn open_project_3mf_now(&mut self, path: &std::path::Path) {
        match load_project_3mf(path) {
            Ok(mut proj) => {
                let file_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project.3mf")
                    .to_string();
                let mut loaded_process: Option<(String, ProcessProfile)> = None;
                let mut loaded_printer_key: Option<String> = None;
                let mut loaded_filament_key: Option<String> = None;

                if let Some(ref ini) = proj.metadata_ini {
                    let mut section = String::new();
                    let mut proc_name = self.processes[self.active_process].name.clone();
                    let mut proc_cfg = ProcessProfile::presets().remove(2);
                    let mut has_process = false;

                    for raw_line in ini.lines() {
                        let line = raw_line.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                            section = sec.to_string();
                            continue;
                        }
                        let Some((k, v)) = line.split_once('=') else { continue };
                        if section == "project" {
                            match k {
                                "printer" => loaded_printer_key = Some(v.to_string()),
                                "filament" => loaded_filament_key = Some(v.to_string()),
                                "process_name" => proc_name = v.to_string(),
                                _ => {}
                            }
                        } else if section == "process" {
                            has_process = true;
                            proc_cfg.apply_field(k, v);
                        } else if let Some(idx_s) = section.strip_prefix("object:") {
                            if let Ok(idx) = idx_s.parse::<usize>() {
                                if let Some(obj) = proj.objects.get_mut(idx) {
                                    match k {
                                        "name" => obj.name = v.to_string(),
                                        "pos" => {
                                            let nums: Vec<f32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
                                            if nums.len() == 3 {
                                                obj.transform.position = Vec3::new(nums[0], nums[1], nums[2]);
                                            }
                                        }
                                        "rot" => {
                                            let nums: Vec<f32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
                                            if nums.len() == 3 {
                                                obj.transform.rotation_deg = Vec3::new(nums[0], nums[1], nums[2]);
                                            }
                                        }
                                        "scale" => {
                                            let nums: Vec<f32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
                                            if nums.len() == 3 {
                                                obj.transform.scale = Vec3::new(nums[0], nums[1], nums[2]);
                                            }
                                        }
                                        "color" => {
                                            let nums: Vec<u8> = v.split(',').filter_map(|s| s.parse().ok()).collect();
                                            if nums.len() == 3 {
                                                obj.color = [nums[0], nums[1], nums[2]];
                                            }
                                        }
                                        "visible" => {
                                            if let Ok(b) = v.parse() {
                                                obj.visible = b;
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                    if has_process {
                        proc_cfg.name = proc_name.clone();
                        loaded_process = Some((proc_name, proc_cfg));
                    }
                }

                // Restore active printer & filament if present in project metadata
                if let Some(ref key) = loaded_printer_key {
                    if let Some(idx) = self
                        .printers
                        .iter()
                        .position(|p| profile_key(&p.vendor, &p.name) == *key)
                    {
                        self.active_printer = idx;
                    }
                }
                if let Some(ref key) = loaded_filament_key {
                    if let Some(idx) = self
                        .filaments
                        .iter()
                        .position(|f| profile_key(&f.vendor, &f.name) == *key)
                    {
                        self.active_filament = idx;
                    }
                }
                // Restore project process settings (project-scoped without overwriting global defaults)
                if let Some((pname, pcfg)) = loaded_process {
                    if let Some(idx) = self.processes.iter().position(|p| p.name == pname) {
                        self.active_process = idx;
                        let differs_global = self.processes[idx].differs_from(&pcfg);
                        self.processes[idx] = pcfg;
                        self.process_project_only = differs_global;
                    } else {
                        self.processes.push(pcfg);
                        self.active_process = self.processes.len() - 1;
                        self.process_project_only = true;
                    }
                } else {
                    self.process_project_only = false;
                }

                // Start fresh project plate
                let mut plate = PlateDocument::new_empty(file_name.clone());
                let fil_col = self.filaments[self.active_filament].color;
                let has_meta = proj.metadata_ini.is_some();
                for obj in &mut proj.objects {
                    if !has_meta {
                        obj.color = fil_col;
                    }
                    obj.filament_slot = self.active_filament;
                }
                plate.next_obj_id = proj.objects.len() + 1;
                plate.selected_id = proj.objects.first().map(|o| o.id);
                plate.objects = proj.objects;
                if let Some(first) = plate.objects.first() {
                    plate.camera.fit_bounds(first.world_bounds());
                }
                let obj_count = plate.objects.len();
                self.plates = vec![plate];
                self.active_plate = 0;
                self.project_path = Some(path.to_path_buf());
                self.project_dirty = false;
                self.show_start_screen = false;
                self.mode = WorkspaceMode::Prepare;

                self.recent_files.retain(|r| r.path != path);
                self.recent_files.insert(
                    0,
                    RecentEntry {
                        path: path.to_path_buf(),
                        name: file_name.clone(),
                        format: "3MF".to_string(),
                        date_label: "Today".to_string(),
                    },
                );
                self.recent_files.truncate(10);
                save_recent_files(&self.recent_files);
                self.status_message = format!("Opened 3MF project '{file_name}' ({obj_count} objects)");
            }
            Err(err) => {
                self.status_message = format!("Failed to open 3MF project: {err}");
            }
        }
    }

    fn run_slice(&mut self, switch_to_preview: bool) {
        // Cancel any previous in-flight slice job cleanly
        if let Some(prev) = self.slice_job.take() {
            prev.progress.cancel.store(true, Ordering::Relaxed);
        }

        let printer = self.printers[self.active_printer].clone();
        let filament = self.filaments[self.active_filament].clone();
        let process = self.processes[self.active_process].clone();
        let plate_idx = self.active_plate;

        // Deterministic synchronous path only for headless --screenshot automation
        if self.screenshot_path.is_some() {
            let plate = &mut self.plates[plate_idx];
            let res = slice_plate(
                &plate.objects,
                &printer,
                &filament,
                &process,
                &plate.calibration_hook,
            );
            self.apply_slice_result(plate_idx, res, switch_to_preview);
            return;
        }

        let plate = &self.plates[plate_idx];
        if plate.objects.is_empty() {
            self.status_message = "Plate is empty — load or add a 3D model first".to_string();
            return;
        }

        let objects = plate.objects.clone();
        let hook = plate.calibration_hook.clone();
        let progress = SliceProgress::new();
        let worker_progress = progress.clone();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let res = slice_plate_with_progress(
                &objects,
                &printer,
                &filament,
                &process,
                &hook,
                &worker_progress,
            );
            let _ = tx.send(res);
        });

        self.slice_job = Some(SliceJob {
            plate_idx,
            switch_to_preview,
            progress,
            rx,
            started_at: Instant::now(),
        });
        self.status_message = "Slicing in background...".to_string();
    }

    fn apply_slice_result(
        &mut self,
        plate_idx: usize,
        res: SliceResult,
        switch_to_preview: bool,
    ) {
        let layer_count = res.layers.len();
        self.status_message = format!(
            "Sliced {layer_count} layers in {:.1} ms ({} threads) • {} • {:.1} g",
            res.slice_duration_ms,
            res.threads_used,
            SliceResult::format_duration(res.total_time_s),
            res.total_filament_g
        );
        if plate_idx < self.plates.len() {
            if plate_idx == self.active_plate {
                if layer_count > 0 {
                    self.vp.current_layer = layer_count - 1;
                    self.vp.current_move_frac = 1.0;
                } else {
                    self.vp.current_layer = 0;
                }
            }
            self.plates[plate_idx].slice_result = Some(res);
        }
        if switch_to_preview {
            self.mode = WorkspaceMode::Preview;
        }
    }

    fn poll_slice_job(&mut self, ctx: &egui::Context) {
        let finished = if let Some(job) = &self.slice_job {
            match job.rx.try_recv() {
                Ok(res) => Some((job.plate_idx, job.switch_to_preview, res)),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(33));
                    None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some((job.plate_idx, job.switch_to_preview, None))
                }
            }
        } else {
            None
        };

        if let Some((plate_idx, switch_to_preview, maybe_res)) = finished {
            self.slice_job = None;
            if let Some(res) = maybe_res {
                self.apply_slice_result(plate_idx, res, switch_to_preview);
            } else {
                self.status_message = "Slicing cancelled".to_string();
            }
            ctx.request_repaint();
        }
    }

    fn draw_slicing_progress_overlay(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        let Some(job) = &self.slice_job else {
            return;
        };
        let frac = job.progress.fraction();
        let done = job.progress.completed_layers.load(Ordering::Relaxed);
        let total = job.progress.total_layers.load(Ordering::Relaxed);
        let stage = job.progress.stage_label();
        let elapsed = job.started_at.elapsed().as_secs_f32();
        let mut cancel_clicked = false;

        egui::Area::new(egui::Id::new("slicing_progress_hud"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, vec2(0.0, 92.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 10))
                    .shadow(egui::Shadow {
                        offset: [0, 4],
                        blur: 14,
                        spread: 0,
                        color: Color32::from_black_alpha(110),
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(320.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                RichText::new(stage)
                                    .size(13.5)
                                    .strong()
                                    .color(tokens.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Cancel")
                                                .size(12.0)
                                                .color(tokens.danger),
                                        )
                                        .fill(tokens.bg_input)
                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                        .corner_radius(CornerRadius::same(4)),
                                    )
                                    .clicked()
                                {
                                    cancel_clicked = true;
                                }
                            });
                        });
                        ui.add_space(5.0);
                        ui.add(
                            egui::ProgressBar::new(frac)
                                .desired_height(8.0)
                                .animate(true),
                        );
                        ui.add_space(3.0);
                        let detail = if total > 0 {
                            format!(
                                "{:.0}%  •  {done} / {total} layers  •  {elapsed:.1}s",
                                frac * 100.0
                            )
                        } else {
                            format!("{:.0}%  •  {elapsed:.1}s", frac * 100.0)
                        };
                        ui.label(
                            RichText::new(detail)
                                .size(11.5)
                                .monospace()
                                .color(tokens.text_muted),
                        );
                    });
            });

        if cancel_clicked {
            if let Some(job) = &self.slice_job {
                job.progress.cancel.store(true, Ordering::Relaxed);
            }
            self.status_message = "Cancelling slice...".to_string();
        }
    }

    fn import_orca_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Import External Slicer Config (OrcaSlicer, Bambu Studio, PrusaSlicer, SuperSlicer)")
            .add_filter(
                "Slicer Configs (.orca_printer, .orca_filament, .bbsflmt, .json, .ini)",
                &["orca_printer", "orca_filament", "bbsflmt", "json", "JSON", "ini", "INI"],
            )
            .pick_file()
        {
            match stage_external_config_file(
                &path,
                &self.printers,
                &self.filaments,
                &self.processes,
                self.active_printer,
                self.active_filament,
                self.active_process,
            ) {
                Ok(items) => {
                    self.import_review_file = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("config")
                        .to_string();
                    self.import_review_items = items;
                    self.import_review_selected_idx = 0;
                    self.import_review_filter.clear();
                    self.app_settings_open = false;
                    self.import_review_open = true;
                    self.status_message = format!(
                        "Loaded {} preset(s) from '{}' — review & confirm import",
                        self.import_review_items.len(),
                        self.import_review_file
                    );
                }
                Err(err) => {
                    self.status_message = format!("Config import failed: {err}");
                }
            }
        }
    }

    fn import_mesh_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Import 3D Geometry into Current Plate")
            .add_filter("3D Models (STL, 3MF, OBJ)", &["stl", "STL", "3mf", "3MF", "obj", "OBJ"])
            .pick_file()
        {
            let is_3mf = path
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("3mf"));
            if is_3mf {
                // Importing a 3MF adds ONLY its geometry objects into the current plate
                // without resetting the active project or changing process/printer settings.
                match load_project_3mf(&path) {
                    Ok(proj) => {
                        let color = self.filaments[self.active_filament].color;
                        let fil_slot = self.active_filament;
                        let count = proj.objects.len();
                        let plate = self.current_plate_mut();
                        plate.push_undo();
                        let mut last_id = None;
                        for mut obj in proj.objects {
                            let id = plate.next_obj_id;
                            plate.next_obj_id += 1;
                            obj.id = id;
                            obj.color = color;
                            obj.filament_slot = fil_slot;
                            plate.objects.push(obj);
                            last_id = Some(id);
                        }
                        if let Some(id) = last_id {
                            plate.selected_id = Some(id);
                        }
                        plate.slice_result = None;
                        self.project_dirty = true;
                        self.show_start_screen = false;
                        self.mode = WorkspaceMode::Prepare;
                        let name = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("model.3mf");
                        self.status_message = format!(
                            "Imported {count} object(s) from '{name}' into current plate"
                        );
                    }
                    Err(err) => {
                        self.status_message = format!("Failed to import 3MF geometry: {err}");
                    }
                }
            } else {
                self.load_path_into_plate(&path);
                self.project_dirty = true;
            }
        }
    }

    fn export_gcode_dialog(&mut self) {
        if self.current_plate().slice_result.is_none() {
            let printer = self.printers[self.active_printer].clone();
            let filament = self.filaments[self.active_filament].clone();
            let process = self.processes[self.active_process].clone();
            let plate_idx = self.active_plate;
            let res = slice_plate(
                &self.plates[plate_idx].objects,
                &printer,
                &filament,
                &process,
                &self.plates[plate_idx].calibration_hook,
            );
            self.apply_slice_result(plate_idx, res, false);
        }
        let plate = self.current_plate();
        let duration_s = plate
            .slice_result
            .as_ref()
            .map_or(0.0, |s| s.total_time_s);
        let first_obj_name = plate.objects.first().map(|o| o.name.as_str());
        let default_name = suggested_gcode_filename(
            &plate.title,
            first_obj_name,
            duration_s,
            &self.filaments[self.active_filament].material,
        );
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Export G-code")
            .set_file_name(&default_name)
            .add_filter("G-code", &["gcode", "gco", "g"])
            .save_file()
        {
            if let Some(slice) = &self.current_plate().slice_result {
                let printer = &self.printers[self.active_printer];
                let thumbs = render_plate_gcode_thumbnails(&self.current_plate().objects, printer);
                let gcode = generate_full_gcode_with_thumbnails(
                    slice,
                    printer,
                    &self.filaments[self.active_filament],
                    &self.processes[self.active_process],
                    &thumbs,
                );
                let flavor_lbl = printer.gcode_flavor.label();
                let thumb_lbl = printer.thumbnail_summary();
                match std::fs::write(&path, gcode) {
                    Ok(()) => {
                        self.status_message = format!(
                            "Exported {} G-code ({thumb_lbl} PNG thumbnails) -> {}",
                            flavor_lbl,
                            path.file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("output.gcode")
                        );
                    }
                    Err(e) => {
                        self.status_message = format!("Export error: {e}");
                    }
                }
            }
        }
    }

    fn add_primitive(&mut self, kind: &str) {
        let color = self.filaments[self.active_filament].color;
        let fil_slot = self.active_filament;
        let (name, mesh) = match kind {
            "cube" => ("Calibration_Cube_20mm".to_string(), make_calibration_cube(20.0)),
            "cylinder" => ("Flange_Ring_32mm".to_string(), make_cylinder_part(16.0, 24.0)),
            _ => ("Parametric_Bracket".to_string(), make_parametric_bracket()),
        };
        let plate = self.current_plate_mut();
        plate.push_undo();
        let id = plate.next_obj_id;
        plate.next_obj_id += 1;
        let offset_x = ((plate.objects.len() as f32) * 32.0) % 120.0 - 20.0;
        let mut transform = Transform::default();
        if !plate.objects.is_empty() {
            transform.position.x = offset_x;
        }
        plate.objects.push(SceneObject {
            id,
            name: name.clone(),
            mesh,
            transform,
            visible: true,
            color,
            filament_slot: fil_slot,
        });
        plate.selected_id = Some(id);
        plate.slice_result = None;
        self.status_message = format!("Added {name}");
    }

    fn auto_arrange(&mut self) {
        let plate = self.current_plate_mut();
        if plate.objects.is_empty() {
            return;
        }
        plate.push_undo();
        let count = plate.objects.len();
        let cols = (count as f32).sqrt().ceil() as usize;
        let spacing = 72.0_f32;
        for (i, obj) in plate.objects.iter_mut().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let cx = (col as f32 - (cols.saturating_sub(1) as f32) * 0.5) * spacing;
            let rows = count.div_ceil(cols);
            let cy = (row as f32 - (rows.saturating_sub(1) as f32) * 0.5) * spacing;
            obj.transform.position = Vec3::new(cx, cy, 0.0);
        }
        plate.slice_result = None;
        self.status_message = format!("Auto-arranged {count} object(s) on build plate");
    }

    fn auto_orient_selected(&mut self) {
        let plate_size = self.printers[self.active_printer].build_volume;
        let overhang_deg = self.processes[self.active_process].overhang_threshold_deg;
        let plate = &mut self.plates[self.active_plate];
        if plate.objects.is_empty() {
            self.status_message = "No object on plate to orient".to_string();
            return;
        }
        let target_id = plate
            .selected_id
            .or_else(|| plate.objects.first().map(|o| o.id));
        let Some(id) = target_id else {
            return;
        };
        plate.push_undo();
        if let Some(obj) = plate.objects.iter_mut().find(|o| o.id == id) {
            let (rot, contact, overhang) = obj.auto_orient_and_fit(plate_size, overhang_deg);
            let name = obj.name.clone();
            plate.slice_result = None;
            self.status_message = format!(
                "Auto-oriented '{name}' ({:.0}°, {:.0}°, {:.0}°) • Bed contact: {:.0} mm² • Overhang: {:.0} mm²",
                rot.x, rot.y, rot.z, contact, overhang
            );
        }
    }

    fn generate_calibration(&mut self) {
        let color = self.filaments[self.active_filament].color;
        let (name, mesh, hook) = match self.cal_kind {
            CalibrationKind::TempTower => {
                let steps = (((self.cal_temp_start - self.cal_temp_end).abs()
                    / self.cal_temp_step.max(1.0))
                .round() as usize
                    + 1)
                .clamp(3, 10);
                (
                    format!("TempTower_{:.0}-{:.0}C", self.cal_temp_start, self.cal_temp_end),
                    make_temp_tower(steps),
                    CalibrationHook::TempTower {
                        start_temp: self.cal_temp_start,
                        end_temp: self.cal_temp_end,
                        step_temp: self.cal_temp_step,
                        band_height_mm: 8.0,
                    },
                )
            }
            CalibrationKind::FlowPass1 => (
                "FlowRate_Pass1_Chips".to_string(),
                make_flow_chips(9),
                CalibrationHook::None,
            ),
            CalibrationKind::PressureAdvance => (
                format!("PA_Tower_{:.3}-{:.3}", self.cal_pa_start, self.cal_pa_end),
                make_pa_tower(36.0),
                CalibrationHook::PressureAdvance {
                    start_pa: self.cal_pa_start,
                    end_pa: self.cal_pa_end,
                    step_pa: self.cal_pa_step,
                    band_height_mm: 4.0,
                },
            ),
            CalibrationKind::Retraction => (
                format!("Retraction_{:.1}-{:.1}mm", self.cal_retr_start, self.cal_retr_end),
                make_retraction_tower(32.0),
                CalibrationHook::Retraction {
                    start_mm: self.cal_retr_start,
                    end_mm: self.cal_retr_end,
                    step_mm: self.cal_retr_step,
                    band_height_mm: 3.2,
                },
            ),
            CalibrationKind::MaxVolumetric => (
                format!("Volumetric_{:.0}-{:.0}mm3s", self.cal_vol_start, self.cal_vol_end),
                make_volumetric_test(30.0),
                CalibrationHook::VolumetricSpeed {
                    start_mm3_s: self.cal_vol_start,
                    end_mm3_s: self.cal_vol_end,
                    band_height_mm: 3.0,
                },
            ),
        };

        let fil_slot = self.active_filament;
        let plate = self.current_plate_mut();
        plate.push_undo();
        let obj = SceneObject {
            id: 1,
            name,
            mesh,
            transform: Transform::default(),
            visible: true,
            color,
            filament_slot: fil_slot,
        };
        let b = obj.world_bounds();
        plate.objects = vec![obj];
        plate.selected_id = Some(1);
        plate.next_obj_id = 2;
        plate.calibration_hook = hook;
        plate.camera.fit_bounds(b);
        self.run_slice(true);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Escape closes any open modal dialog first; otherwise exits the Start screen back to the active plate.
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.command_palette_open
                || self.shortcuts_open
                || self.db_modal.is_some()
                || self.about_open
                || self.app_settings_open
            {
                self.command_palette_open = false;
                self.shortcuts_open = false;
                self.db_modal = None;
                self.about_open = false;
                self.app_settings_open = false;
            } else if self.show_start_screen {
                self.show_start_screen = false;
            }
            return;
        }

        // Global Ctrl/Cmd shortcuts work even while focus is inside most panels.
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Comma)) {
            self.app_settings_open = !self.app_settings_open;
            if self.app_settings_open {
                self.app_settings_tab = AppSettingsTab::General;
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::K)) {
            self.command_palette_open = !self.command_palette_open;
            self.command_query.clear();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            if self.app_settings_open && self.app_settings_tab == AppSettingsTab::Help {
                self.app_settings_open = false;
            } else {
                self.app_settings_open = true;
                self.app_settings_tab = AppSettingsTab::Help;
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::O)) {
            self.open_project_dialog();
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::S)) {
            self.save_project_dialog(ctx.input(|i| i.modifiers.shift));
            return;
        }
        if ctx.input(|i| i.modifiers.command && (i.key_pressed(Key::I) || i.key_pressed(Key::O))) {
            self.import_mesh_dialog();
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::R)) {
            self.run_slice(true);
            return;
        }
        if ctx.input(|i| i.modifiers.command && (i.key_pressed(Key::G) || i.key_pressed(Key::E))) {
            self.export_gcode_dialog();
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::N)) {
            if self.plates.len() < 8 {
                let n = self.plates.len() + 1;
                self.plates.push(PlateDocument::new_empty(format!("Plate {n}")));
                self.active_plate = self.plates.len() - 1;
                self.show_start_screen = false;
                self.mode = WorkspaceMode::Prepare;
                self.status_message = format!("Created empty Plate {n}");
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(Key::Z)) {
            if self.current_plate_mut().redo() {
                self.status_message = "Redid plate change".to_string();
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) {
            if self.current_plate_mut().undo() {
                self.status_message = "Undid last plate change".to_string();
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Y)) {
            if self.current_plate_mut().redo() {
                self.status_message = "Redid plate change".to_string();
            }
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::D)) {
            let plate = self.current_plate_mut();
            if let Some(sel_id) = plate.selected_id {
                if let Some(idx) = plate.objects.iter().position(|o| o.id == sel_id) {
                    let dims = plate.objects[idx].world_bounds().size();
                    plate.push_undo();
                    let mut copy = plate.objects[idx].clone();
                    copy.id = plate.next_obj_id;
                    plate.next_obj_id += 1;
                    copy.name = format!("{}_copy", copy.name);
                    copy.transform.position.x += dims.x.max(20.0) + 12.0;
                    plate.selected_id = Some(copy.id);
                    plate.objects.push(copy);
                    plate.slice_result = None;
                    self.status_message = "Duplicated selected object (Ctrl+D)".to_string();
                }
            }
            return;
        }

        // Single-key CAD / Slicer shortcuts (disabled while typing into a text input, modal, or Start screen).
        if ctx.wants_keyboard_input()
            || self.command_palette_open
            || self.db_modal.is_some()
            || self.about_open
            || self.show_start_screen
        {
            return;
        }

        let (key_question, shift, cmd_or_alt) = ctx.input(|i| {
            let q = i.events.iter().any(|ev| matches!(ev, egui::Event::Text(t) if t == "?"));
            (q, i.modifiers.shift, i.modifiers.command || i.modifiers.alt)
        });
        if key_question {
            self.shortcuts_open = !self.shortcuts_open;
            return;
        }
        if cmd_or_alt {
            return;
        }

        // Workspace mode switching (1..4) and Shift camera snaps
        if shift {
            if ctx.input(|i| i.key_pressed(Key::Num1)) {
                self.current_plate_mut().camera.snap_front();
                self.status_message = "Camera: Front view (Shift+1)".to_string();
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Num3)) {
                self.current_plate_mut().camera.snap_right();
                self.status_message = "Camera: Right view (Shift+3)".to_string();
                return;
            }
        } else {
            if ctx.input(|i| i.key_pressed(Key::Num1)) {
                self.mode = WorkspaceMode::Prepare;
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Num2)) {
                self.mode = WorkspaceMode::Preview;
                if self.current_plate().slice_result.is_none() {
                    self.run_slice(false);
                }
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Num3)) {
                self.mode = WorkspaceMode::Calibration;
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Num4)) {
                self.mode = WorkspaceMode::Device;
                return;
            }
        }

        // Camera & viewport shortcuts (SolidCraft-style)
        if ctx.input(|i| i.key_pressed(Key::Num0)) {
            self.current_plate_mut().camera.snap_iso();
            self.status_message = "Camera: Isometric view (0)".to_string();
        } else if ctx.input(|i| i.key_pressed(Key::Num7)) {
            self.current_plate_mut().camera.snap_top();
            self.status_message = "Camera: Top view (7)".to_string();
        } else if ctx.input(|i| i.key_pressed(Key::F)) {
            let plate = self.current_plate_mut();
            let mut b = Bounds::empty();
            for o in plate.objects.iter().filter(|o| o.visible) {
                let ob = o.world_bounds();
                b.expand(ob.min);
                b.expand(ob.max);
            }
            if b.min.is_finite() {
                plate.camera.fit_bounds(b);
            }
            self.status_message = "Camera: Fit to plate (F)".to_string();
        } else if ctx.input(|i| i.key_pressed(Key::P)) {
            let ortho = &mut self.current_plate_mut().camera.orthographic;
            *ortho = !*ortho;
            self.status_message = if *ortho {
                "Projection: Orthographic (P)".to_string()
            } else {
                "Projection: Perspective (P)".to_string()
            };
        } else if ctx.input(|i| i.key_pressed(Key::W)) {
            self.vp.render_style = self.vp.render_style.next();
            self.status_message = format!("Viewport style: {} (W)", self.vp.render_style.label());
        } else if ctx.input(|i| i.key_pressed(Key::G)) {
            self.vp.show_grid = !self.vp.show_grid;
        } else if ctx.input(|i| i.key_pressed(Key::O)) {
            self.vp.show_overhangs = !self.vp.show_overhangs;
        } else if ctx.input(|i| i.key_pressed(Key::B)) {
            self.left_panel_open = !self.left_panel_open;
        } else if ctx.input(|i| i.key_pressed(Key::I)) {
            self.right_panel_open = !self.right_panel_open;
        } else if ctx.input(|i| i.key_pressed(Key::T)) {
            self.ui_theme = self.ui_theme.toggle();
        } else if ctx.input(|i| i.key_pressed(Key::A)) {
            self.auto_arrange();
        } else if ctx.input(|i| i.key_pressed(Key::C)) {
            let plate = self.current_plate_mut();
            if let Some(id) = plate.selected_id {
                plate.push_undo();
                if let Some(obj) = plate.objects.iter_mut().find(|o| o.id == id) {
                    obj.transform.position = Vec3::ZERO;
                }
                plate.slice_result = None;
                self.status_message = "Centered selected object (C)".to_string();
            }
        } else if ctx.input(|i| i.key_pressed(Key::R)) {
            let plate = self.current_plate_mut();
            if let Some(id) = plate.selected_id {
                plate.push_undo();
                if let Some(obj) = plate.objects.iter_mut().find(|o| o.id == id) {
                    obj.transform.rotation_deg.z = (obj.transform.rotation_deg.z + 90.0) % 360.0;
                }
                plate.slice_result = None;
                self.status_message = "Rotated object +90° Z (R)".to_string();
            }
        } else if ctx.input(|i| i.key_pressed(Key::S)) {
            let sup = &mut self.processes[self.active_process].enable_support;
            *sup = !*sup;
            let on = *sup;
            self.current_plate_mut().slice_result = None;
            self.status_message = if on {
                "Supports enabled (S)".to_string()
            } else {
                "Supports disabled (S)".to_string()
            };
        } else if ctx.input(|i| i.key_pressed(Key::H)) {
            let plate = self.current_plate_mut();
            if let Some(id) = plate.selected_id {
                if let Some(obj) = plate.objects.iter_mut().find(|o| o.id == id) {
                    obj.visible = !obj.visible;
                }
                plate.slice_result = None;
            }
        } else if ctx.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
            let plate = self.current_plate_mut();
            if let Some(id) = plate.selected_id {
                plate.push_undo();
                plate.objects.retain(|o| o.id != id);
                plate.selected_id = plate.objects.first().map(|o| o.id);
                plate.slice_result = None;
                self.status_message = "Removed selected object (Del)".to_string();
            }
        } else if self.mode == WorkspaceMode::Preview {
            let max_l = self
                .current_plate()
                .slice_result
                .as_ref()
                .map_or(0, |s| s.layers.len().saturating_sub(1));
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                self.vp.playing = !self.vp.playing;
            } else if ctx.input(|i| i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::CloseBracket)) {
                self.vp.current_layer = (self.vp.current_layer + 1).min(max_l);
            } else if ctx.input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::OpenBracket)) {
                self.vp.current_layer = self.vp.current_layer.saturating_sub(1);
            }
        }
    }

    fn handle_screenshot_lifecycle(&mut self, ctx: &egui::Context) {
        let Some(target_path) = self.screenshot_path.clone() else {
            return;
        };

        // Always keep rendering continuously so unfocused Wayland/X11/Windows frames advance.
        ctx.request_repaint();
        self.frame_count = self.frame_count.saturating_add(1);

        // Check if egui delivered the captured ColorImage event.
        let mut captured: Option<std::sync::Arc<egui::ColorImage>> = None;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    captured = Some(image.clone());
                }
            }
        });

        if let Some(img) = captured {
            if let Err(err) = save_color_image_png(&target_path, &img) {
                eprintln!("Failed to save screenshot PNG: {err}");
            }
            self.screenshot_saved = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        // Request screenshot after ~120 warm frames so fonts, layout, and 3D scene are fully settled.
        if !self.screenshot_requested && self.frame_count >= 120 {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        } else if self.screenshot_requested && self.frame_count >= 180 && !self.screenshot_saved {
            // Safety fallback so headless/uncooperative drivers never hang indefinitely.
            eprintln!("Screenshot event timed out after 180 frames; closing.");
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

fn save_color_image_png(path: &PathBuf, img: &egui::ColorImage) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let file = File::create(path).map_err(|e| e.to_string())?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, img.size[0] as u32, img.size[1] as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let mut raw = Vec::with_capacity(img.pixels.len() * 4);
    for c in &img.pixels {
        raw.extend_from_slice(&c.to_srgba_unmultiplied());
    }
    writer.write_image_data(&raw).map_err(|e| e.to_string())
}

impl eframe::App for FerriSlicerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_slice_job(ctx);
        self.handle_shortcuts(ctx);
        handle_borderless_window_resize(ctx);
        let tokens = ThemeTokens::build(self.ui_theme, self.vp.viewport_theme);
        tokens.apply_to_egui(ctx, self.ui_theme);

        // Animate preview toolhead when playing
        if self.mode == WorkspaceMode::Preview && self.vp.playing {
            let max_layers = self
                .current_plate()
                .slice_result
                .as_ref()
                .map_or(0, |s| s.layers.len());
            if max_layers > 0 {
                self.vp.current_move_frac += 0.035;
                if self.vp.current_move_frac >= 1.0 {
                    self.vp.current_move_frac = 0.04;
                    self.vp.current_layer = (self.vp.current_layer + 1) % max_layers;
                }
                ctx.request_repaint();
            }
        }

        // 1. TOP TITLE BAR + HOME + PLATE TABS + WORKSPACE MODE SWITCHER (SolidCraft Shell)
        egui::TopBottomPanel::top("solidcraft_title_bar")
            .exact_height(38.0)
            .frame(
                Frame::new()
                    .fill(tokens.bg_header)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .inner_margin(Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                self.draw_top_title_bar(ui, &tokens);
            });

        // 2. BOTTOM STATUS & SAFETY BAR
        egui::TopBottomPanel::bottom("solidcraft_status_bar")
            .exact_height(26.0)
            .frame(
                Frame::new()
                    .fill(tokens.bg_header)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .inner_margin(Margin::symmetric(10, 3)),
            )
            .show(ctx, |ui| {
                self.draw_status_bar(ui, &tokens);
            });

        if self.show_start_screen {
            // SOLIDCRAFT-STYLE START / WELCOME SCREEN
            self.draw_start_screen(ctx, &tokens);
        } else {
            // 3. CONTEXTUAL RIBBON TOOLBAR
            egui::TopBottomPanel::top("solidcraft_ribbon")
                .exact_height(42.0)
                .frame(
                    Frame::new()
                        .fill(tokens.bg_panel)
                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                        .inner_margin(Margin::symmetric(10, 4)),
                )
                .show(ctx, |ui| {
                    self.draw_ribbon_toolbar(ui, &tokens);
                });

            // 4. LEFT COLLAPSIBLE WORKSPACE PANEL (Profiles + Plate Browser)
            if self.left_panel_open {
                egui::SidePanel::left("solidcraft_left_panel")
                    .resizable(true)
                    .default_width(316.0)
                    .width_range(260.0..=420.0)
                    .frame(
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                            .inner_margin(Margin::same(8)),
                    )
                    .show(ctx, |ui| {
                        self.draw_left_panel(ui, &tokens);
                    });
            }

            // 5. RIGHT COLLAPSIBLE INSPECTOR PANEL
            if self.right_panel_open {
                egui::SidePanel::right("solidcraft_right_panel")
                    .resizable(true)
                    .default_width(280.0)
                    .width_range(240.0..=380.0)
                    .frame(
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                            .inner_margin(Margin::same(8)),
                    )
                    .show(ctx, |ui| {
                        self.draw_right_panel(ui, &tokens);
                    });
            }

            // 6. CENTER 3D VIEWPORT OR DEVICE DASHBOARD
            egui::CentralPanel::default()
                .frame(Frame::new().fill(tokens.bg_app).inner_margin(Margin::ZERO))
                .show(ctx, |ui| {
                    if self.mode == WorkspaceMode::Device {
                        self.draw_device_workspace(ui, &tokens);
                    } else {
                        let printer = &self.printers[self.active_printer];
                        let plate_size = printer.build_volume;
                        let printer_label = format!("{} {}", printer.vendor, printer.name);
                        let overhang_deg =
                            self.processes[self.active_process].overhang_threshold_deg;
                        let preview_mode = self.mode == WorkspaceMode::Preview;
                        let plate = &mut self.plates[self.active_plate];
                        let plate_name = plate.title.clone();
                        render_viewport(
                            ui,
                            &tokens,
                            &mut plate.camera,
                            &mut self.vp,
                            &plate.objects,
                            plate.selected_id,
                            plate_size,
                            &printer_label,
                            &plate_name,
                            overhang_deg,
                            preview_mode,
                            plate.slice_result.as_ref(),
                        );
                    }
                });
        }

        // 6b. NON-BLOCKING SLICING PROGRESS HUD OVERLAY
        self.draw_slicing_progress_overlay(ctx, &tokens);

        // 7. MODALS: COMMAND PALETTE (Ctrl+K), KEYBOARD SHORTCUTS (? / F1), DATABASE BROWSER & ABOUT
        if self.command_palette_open {
            self.draw_command_palette(ctx, &tokens);
        }
        if self.shortcuts_open {
            self.draw_shortcuts_modal(ctx, &tokens);
        }
        if let Some(kind) = self.db_modal {
            self.draw_database_modal(ctx, kind, &tokens);
        }
        if self.printer_settings_open {
            self.draw_printer_settings_modal(ctx, &tokens);
        }
        if self.filament_settings_open {
            self.draw_filament_settings_modal(ctx, &tokens);
        }
        if self.pending_open_project.is_some() {
            self.draw_unsaved_project_modal(ctx, &tokens);
        }
        if self.about_open {
            self.about_open = false;
            self.app_settings_open = true;
            self.app_settings_tab = AppSettingsTab::About;
        }
        if self.shortcuts_open {
            self.shortcuts_open = false;
            self.app_settings_open = true;
            self.app_settings_tab = AppSettingsTab::Help;
        }
        if self.app_settings_open {
            self.draw_app_settings_modal(ctx, &tokens);
        }
        if self.import_review_open {
            self.draw_import_review_modal(ctx, &tokens);
        }

        // Apply persisted "Start maximized" preference once on startup (skipped for headless screenshots)
        if self.start_maximized && !self.applied_initial_maximize && self.screenshot_path.is_none() {
            self.applied_initial_maximize = true;
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
        }

        // Crisp 1px outer frame border for the unified borderless window (when not maximized)
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if !is_maximized {
            let screen = ctx.screen_rect();
            let fg = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("ferrislicer_window_border"),
            ));
            fg.rect_stroke(
                screen,
                CornerRadius::ZERO,
                Stroke::new(1.0_f32, tokens.border_strong),
                egui::StrokeKind::Inside,
            );
        }

        // 8. SCREENSHOT LIFECYCLE (--screenshot <file.png>)
        self.handle_screenshot_lifecycle(ctx);
    }
}

impl FerriSlicerApp {
    fn draw_top_title_bar(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        // Unified custom OS title bar: drag empty space to move window, double-click to maximize/restore.
        let title_bar_rect = ui.max_rect();
        let title_bar_resp = ui.interact(
            title_bar_rect,
            egui::Id::new("ferrislicer_unified_title_bar"),
            egui::Sense::click_and_drag(),
        );
        if title_bar_resp.double_clicked() {
            let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        } else if title_bar_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.horizontal_centered(|ui| {
            // FerriSlicer geometric emblem + brand title
            paint_inline_icon(ui, 20.0, Icon::Logo, tokens.accent);
            ui.label(
                RichText::new("FerriSlicer")
                    .size(15.5)
                    .strong()
                    .color(tokens.text_primary),
            );
            ui.label(
                RichText::new("0.0.1")
                    .size(12.0)
                    .monospace()
                    .color(tokens.text_muted),
            );

            ui.add_space(4.0);
            // SolidCraft Home / Start screen toggle button
            if icon_only_button_active(ui, Icon::Home, "Start screen", self.show_start_screen, tokens) {
                self.show_start_screen = !self.show_start_screen;
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);

            // SolidCraft Document / Plate Tabs (closable with icon or middle-click)
            let mut switch_to = None;
            let mut close_plate: Option<usize> = None;
            let mut add_plate = false;
            for (i, plate) in self.plates.iter().enumerate() {
                let active = !self.show_start_screen && i == self.active_plate;
                let frame = Frame::new()
                    .fill(if active {
                        tokens.bg_card
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(if active {
                        Stroke::new(1.0_f32, tokens.border_strong)
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin {
                        left: 8,
                        right: 4,
                        top: 2,
                        bottom: 2,
                    });
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let tab_resp = ui.add(
                            egui::Button::new(
                                RichText::new(&plate.title)
                                    .size(13.0)
                                    .color(if active {
                                        tokens.text_primary
                                    } else {
                                        tokens.text_muted
                                    }),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .frame(false),
                        );
                        if tab_resp.clicked() {
                            switch_to = Some(i);
                        }
                        if tab_resp.middle_clicked() {
                            close_plate = Some(i);
                        }
                        if tab_close_button(ui, ("plate_tab_close", i), "Close plate", tokens) {
                            close_plate = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = switch_to {
                self.active_plate = i;
                self.show_start_screen = false;
            }
            if let Some(idx) = close_plate {
                if self.plates.len() > 1 {
                    let removed = self.plates.remove(idx);
                    if let Some(job) = &mut self.slice_job {
                        if job.plate_idx == idx {
                            job.progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                            self.slice_job = None;
                        } else if job.plate_idx > idx {
                            job.plate_idx -= 1;
                        }
                    }
                    if self.active_plate >= self.plates.len() {
                        self.active_plate = self.plates.len() - 1;
                    } else if idx < self.active_plate {
                        self.active_plate -= 1;
                    }
                    self.status_message = format!("Closed plate \"{}\"", removed.title);
                } else {
                    if let Some(job) = self.slice_job.take() {
                        job.progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    let old_title = self.plates[0].title.clone();
                    self.plates[0] = PlateDocument::new_empty("Plate 1".to_string());
                    self.active_plate = 0;
                    self.show_start_screen = true;
                    self.mode = WorkspaceMode::Prepare;
                    self.status_message = format!("Closed plate \"{old_title}\"");
                }
            }
            if icon_only_button(ui, Icon::Plus, "New Build Plate (Ctrl+N)", tokens) {
                add_plate = true;
            }
            if add_plate && self.plates.len() < 8 {
                let n = self.plates.len() + 1;
                self.plates.push(PlateDocument::new_empty(format!("Plate {n}")));
                self.active_plate = self.plates.len() - 1;
                self.show_start_screen = false;
                self.mode = WorkspaceMode::Prepare;
            }

            ui.add_space(14.0);

            // Center-aligned Workspace Mode Pills (shown when inside a Plate workspace)
            if !self.show_start_screen {
                Frame::new()
                    .fill(tokens.bg_input)
                    .corner_radius(CornerRadius::same(6))
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .inner_margin(Margin::symmetric(3, 2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for mode in WorkspaceMode::ALL {
                                let selected = self.mode == mode;
                                let btn = egui::Button::new(
                                    RichText::new(mode.label()).size(13.0).color(if selected {
                                        tokens.accent_text
                                    } else {
                                        tokens.text_secondary
                                    }),
                                )
                                .fill(if selected {
                                    tokens.accent
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(4));
                                if ui.add(btn).clicked() {
                                    self.mode = mode;
                                    if mode == WorkspaceMode::Preview
                                        && self.current_plate().slice_result.is_none()
                                    {
                                        self.run_slice(false);
                                    }
                                }
                            }
                        });
                    });
            }

            // Right-side Window Controls (-  □  ×), Theme Switch, Shortcuts (?), Command Search, Panel Toggles
            let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Close button (×)
                if window_chrome_button(ui, Icon::WinClose, "Close", true, tokens) {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
                // Maximize / Restore button (□ / ❐)
                if window_chrome_button(
                    ui,
                    if is_maximized {
                        Icon::WinRestore
                    } else {
                        Icon::WinMax
                    },
                    if is_maximized { "Restore" } else { "Maximize" },
                    false,
                    tokens,
                ) {
                    ui.ctx()
                        .send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                }
                // Minimize button (—)
                if window_chrome_button(ui, Icon::WinMin, "Minimize", false, tokens) {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                }

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                if icon_only_button_active(
                    ui,
                    Icon::Settings,
                    "FerriSlicer Settings (Ctrl+,)",
                    self.app_settings_open && self.app_settings_tab != AppSettingsTab::Help,
                    tokens,
                ) {
                    if self.app_settings_open && self.app_settings_tab != AppSettingsTab::Help {
                        self.app_settings_open = false;
                    } else {
                        self.app_settings_open = true;
                        self.app_settings_tab = AppSettingsTab::General;
                    }
                }
                if icon_only_button(
                    ui,
                    Icon::SunMoon,
                    &format!("Switch UI Theme (current: {})", self.ui_theme.label()),
                    tokens,
                ) {
                    self.ui_theme = self.ui_theme.toggle();
                    self.persist_prefs();
                }
                if icon_only_button_active(
                    ui,
                    Icon::Help,
                    "Shortcuts & Help (? or F1)",
                    self.app_settings_open && self.app_settings_tab == AppSettingsTab::Help,
                    tokens,
                ) {
                    if self.app_settings_open && self.app_settings_tab == AppSettingsTab::Help {
                        self.app_settings_open = false;
                    } else {
                        self.app_settings_open = true;
                        self.app_settings_tab = AppSettingsTab::Help;
                    }
                }
                if icon_only_button(ui, Icon::Search, "Command Palette (Ctrl+K)", tokens) {
                    self.command_palette_open = true;
                    self.command_query.clear();
                }
                if !self.show_start_screen {
                    if icon_only_button_active(
                        ui,
                        Icon::SidebarRight,
                        "Toggle Inspector (I)",
                        self.right_panel_open,
                        tokens,
                    ) {
                        self.right_panel_open = !self.right_panel_open;
                    }
                    if icon_only_button_active(
                        ui,
                        Icon::SidebarLeft,
                        "Toggle Browser (B)",
                        self.left_panel_open,
                        tokens,
                    ) {
                        self.left_panel_open = !self.left_panel_open;
                    }
                }
            });
        });
    }

    fn draw_ribbon_toolbar(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;

            // File cluster: Open Project (.3mf) vs Save Project (.3mf) vs Import Geometry
            if icon_pill_button(ui, Icon::Layers, "Open .3mf", false, tokens) {
                self.open_project_dialog();
            }
            let save_lbl = if self.project_dirty { "Save .3mf •" } else { "Save .3mf" };
            if icon_pill_button(ui, Icon::Export, save_lbl, self.project_dirty, tokens) {
                self.save_project_dialog(false);
            }
            if icon_pill_button(ui, Icon::Import, "Import", false, tokens) {
                self.import_mesh_dialog();
            }
            if icon_pill_button(ui, Icon::Cube, "Bracket", false, tokens) {
                self.add_primitive("bracket");
            }
            if icon_pill_button(ui, Icon::Plus, "Cube", false, tokens) {
                self.add_primitive("cube");
            }
            if icon_pill_button(ui, Icon::Plus, "Ring", false, tokens) {
                self.add_primitive("cylinder");
            }

            ui.separator();

            // History cluster
            if icon_only_button(ui, Icon::Undo, "Undo (Ctrl+Z)", tokens) {
                self.current_plate_mut().undo();
            }
            if icon_only_button(ui, Icon::Redo, "Redo (Ctrl+Y)", tokens) {
                self.current_plate_mut().redo();
            }

            ui.separator();

            // Plate Transform cluster (compact icon-only controls with tooltips)
            if icon_only_button(ui, Icon::Center, "Center selected object on plate", tokens) {
                let plate = self.current_plate_mut();
                if let Some(id) = plate.selected_id {
                    plate.push_undo();
                    if let Some(obj) = plate.objects.iter_mut().find(|o| o.id == id) {
                        obj.transform.position = Vec3::ZERO;
                    }
                    plate.slice_result = None;
                }
            }
            if icon_only_button(ui, Icon::Arrange, "Auto-arrange all objects on plate (A)", tokens) {
                self.auto_arrange();
            }
            if icon_only_button(
                ui,
                Icon::AutoOrient,
                "Auto-orient for best bed adhesion & fewer supports, and fit on plate",
                tokens,
            ) {
                self.auto_orient_selected();
            }
            let sup_on = self.processes[self.active_process].enable_support;
            if icon_only_button_active(
                ui,
                Icon::Support,
                if sup_on {
                    "Supports enabled (click to disable)"
                } else {
                    "Supports disabled (click to enable)"
                },
                sup_on,
                tokens,
            ) {
                self.processes[self.active_process].enable_support = !sup_on;
                self.current_plate_mut().slice_result = None;
            }
            if icon_only_button(ui, Icon::Trash, "Remove selected object (Del)", tokens) {
                let plate = self.current_plate_mut();
                if let Some(id) = plate.selected_id {
                    plate.push_undo();
                    plate.objects.retain(|o| o.id != id);
                    plate.selected_id = plate.objects.first().map(|o| o.id);
                    plate.slice_result = None;
                }
            }

            // Primary right-aligned Slice & Export actions (OrcaSlicer + SolidCraft crisp CTA)
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let export_btn = egui::Button::new(
                    RichText::new("Export G-code")
                        .size(13.5)
                        .strong()
                        .color(tokens.text_primary),
                )
                .fill(tokens.bg_card)
                .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                .corner_radius(CornerRadius::same(5));
                if ui.add_sized(vec2(108.0, 28.0), export_btn).clicked() {
                    self.export_gcode_dialog();
                }

                let (slice_label, is_slicing) = if let Some(job) = &self.slice_job {
                    (
                        format!("Slicing {:.0}%", job.progress.fraction() * 100.0),
                        true,
                    )
                } else {
                    ("Slice Plate".to_string(), false)
                };
                let slice_btn = egui::Button::new(
                    RichText::new(slice_label)
                        .size(13.5)
                        .strong()
                        .color(tokens.accent_text),
                )
                .fill(if is_slicing {
                    tokens.warning
                } else {
                    tokens.accent
                })
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(5));
                if ui
                    .add_sized(vec2(108.0, 28.0), slice_btn)
                    .on_hover_text(if is_slicing {
                        "Click to cancel slicing"
                    } else {
                        "Slice plate in background (Ctrl+R)"
                    })
                    .clicked()
                {
                    if is_slicing {
                        if let Some(job) = &self.slice_job {
                            job.progress.cancel.store(true, Ordering::Relaxed);
                        }
                        self.status_message = "Cancelling slice...".to_string();
                    } else {
                        self.run_slice(true);
                    }
                }
            });
        });
    }

    fn draw_left_panel(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        ScrollArea::vertical().show(ui, |ui| {
            // TOP PLATE HEADER BAR (always visible at the very top of the left sidebar)
            {
                let plate_title = self.plates[self.active_plate].title.clone();
                let obj_count = self.plates[self.active_plate].objects.len();
                let dirty_mark = if self.project_dirty { " *" } else { "" };
                Frame::new()
                    .fill(tokens.bg_app)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            paint_inline_icon(ui, 14.0, Icon::Cube, tokens.accent);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{plate_title}{dirty_mark}"))
                                        .size(13.5)
                                        .strong()
                                        .color(tokens.text_primary),
                                )
                                .truncate(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::new()
                                    .fill(tokens.bg_card)
                                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(7, 1))
                                    .show(ui, |ui| {
                                        let lbl = if obj_count == 1 {
                                            "1 obj".to_string()
                                        } else {
                                            format!("{obj_count} objs")
                                        };
                                        ui.label(
                                            RichText::new(lbl)
                                                .size(11.0)
                                                .monospace()
                                                .color(tokens.text_secondary),
                                        );
                                    });
                            });
                        });
                    });
                ui.add_space(6.0);
            }

            // SECTION 1: PROFILES & PROCESS
            if self.profiles_expanded {
                let mut dirty = false;

                // Printer Selector Card (collapsible via double-click on header)
                card_frame(tokens).show(ui, |ui| {
                    let printer_count = self.printers.len();
                    let (active_printer_key, active_printer_name) = {
                        let p = &self.printers[self.active_printer];
                        (profile_key(&p.vendor, &p.name), p.display_name())
                    };
                    let active_printer_fav = self.favorite_printers.contains(&active_printer_key);
                    let mut toggle_active_printer_fav = false;
                    let mut toggle_printer_expand = false;

                    ui.horizontal(|ui| {
                        paint_inline_icon(ui, 14.0, Icon::Printer, tokens.accent);
                        let title_text = if self.printer_card_expanded {
                            "Printer".to_string()
                        } else {
                            active_printer_name.clone()
                        };
                        let title_max_w = (ui.available_width() - 96.0).max(80.0);
                        let title_resp = ui
                            .allocate_ui_with_layout(
                                vec2(title_max_w, 22.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&title_text)
                                                .size(13.0)
                                                .strong()
                                                .color(if self.printer_card_expanded {
                                                    tokens.text_secondary
                                                } else {
                                                    tokens.text_primary
                                                }),
                                        )
                                        .truncate()
                                        .selectable(false)
                                        .sense(egui::Sense::click()),
                                    )
                                },
                            )
                            .inner
                            .on_hover_text("Double-click to expand / collapse Printer card");
                        if title_resp.double_clicked() {
                            toggle_printer_expand = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_only_button_active(
                                ui,
                                Icon::Database,
                                &format!("Manage 3D printer database ({printer_count} printers)"),
                                self.app_settings_open && self.app_settings_tab == AppSettingsTab::Printers,
                                tokens,
                            ) {
                                self.open_settings_tab(AppSettingsTab::Printers);
                            }
                            if icon_only_button_active(
                                ui,
                                Icon::Settings,
                                "Printer Settings (Start/End/First-layer G-code, Motion, Extruder)",
                                self.printer_settings_open,
                                tokens,
                            ) {
                                self.printer_settings_open = !self.printer_settings_open;
                            }
                            if star_toggle_button(
                                ui,
                                active_printer_fav,
                                if active_printer_fav {
                                    "Remove printer from favorites"
                                } else {
                                    "Mark printer as favorite (pins to top)"
                                },
                                tokens,
                            ) {
                                toggle_active_printer_fav = true;
                            }
                        });
                    });
                    if toggle_printer_expand {
                        self.printer_card_expanded = !self.printer_card_expanded;
                    }
                    if toggle_active_printer_fav {
                        if active_printer_fav {
                            self.favorite_printers.remove(&active_printer_key);
                        } else {
                            self.favorite_printers.insert(active_printer_key);
                        }
                        self.persist_prefs();
                    }
                    if self.printer_card_expanded {
                    ui.add_space(4.0);
                    // Sticky-search dropdown for Printers (search bar pinned outside ScrollArea)
                    let printer_popup_id = ui.make_persistent_id("printer_sticky_popup");
                    let trigger_w = (ui.available_width() - 4.0).max(160.0);
                    let is_open = ui.memory(|m| m.is_popup_open(printer_popup_id));
                    let selected_printer_label = self.printers[self.active_printer].display_name();
                    let trigger_resp = dropdown_trigger_button(
                        ui,
                        trigger_w,
                        &selected_printer_label,
                        None,
                        is_open,
                        tokens,
                    );
                    if trigger_resp.clicked() {
                        ui.memory_mut(|m| m.toggle_popup(printer_popup_id));
                    }
                    egui::popup_below_widget(
                        ui,
                        printer_popup_id,
                        &trigger_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                            ui.set_width(trigger_w.max(248.0));
                            let q = self.printer_combo_search.trim().to_ascii_lowercase();
                            let matching_indices: Vec<usize> = self
                                .printers
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| {
                                    if q.is_empty() {
                                        return true;
                                    }
                                    let hay = format!(
                                        "{} {} {} {} {:.0}",
                                        p.vendor,
                                        p.name,
                                        p.kinematics.label(),
                                        p.gcode_flavor.label(),
                                        p.build_volume.x
                                    )
                                    .to_ascii_lowercase();
                                    hay.contains(&q)
                                })
                                .map(|(i, _)| i)
                                .collect();

                            // Pinned search header (never scrolls away)
                            ui.horizontal(|ui| {
                                let edit_w = (ui.available_width() - 62.0).max(110.0);
                                ui.add_sized(
                                    vec2(edit_w, 22.0),
                                    egui::TextEdit::singleline(&mut self.printer_combo_search)
                                        .hint_text("Search printer..."),
                                );
                                if !self.printer_combo_search.is_empty()
                                    && ui.small_button("×").clicked()
                                {
                                    self.printer_combo_search.clear();
                                }
                                ui.label(
                                    RichText::new(format!("{}/{}", matching_indices.len(), printer_count))
                                        .size(11.0)
                                        .monospace()
                                        .color(tokens.text_muted),
                                );
                            });
                            ui.separator();

                            // Scrollable results list below the pinned search bar (favorites first!)
                            let (fav_indices, other_indices): (Vec<usize>, Vec<usize>) =
                                matching_indices.into_iter().partition(|&i| {
                                    let p = &self.printers[i];
                                    self.favorite_printers
                                        .contains(&profile_key(&p.vendor, &p.name))
                                });
                            let mut picked: Option<usize> = None;
                            let mut toggle_fav_key: Option<String> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("printer_sticky_scroll")
                                .max_height(265.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if fav_indices.is_empty() && other_indices.is_empty() {
                                        ui.label(
                                            RichText::new("No matching printers")
                                                .size(12.0)
                                                .color(tokens.text_muted),
                                        );
                                    } else {
                                        if !fav_indices.is_empty() {
                                            ui.label(
                                                RichText::new("FAVORITES")
                                                    .size(10.5)
                                                    .strong()
                                                    .color(Color32::from_rgb(245, 158, 11)),
                                            );
                                            for i in &fav_indices {
                                                let p = &self.printers[*i];
                                                let key = profile_key(&p.vendor, &p.name);
                                                ui.horizontal(|ui| {
                                                    if star_toggle_button(
                                                        ui,
                                                        true,
                                                        "Remove from favorites",
                                                        tokens,
                                                    ) {
                                                        toggle_fav_key = Some(key);
                                                    }
                                                    if ui
                                                        .selectable_label(
                                                            *i == self.active_printer,
                                                            p.display_name(),
                                                        )
                                                        .clicked()
                                                    {
                                                        picked = Some(*i);
                                                    }
                                                });
                                            }
                                            if !other_indices.is_empty() {
                                                ui.separator();
                                            }
                                        }
                                        for i in other_indices {
                                            let p = &self.printers[i];
                                            let key = profile_key(&p.vendor, &p.name);
                                            ui.horizontal(|ui| {
                                                if star_toggle_button(
                                                    ui,
                                                    false,
                                                    "Add to favorites",
                                                    tokens,
                                                ) {
                                                    toggle_fav_key = Some(key);
                                                }
                                                if ui
                                                    .selectable_label(
                                                        i == self.active_printer,
                                                        p.display_name(),
                                                    )
                                                    .clicked()
                                                {
                                                    picked = Some(i);
                                                }
                                            });
                                        }
                                    }
                                });
                            if let Some(key) = toggle_fav_key {
                                if !self.favorite_printers.remove(&key) {
                                    self.favorite_printers.insert(key);
                                }
                                self.persist_prefs();
                            }
                            if let Some(idx) = picked {
                                self.active_printer = idx;
                                self.printer_combo_search.clear();
                                self.persist_prefs();
                                dirty = true;
                                ui.memory_mut(|m| m.close_popup());
                            }
                        },
                    );
                    let p = &mut self.printers[self.active_printer];
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:.0}×{:.0}×{:.0} mm  •  {}  •  {}",
                                p.build_volume.x,
                                p.build_volume.y,
                                p.build_volume.z,
                                p.kinematics.label(),
                                p.gcode_flavor.label()
                            ))
                            .size(11.3)
                            .monospace()
                            .color(tokens.text_muted),
                        );
                    });
                    // Quick Nozzle Size selector pills
                    let mut nozzle_changed = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Nozzle").size(11.5).color(tokens.text_muted));
                        for &noz in &PrinterProfile::NOZZLE_SIZES {
                            let active = (p.nozzle_diameter - noz).abs() < 0.01;
                            let btn = egui::Button::new(
                                RichText::new(format!("{noz:.1}"))
                                    .size(11.0)
                                    .monospace()
                                    .color(if active {
                                        tokens.accent_text
                                    } else {
                                        tokens.text_secondary
                                    }),
                            )
                            .fill(if active {
                                tokens.accent
                            } else {
                                tokens.bg_input
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(3));
                            if ui.add(btn).clicked() {
                                p.nozzle_diameter = noz;
                                dirty = true;
                                nozzle_changed = true;
                            }
                        }
                    });
                    if nozzle_changed {
                        self.persist_printer_overrides();
                    }
                    } // end if self.printer_card_expanded
                });

                ui.add_space(5.0);

                // Filament Selector Card (collapsible via double-click on header)
                card_frame(tokens).show(ui, |ui| {
                    let fil_count = self.filaments.len();
                    let active_fil = &self.filaments[self.active_filament];
                    let fil_rgb = active_fil.color;
                    let swatch = Color32::from_rgb(fil_rgb[0], fil_rgb[1], fil_rgb[2]);
                    let active_fil_name = active_fil.display_name();
                    let factory_default =
                        FilamentProfile::default_for(&active_fil.vendor, &active_fil.name);
                    let is_modified = factory_default
                        .as_ref()
                        .is_some_and(|def| active_fil.differs_from(def));
                    let active_fil_key = profile_key(&active_fil.vendor, &active_fil.name);
                    let active_fil_fav = self.favorite_filaments.contains(&active_fil_key);
                    let mut toggle_active_fil_fav = false;
                    let mut do_reset_material = false;
                    let mut toggle_fil_expand = false;

                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.5, swatch);
                        let title_text = if self.filament_card_expanded {
                            "Filament".to_string()
                        } else {
                            active_fil_name.clone()
                        };
                        let title_max_w = (ui.available_width() - 118.0).max(74.0);
                        let title_resp = ui
                            .allocate_ui_with_layout(
                                vec2(title_max_w, 22.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&title_text)
                                                .size(13.0)
                                                .strong()
                                                .color(if self.filament_card_expanded {
                                                    tokens.text_secondary
                                                } else {
                                                    tokens.text_primary
                                                }),
                                        )
                                        .truncate()
                                        .selectable(false)
                                        .sense(egui::Sense::click()),
                                    )
                                },
                            )
                            .inner
                            .on_hover_text("Double-click to expand / collapse Filament card");
                        if title_resp.double_clicked() {
                            toggle_fil_expand = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_only_button_active(
                                ui,
                                Icon::Database,
                                &format!("Manage material & filament database ({fil_count} materials)"),
                                self.app_settings_open && self.app_settings_tab == AppSettingsTab::Materials,
                                tokens,
                            ) {
                                self.open_settings_tab(AppSettingsTab::Materials);
                            }
                            if icon_only_button_active(
                                ui,
                                Icon::Settings,
                                "Open Material / Filament Settings (cooling, overrides, G-code)",
                                self.filament_settings_open,
                                tokens,
                            ) {
                                self.filament_settings_open = !self.filament_settings_open;
                            }
                            if icon_only_button_active(
                                ui,
                                Icon::Reset,
                                "Reset this material to its default values",
                                is_modified,
                                tokens,
                            ) {
                                do_reset_material = true;
                            }
                            if star_toggle_button(
                                ui,
                                active_fil_fav,
                                if active_fil_fav {
                                    "Remove material from favorites"
                                } else {
                                    "Mark material as favorite (pins to top)"
                                },
                                tokens,
                            ) {
                                toggle_active_fil_fav = true;
                            }
                        });
                    });
                    if toggle_fil_expand {
                        self.filament_card_expanded = !self.filament_card_expanded;
                    }
                    if toggle_active_fil_fav {
                        if active_fil_fav {
                            self.favorite_filaments.remove(&active_fil_key);
                        } else {
                            self.favorite_filaments.insert(active_fil_key);
                        }
                        self.persist_prefs();
                    }
                    if do_reset_material {
                        if let Some(def) = factory_default {
                            let label = def.display_name();
                            self.filaments[self.active_filament] = def;
                            self.persist_filament_overrides();
                            dirty = true;
                            self.status_message = format!("Reset {label} to default values");
                        }
                    }

                    if self.filament_card_expanded {
                    ui.add_space(4.0);
                    // Sticky-search dropdown for Filaments (search bar pinned outside ScrollArea)
                    let fil_popup_id = ui.make_persistent_id("filament_sticky_popup");
                    let trigger_w = (ui.available_width() - 4.0).max(160.0);
                    let is_open = ui.memory(|m| m.is_popup_open(fil_popup_id));
                    let selected_fil_label = self.filaments[self.active_filament].display_name();
                    let trigger_resp = dropdown_trigger_button(
                        ui,
                        trigger_w,
                        &selected_fil_label,
                        Some(swatch),
                        is_open,
                        tokens,
                    );
                    if trigger_resp.clicked() {
                        ui.memory_mut(|m| m.toggle_popup(fil_popup_id));
                    }
                    egui::popup_below_widget(
                        ui,
                        fil_popup_id,
                        &trigger_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                            ui.set_width(trigger_w.max(248.0));
                            let q = self.filament_combo_search.trim().to_ascii_lowercase();
                            let matching_indices: Vec<usize> = self
                                .filaments
                                .iter()
                                .enumerate()
                                .filter(|(_, f)| {
                                    if q.is_empty() {
                                        return true;
                                    }
                                    let hay = format!("{} {} {}", f.vendor, f.name, f.material)
                                        .to_ascii_lowercase();
                                    hay.contains(&q)
                                })
                                .map(|(i, _)| i)
                                .collect();

                            // Pinned search header (never scrolls away)
                            ui.horizontal(|ui| {
                                let edit_w = (ui.available_width() - 62.0).max(110.0);
                                ui.add_sized(
                                    vec2(edit_w, 22.0),
                                    egui::TextEdit::singleline(&mut self.filament_combo_search)
                                        .hint_text("Search material (e.g. petg)..."),
                                );
                                if !self.filament_combo_search.is_empty()
                                    && ui.small_button("×").clicked()
                                {
                                    self.filament_combo_search.clear();
                                }
                                ui.label(
                                    RichText::new(format!("{}/{}", matching_indices.len(), fil_count))
                                        .size(11.0)
                                        .monospace()
                                        .color(tokens.text_muted),
                                );
                            });
                            ui.separator();

                            // Scrollable results list below the pinned search bar (favorites first!)
                            let (fav_indices, other_indices): (Vec<usize>, Vec<usize>) =
                                matching_indices.into_iter().partition(|&i| {
                                    let f = &self.filaments[i];
                                    self.favorite_filaments
                                        .contains(&profile_key(&f.vendor, &f.name))
                                });
                            let mut picked: Option<usize> = None;
                            let mut toggle_fav_key: Option<String> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("filament_sticky_scroll")
                                .max_height(265.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if fav_indices.is_empty() && other_indices.is_empty() {
                                        ui.label(
                                            RichText::new("No matching materials")
                                                .size(12.0)
                                                .color(tokens.text_muted),
                                        );
                                    } else {
                                        if !fav_indices.is_empty() {
                                            ui.label(
                                                RichText::new("FAVORITES")
                                                    .size(10.5)
                                                    .strong()
                                                    .color(Color32::from_rgb(245, 158, 11)),
                                            );
                                            for i in &fav_indices {
                                                let f = &self.filaments[*i];
                                                let key = profile_key(&f.vendor, &f.name);
                                                let sw = Color32::from_rgb(
                                                    f.color[0],
                                                    f.color[1],
                                                    f.color[2],
                                                );
                                                ui.horizontal(|ui| {
                                                    if star_toggle_button(
                                                        ui,
                                                        true,
                                                        "Remove from favorites",
                                                        tokens,
                                                    ) {
                                                        toggle_fav_key = Some(key);
                                                    }
                                                    let (r, _) = ui.allocate_exact_size(
                                                        vec2(8.0, 8.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    ui.painter().circle_filled(r.center(), 3.5, sw);
                                                    if ui
                                                        .selectable_label(
                                                            *i == self.active_filament,
                                                            f.display_name(),
                                                        )
                                                        .clicked()
                                                    {
                                                        picked = Some(*i);
                                                    }
                                                });
                                            }
                                            if !other_indices.is_empty() {
                                                ui.separator();
                                            }
                                        }
                                        for i in other_indices {
                                            let f = &self.filaments[i];
                                            let key = profile_key(&f.vendor, &f.name);
                                            let sw = Color32::from_rgb(
                                                f.color[0],
                                                f.color[1],
                                                f.color[2],
                                            );
                                            ui.horizontal(|ui| {
                                                if star_toggle_button(
                                                    ui,
                                                    false,
                                                    "Add to favorites",
                                                    tokens,
                                                ) {
                                                    toggle_fav_key = Some(key);
                                                }
                                                let (r, _) = ui.allocate_exact_size(
                                                    vec2(8.0, 8.0),
                                                    egui::Sense::hover(),
                                                );
                                                ui.painter().circle_filled(r.center(), 3.5, sw);
                                                if ui
                                                    .selectable_label(
                                                        i == self.active_filament,
                                                        f.display_name(),
                                                    )
                                                    .clicked()
                                                {
                                                    picked = Some(i);
                                                }
                                            });
                                        }
                                    }
                                });
                            if let Some(key) = toggle_fav_key {
                                if !self.favorite_filaments.remove(&key) {
                                    self.favorite_filaments.insert(key);
                                }
                                self.persist_prefs();
                            }
                            if let Some(idx) = picked {
                                self.active_filament = idx;
                                self.filament_combo_search.clear();
                                self.persist_prefs();
                                dirty = true;
                                ui.memory_mut(|m| m.close_popup());
                            }
                        },
                    );
                    let printer_enclosed = self.printers[self.active_printer].enclosed;
                    let printer_max_nozzle = self.printers[self.active_printer].max_nozzle_temp;
                    let mut fil_inline_changed = false;
                    let f = &mut self.filaments[self.active_filament];
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Nozzle").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(egui::DragValue::new(&mut f.nozzle_temp).range(170.0..=350.0).suffix("°C"))
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                        ui.label(RichText::new("1st").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(
                                egui::DragValue::new(&mut f.first_layer_nozzle_temp)
                                    .range(170.0..=350.0)
                                    .suffix("°C"),
                            )
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Bed").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(egui::DragValue::new(&mut f.bed_temp).range(0.0..=120.0).suffix("°C"))
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                        ui.label(RichText::new("PA").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(
                                egui::DragValue::new(&mut f.pressure_advance)
                                    .speed(0.002)
                                    .range(0.0..=0.5)
                                    .max_decimals(3),
                            )
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                        ui.label(RichText::new("Flow").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(egui::DragValue::new(&mut f.flow_ratio).speed(0.01).range(0.75..=1.25))
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Max Vol").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(
                                egui::DragValue::new(&mut f.max_volumetric_speed)
                                    .speed(0.5)
                                    .range(2.0..=45.0)
                                    .suffix(" mm³/s"),
                            )
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                        ui.label(RichText::new("Shrink").size(11.5).color(tokens.text_muted));
                        if ui
                            .add(
                                egui::DragValue::new(&mut f.shrinkage_xy_pct)
                                    .speed(0.05)
                                    .range(97.0..=101.0)
                                    .suffix("%"),
                            )
                            .changed()
                        {
                            dirty = true;
                            fil_inline_changed = true;
                        }
                    });
                    let warn_nozzle = f.nozzle_temp > printer_max_nozzle;
                    let warn_enclosure = f.needs_enclosure && !printer_enclosed;
                    let warn_abrasive = f.abrasive;
                    if fil_inline_changed {
                        self.persist_filament_overrides();
                    }
                    // Hardware/material safety compatibility hints
                    if warn_nozzle {
                        ui.label(
                            RichText::new(format!(
                                "[!] Exceeds printer max nozzle ({printer_max_nozzle:.0}°C)"
                            ))
                            .size(11.8)
                            .color(tokens.danger),
                        );
                    } else if warn_enclosure {
                        ui.label(
                            RichText::new("[!] Enclosure recommended for this material")
                                .size(11.8)
                                .color(tokens.warning),
                        );
                    } else if warn_abrasive {
                        ui.label(
                            RichText::new("[i] Abrasive composite - hardened nozzle advised")
                                .size(11.8)
                                .color(tokens.warning),
                        );
                    }
                    } // end if self.filament_card_expanded
                });

                ui.add_space(5.0);

                // Process Preset + 7-Tab Comprehensive 3D Printing Parameters Card (140+ settings)
                card_frame(tokens).show(ui, |ui| {
                    let proc_name = self.processes[self.active_process].name.clone();
                    let proc_factory = ProcessProfile::default_for(&proc_name);
                    let proc_modified = proc_factory
                        .as_ref()
                        .map_or(true, |def| self.processes[self.active_process].differs_from(def));
                    let mut do_save_global = false;
                    let mut do_keep_project = false;
                    let mut do_start_copy = false;
                    let mut do_reset_proc = false;
                    let mut do_delete_proc = false;

                    ui.horizontal(|ui| {
                        paint_inline_icon(ui, 14.0, Icon::Layers, tokens.accent);
                        ui.label(
                            RichText::new("Process")
                                .size(12.5)
                                .strong()
                                .color(tokens.text_secondary),
                        );
                        if self.process_project_only {
                            Frame::new()
                                .fill(tokens.accent_soft)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Project")
                                            .size(10.5)
                                            .strong()
                                            .color(tokens.accent),
                                    );
                                });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if proc_factory.is_some() {
                                if icon_only_button_active(
                                    ui,
                                    Icon::Reset,
                                    "Reset active process preset to factory defaults",
                                    proc_modified,
                                    tokens,
                                ) {
                                    do_reset_proc = true;
                                }
                            } else if self.processes.len() > 1
                                && icon_only_button_active(
                                    ui,
                                    Icon::Trash,
                                    "Delete this custom process preset",
                                    false,
                                    tokens,
                                )
                            {
                                do_delete_proc = true;
                            }

                            let save_popup_id = ui.make_persistent_id("process_save_popup");
                            let save_label = if proc_modified { "Save *" } else { "Save" };
                            let (save_rect, save_resp) =
                                ui.allocate_exact_size(vec2(66.0, 24.0), egui::Sense::click());
                            let save_bg = if proc_modified {
                                tokens.accent
                            } else if save_resp.hovered() {
                                tokens.bg_hover
                            } else {
                                tokens.bg_input
                            };
                            let save_fg = if proc_modified {
                                tokens.accent_text
                            } else {
                                tokens.text_primary
                            };
                            ui.painter()
                                .rect_filled(save_rect, CornerRadius::same(5), save_bg);
                            ui.painter().rect_stroke(
                                save_rect,
                                CornerRadius::same(5),
                                Stroke::new(1.0_f32, tokens.border_subtle),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                egui::pos2(save_rect.left() + 8.0, save_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                save_label,
                                FontId::proportional(12.0),
                                save_fg,
                            );
                            let chev_rect = egui::Rect::from_center_size(
                                egui::pos2(save_rect.right() - 11.0, save_rect.center().y),
                                vec2(11.0, 11.0),
                            );
                            draw_icon(ui.painter(), chev_rect, Icon::ChevronDown, save_fg);
                            let save_resp = save_resp.on_hover_text(
                                "Save process settings globally, as a copy, or for this project only",
                            );
                            if save_resp.clicked() {
                                ui.memory_mut(|m| m.toggle_popup(save_popup_id));
                            }
                            egui::popup_below_widget(
                                ui,
                                save_popup_id,
                                &save_resp,
                                egui::PopupCloseBehavior::CloseOnClickOutside,
                                |ui| {
                                    ui.set_min_width(224.0);
                                    if ui
                                        .button("Save to Global Preset")
                                        .on_hover_text("Persist changes to ~/.config/ferrislicer/processes_overrides.ini for all future projects")
                                        .clicked()
                                    {
                                        do_save_global = true;
                                        ui.memory_mut(|m| m.close_popup());
                                    }
                                    if ui
                                        .button("Save as New Global Copy...")
                                        .on_hover_text("Create a new custom global process preset (keeps original intact)")
                                        .clicked()
                                    {
                                        do_start_copy = true;
                                        ui.memory_mut(|m| m.close_popup());
                                    }
                                    ui.separator();
                                    if ui
                                        .button("Keep in Project Only (.3mf)")
                                        .on_hover_text("Keep changes only for this .3mf project without modifying global presets")
                                        .clicked()
                                    {
                                        do_keep_project = true;
                                        ui.memory_mut(|m| m.close_popup());
                                    }
                                },
                            );
                        });
                    });

                    if do_save_global {
                        self.process_project_only = false;
                        self.persist_process_overrides();
                        self.status_message = format!("Saved process '{proc_name}' globally");
                    }
                    if do_keep_project {
                        self.process_project_only = true;
                        self.project_dirty = true;
                        self.status_message =
                            "Process changes kept in this project only (save as .3mf to store)"
                                .to_string();
                    }
                    if do_start_copy {
                        let mut n = 1usize;
                        let suggested = loop {
                            let cand = if n == 1 {
                                format!("{proc_name} (Copy)")
                            } else {
                                format!("{proc_name} (Copy {n})")
                            };
                            if !self.processes.iter().any(|pr| pr.name == cand) {
                                break cand;
                            }
                            n += 1;
                        };
                        self.process_copy_name = Some(suggested);
                    }
                    if do_reset_proc {
                        if let Some(def) = proc_factory {
                            let lbl = def.name.clone();
                            self.processes[self.active_process] = def;
                            self.process_project_only = false;
                            self.persist_process_overrides();
                            dirty = true;
                            self.status_message = format!("Restored factory defaults for '{lbl}'");
                        }
                    }
                    if do_delete_proc && self.processes.len() > 1 {
                        let removed = self.processes.remove(self.active_process);
                        self.active_process = self.active_process.min(self.processes.len() - 1);
                        self.process_project_only = false;
                        self.persist_process_overrides();
                        dirty = true;
                        self.status_message = format!("Deleted custom process '{}'", removed.name);
                    }

                    // Inline Save-as-Copy prompt bar for Process
                    if self.process_copy_name.is_some() {
                        let mut confirm_copy = false;
                        let mut cancel_copy = false;
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if let Some(ref mut buf) = self.process_copy_name {
                                let edit = ui.add_sized(
                                    vec2((ui.available_width() - 88.0).max(90.0), 22.0),
                                    egui::TextEdit::singleline(buf).hint_text("Copy name..."),
                                );
                                if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                    confirm_copy = true;
                                }
                            }
                            if ui.small_button("Create").clicked() {
                                confirm_copy = true;
                            }
                            if ui.small_button("×").clicked() {
                                cancel_copy = true;
                            }
                        });
                        if confirm_copy {
                            if let Some(raw) = self.process_copy_name.take() {
                                let trimmed = raw.trim().to_string();
                                if !trimmed.is_empty()
                                    && !self.processes.iter().any(|pr| pr.name == trimmed)
                                {
                                    let mut copy = self.processes[self.active_process].clone();
                                    copy.name = trimmed.clone();
                                    self.processes.push(copy);
                                    self.active_process = self.processes.len() - 1;
                                    self.process_project_only = false;
                                    self.persist_process_overrides();
                                    self.status_message = format!(
                                        "Created global process copy '{trimmed}' (original kept intact)"
                                    );
                                }
                            }
                        } else if cancel_copy {
                            self.process_copy_name = None;
                        }
                    }
                    egui::ComboBox::from_id_salt("process_combo")
                        .width(ui.available_width() - 4.0)
                        .selected_text(&self.processes[self.active_process].name)
                        .show_ui(ui, |ui| {
                            for (i, pr) in self.processes.iter().enumerate() {
                                if ui
                                    .selectable_value(&mut self.active_process, i, &pr.name)
                                    .changed()
                                {
                                    dirty = true;
                                }
                            }
                        });

                    ui.add_space(4.0);
                    // Live settings search across all 60+ 3D printing parameters
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            vec2(ui.available_width() - 26.0, 21.0),
                            egui::TextEdit::singleline(&mut self.settings_filter)
                                .hint_text("Filter settings (ironing, accel, fan, brim)..."),
                        );
                        if !self.settings_filter.is_empty() && ui.small_button("×").clicked() {
                            self.settings_filter.clear();
                        }
                    });

                    ui.add_space(4.0);
                    // Sub-tabs: Quality / Strength / Speed / Support / Cooling / Others
                    let filter_q = self.settings_filter.trim().to_ascii_lowercase();
                    let filtering = !filter_q.is_empty();
                    if !filtering {
                        Frame::new()
                            .fill(tokens.bg_app)
                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::same(4))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                                    for tab in ProcessTab::ALL {
                                        let active = self.process_tab == tab;
                                        let b = egui::Button::new(
                                            RichText::new(tab.label())
                                                .size(12.2)
                                                .strong()
                                                .color(if active {
                                                    tokens.accent_text
                                                } else {
                                                    tokens.text_secondary
                                                }),
                                        )
                                        .fill(if active {
                                            tokens.accent
                                        } else {
                                            tokens.bg_card
                                        })
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(5));
                                        if ui.add(b).clicked() {
                                            self.process_tab = tab;
                                        }
                                    }
                                });
                            });
                    }

                    ui.add_space(5.0);
                    let proc = &mut self.processes[self.active_process];
                    let printer = &mut self.printers[self.active_printer];
                    let want = |label: &str| -> bool {
                        filter_q.is_empty() || label.to_ascii_lowercase().contains(&filter_q)
                    };

                    // --- QUALITY ---
                    if filtering || self.process_tab == ProcessTab::Quality {
                        if !filtering {
                            sub_heading(ui, "LAYER & LINE WIDTH", tokens);
                        }
                        if want("Layer height") {
                            dirty |= param_drag(ui, "Layer height", &mut proc.layer_height, 0.01, 0.04..=0.40, " mm", tokens);
                        }
                        if want("First layer height") {
                            dirty |= param_drag(ui, "First layer height", &mut proc.first_layer_height, 0.01, 0.08..=0.40, " mm", tokens);
                        }
                        if want("Default line width") {
                            dirty |= param_drag(ui, "Default line width", &mut proc.line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("First layer line width") {
                            dirty |= param_drag(ui, "First layer width", &mut proc.first_layer_line_width, 0.01, 0.25..=0.90, " mm", tokens);
                        }
                        if want("Outer wall line width") {
                            dirty |= param_drag(ui, "Outer wall width", &mut proc.outer_wall_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Inner wall line width") {
                            dirty |= param_drag(ui, "Inner wall width", &mut proc.inner_wall_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Top surface line width") {
                            dirty |= param_drag(ui, "Top surface width", &mut proc.top_surface_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Infill line width") {
                            dirty |= param_drag(ui, "Infill line width", &mut proc.infill_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Internal solid infill line width") {
                            dirty |= param_drag(ui, "Solid infill width", &mut proc.solid_infill_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Support line width") {
                            dirty |= param_drag(ui, "Support line width", &mut proc.support_line_width, 0.01, 0.20..=0.90, " mm", tokens);
                        }
                        if want("Bridge line width") {
                            dirty |= param_drag(ui, "Bridge line width", &mut proc.bridge_line_width, 0.01, 0.20..=1.00, " mm", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "SEAM, WALLS & PRECISION", tokens);
                        }
                        if want("Seam position") {
                            dirty |= param_enum(ui, "Seam position", "seam_cb", &mut proc.seam_position, &SeamPosition::ALL, |v| v.label(), tokens);
                        }
                        if want("Staggered inner seams") {
                            dirty |= param_toggle(ui, "Staggered inner seams", &mut proc.staggered_inner_seams, tokens);
                        }
                        if want("Seam gap percentage") {
                            dirty |= param_drag(ui, "Seam gap", &mut proc.seam_gap_pct, 1.0, 0.0..=40.0, "%", tokens);
                        }
                        if want("Scarf joint seam invisible") {
                            dirty |= param_enum(ui, "Scarf joint seam", "scarf_cb", &mut proc.scarf_seam, &ScarfSeamMode::ALL, |v| v.label(), tokens);
                        }
                        if proc.scarf_seam != ScarfSeamMode::None || filtering {
                            if want("Scarf length") {
                                dirty |= param_drag(ui, "Scarf length", &mut proc.scarf_length, 0.5, 2.0..=30.0, " mm", tokens);
                            }
                            if want("Scarf angle threshold") {
                                dirty |= param_drag(ui, "Scarf angle thresh.", &mut proc.scarf_angle_threshold, 1.0, 0.0..=180.0, "°", tokens);
                            }
                            if want("Scarf steps") {
                                dirty |= param_usize(ui, "Scarf steps", &mut proc.scarf_steps, 2..=30, tokens);
                            }
                            if want("Scarf speed") {
                                dirty |= param_drag(ui, "Scarf speed", &mut proc.scarf_speed, 2.0, 20.0..=100.0, "%", tokens);
                            }
                            if want("Scarf flow ratio") {
                                dirty |= param_drag(ui, "Scarf flow ratio", &mut proc.scarf_flow_ratio, 0.02, 0.50..=1.20, "", tokens);
                            }
                        }
                        if want("Role based wipe speed") {
                            dirty |= param_toggle(ui, "Role-based wipe speed", &mut proc.role_based_wipe_speed, tokens);
                        }
                        if want("Wipe speed") {
                            dirty |= param_drag(ui, "Wipe speed", &mut proc.wipe_speed_pct, 2.0, 10.0..=150.0, "%", tokens);
                        }
                        if want("Wipe on loops") {
                            dirty |= param_toggle(ui, "Wipe on loops", &mut proc.wipe_on_loops, tokens);
                        }
                        if want("Wipe inward") {
                            dirty |= param_toggle(ui, "Wipe inward", &mut proc.wipe_inward, tokens);
                        }
                        if want("Wipe before external loop") {
                            dirty |= param_toggle(ui, "Wipe before external loop", &mut proc.wipe_before_external_loop, tokens);
                        }
                        if want("Wall generator Arachne Classic") {
                            dirty |= param_enum(ui, "Wall generator", "wgen_cb", &mut proc.wall_generator, &WallGenerator::ALL, |v| v.label(), tokens);
                        }
                        if proc.wall_generator == WallGenerator::Arachne || filtering {
                            if want("Wall transition length") {
                                dirty |= param_drag(ui, "Transition length", &mut proc.wall_transition_length_pct, 2.0, 20.0..=200.0, "%", tokens);
                            }
                            if want("Wall transition threshold angle") {
                                dirty |= param_drag(ui, "Transition angle", &mut proc.wall_transition_threshold_angle, 1.0, 1.0..=60.0, "°", tokens);
                            }
                            if want("Min wall width") {
                                dirty |= param_drag(ui, "Min wall width", &mut proc.min_wall_width_pct, 2.0, 50.0..=100.0, "%", tokens);
                            }
                            if want("Min feature size Arachne") {
                                dirty |= param_drag(ui, "Min feature size", &mut proc.min_feature_size_pct, 1.0, 5.0..=100.0, "%", tokens);
                            }
                        }
                        if want("Only one wall on first layer") {
                            dirty |= param_toggle(ui, "Only one wall first layer", &mut proc.only_one_wall_first_layer, tokens);
                        }
                        if want("Extra perimeters on overhangs") {
                            dirty |= param_toggle(ui, "Extra perimeters overhangs", &mut proc.extra_perimeters_on_overhangs, tokens);
                        }
                        if want("Wall printing order") {
                            dirty |= param_enum(ui, "Wall order", "word_cb", &mut proc.wall_order, &WallOrder::ALL, |v| v.label(), tokens);
                        }
                        if want("Precise wall") {
                            dirty |= param_toggle(ui, "Precise outer wall", &mut proc.precise_wall, tokens);
                        }
                        if want("Precise Z height") {
                            dirty |= param_toggle(ui, "Precise Z height", &mut proc.precise_z_height, tokens);
                        }
                        if want("Arc fitting G2 G3") {
                            dirty |= param_toggle(ui, "Arc fitting (G2/G3)", &mut proc.arc_fitting, tokens);
                        }
                        if want("Resolution tolerance") {
                            dirty |= param_drag(ui, "Resolution", &mut proc.resolution_mm, 0.002, 0.002..=0.10, " mm", tokens);
                        }
                        if want("Slice gap closing radius") {
                            dirty |= param_drag(ui, "Gap closing radius", &mut proc.slice_gap_closing_radius, 0.005, 0.0..=0.25, " mm", tokens);
                        }
                        if want("Overhang reverse curling") {
                            dirty |= param_toggle(ui, "Reverse on overhang", &mut proc.overhang_reverse, tokens);
                        }
                        if (proc.overhang_reverse || filtering) && want("Overhang reverse threshold") {
                            dirty |= param_drag(ui, "Reverse threshold", &mut proc.overhang_reverse_threshold_pct, 2.0, 10.0..=100.0, "%", tokens);
                        }
                        if want("Elephant foot compensation") {
                            dirty |= param_drag(ui, "Elephant foot comp.", &mut proc.elephant_foot_compensation, 0.01, 0.0..=1.0, " mm", tokens);
                        }
                        if want("Elephant foot compensation layers") {
                            dirty |= param_usize(ui, "Elephant foot layers", &mut proc.elephant_foot_compensation_layers, 1..=5, tokens);
                        }
                        if want("X-Y first layer compensation") {
                            dirty |= param_drag(ui, "X-Y first layer comp.", &mut proc.xy_first_layer_compensation, 0.01, -0.50..=0.50, " mm", tokens);
                        }
                        if want("X-Y contour compensation") {
                            dirty |= param_drag(ui, "X-Y contour comp.", &mut proc.xy_contour_compensation, 0.01, -1.0..=1.0, " mm", tokens);
                        }
                        if want("X-Y hole compensation") {
                            dirty |= param_drag(ui, "X-Y hole comp.", &mut proc.xy_hole_compensation, 0.01, -1.0..=1.0, " mm", tokens);
                        }
                        if want("Convert holes to polyholes") {
                            dirty |= param_toggle(ui, "Convert holes to polyholes", &mut proc.convert_holes_to_polyholes, tokens);
                        }
                        if want("Bridge flow") {
                            dirty |= param_drag(ui, "Bridge flow", &mut proc.bridge_flow, 0.02, 0.5..=1.3, "", tokens);
                        }
                        if want("Bridge density") {
                            dirty |= param_drag(ui, "Bridge density", &mut proc.bridge_density_pct, 2.0, 25.0..=150.0, "%", tokens);
                        }
                        if want("Bridge angle") {
                            dirty |= param_drag(ui, "Bridge angle", &mut proc.bridge_angle_deg, 5.0, 0.0..=180.0, "°", tokens);
                        }
                        if want("Thick bridges") {
                            dirty |= ui.checkbox(&mut proc.thick_bridges, "Thick bridges").changed();
                        }
                        if want("Counterbore hole bridging") {
                            dirty |= param_enum(ui, "Counterbore bridging", "cbore_cb", &mut proc.counterbore_hole_bridging, &CounterboreBridging::ALL, |v| v.label(), tokens);
                        }
                        if want("Avoid crossing wall detour") {
                            dirty |= ui.checkbox(&mut proc.avoid_crossing_wall, "Avoid crossing walls").changed();
                        }
                        if (proc.avoid_crossing_wall || filtering) && want("Avoid crossing wall max detour") {
                            dirty |= param_drag(ui, "Max detour (0=off)", &mut proc.avoid_crossing_wall_max_detour, 5.0, 0.0..=300.0, " mm", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "FLOW RATIOS", tokens);
                        }
                        if want("First layer flow ratio") {
                            dirty |= param_drag(ui, "First layer flow", &mut proc.first_layer_flow_ratio, 0.01, 0.50..=1.50, "", tokens);
                        }
                        if want("Top surface flow ratio") {
                            dirty |= param_drag(ui, "Top surface flow", &mut proc.top_solid_infill_flow_ratio, 0.01, 0.50..=1.50, "", tokens);
                        }
                        if want("Bottom surface flow ratio") {
                            dirty |= param_drag(ui, "Bottom surface flow", &mut proc.bottom_solid_infill_flow_ratio, 0.01, 0.50..=1.50, "", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "TOP SURFACE IRONING", tokens);
                        }
                        if want("Ironing top surface") {
                            dirty |= ui.checkbox(&mut proc.ironing_enabled, "Enable top surface ironing").changed();
                        }
                        if proc.ironing_enabled || filtering {
                            if want("Ironing type") {
                                dirty |= param_enum(ui, "Ironing type", "iron_cb", &mut proc.ironing_type, &IroningType::ALL, |v| v.label(), tokens);
                            }
                            if want("Ironing pattern rectilinear concentric") {
                                dirty |= param_enum(ui, "Ironing pattern", "ironpat_cb", &mut proc.ironing_pattern, &IroningPattern::ALL, |v| v.label(), tokens);
                            }
                            if want("Ironing angle") {
                                dirty |= param_drag(ui, "Ironing angle (-1=Auto)", &mut proc.ironing_angle, 5.0, -1.0..=180.0, "°", tokens);
                            }
                            if want("Ironing inset") {
                                dirty |= param_drag(ui, "Ironing inset", &mut proc.ironing_inset, 0.02, 0.0..=2.0, " mm", tokens);
                            }
                            if want("Ironing speed") {
                                dirty |= param_drag(ui, "Ironing speed", &mut proc.ironing_speed, 1.0, 10.0..=80.0, " mm/s", tokens);
                            }
                            if want("Ironing flow") {
                                dirty |= param_drag(ui, "Ironing flow", &mut proc.ironing_flow_pct, 1.0, 2.0..=30.0, "%", tokens);
                            }
                            if want("Ironing line spacing") {
                                dirty |= param_drag(ui, "Ironing spacing", &mut proc.ironing_spacing, 0.01, 0.08..=0.40, " mm", tokens);
                            }
                        }
                    }

                    // --- STRENGTH ---
                    if filtering || self.process_tab == ProcessTab::Strength {
                        if !filtering {
                            sub_heading(ui, "WALLS & SHELLS", tokens);
                        }
                        if want("Wall loops perimeters") {
                            dirty |= param_usize(ui, "Wall loops", &mut proc.wall_loops, 1..=12, tokens);
                        }
                        if want("Alternate extra wall") {
                            dirty |= ui.checkbox(&mut proc.alternate_extra_wall, "Alternate extra wall").changed();
                        }
                        if want("Ensure vertical shell thickness") {
                            dirty |= ui.checkbox(&mut proc.ensure_vertical_shell_thickness, "Ensure vertical shell thickness").changed();
                        }
                        if want("Detect thin walls") {
                            dirty |= ui.checkbox(&mut proc.detect_thin_wall, "Detect thin walls").changed();
                        }
                        if want("Only one wall on top surfaces") {
                            dirty |= ui.checkbox(&mut proc.only_one_wall_top, "Only one wall on top").changed();
                        }
                        if want("Detect overhang wall") {
                            dirty |= ui.checkbox(&mut proc.detect_overhang_wall, "Detect overhang walls").changed();
                        }
                        if want("Top shell layers") {
                            dirty |= param_usize(ui, "Top shell layers", &mut proc.top_shell_layers, 0..=16, tokens);
                        }
                        if want("Top shell thickness") {
                            dirty |= param_drag(ui, "Top shell min thick", &mut proc.top_shell_thickness, 0.1, 0.0..=4.0, " mm", tokens);
                        }
                        if want("Bottom shell layers") {
                            dirty |= param_usize(ui, "Bottom shell layers", &mut proc.bottom_shell_layers, 0..=16, tokens);
                        }
                        if want("Bottom shell thickness") {
                            dirty |= param_drag(ui, "Bottom shell thick", &mut proc.bottom_shell_thickness, 0.1, 0.0..=4.0, " mm", tokens);
                        }
                        if want("Top surface pattern") {
                            dirty |= param_enum(ui, "Top pattern", "toppat_cb", &mut proc.top_surface_pattern, &SurfacePattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Bottom surface pattern") {
                            dirty |= param_enum(ui, "Bottom pattern", "botpat_cb", &mut proc.bottom_surface_pattern, &SurfacePattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Internal solid infill pattern") {
                            dirty |= param_enum(ui, "Internal solid pattern", "intsol_cb", &mut proc.internal_solid_infill_pattern, &SurfacePattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Infill anchor length") {
                            dirty |= param_drag(ui, "Infill anchor", &mut proc.infill_anchor_mm, 5.0, 0.0..=1000.0, " mm", tokens);
                        }
                        if want("Max infill anchor length") {
                            dirty |= param_drag(ui, "Max infill anchor", &mut proc.infill_anchor_max_mm, 1.0, 0.0..=200.0, " mm", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "SPARSE INFILL", tokens);
                        }
                        if want("Sparse infill density") {
                            dirty |= param_drag(ui, "Infill density", &mut proc.sparse_infill_density, 1.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("Sparse infill pattern gyroid grid cubic honeycomb") {
                            dirty |= param_enum(ui, "Infill pattern", "infill_pat", &mut proc.sparse_infill_pattern, &InfillPattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Sparse infill multiline") {
                            dirty |= param_usize(ui, "Infill multiline", &mut proc.fill_multiline, 1..=4, tokens);
                        }
                        if want("Infill wall overlap") {
                            dirty |= param_drag(ui, "Infill/wall overlap", &mut proc.infill_wall_overlap_pct, 1.0, 0.0..=50.0, "%", tokens);
                        }
                        if want("Top bottom infill wall overlap") {
                            dirty |= param_drag(ui, "Top/bot wall overlap", &mut proc.top_bottom_infill_wall_overlap_pct, 1.0, 0.0..=60.0, "%", tokens);
                        }
                        if want("Infill direction angle") {
                            dirty |= param_drag(ui, "Infill angle", &mut proc.infill_direction_deg, 5.0, 0.0..=180.0, "°", tokens);
                        }
                        if want("Infill rotate angle per layer") {
                            dirty |= param_drag(ui, "Rotate angle/layer", &mut proc.infill_rotate_angle, 5.0, 0.0..=180.0, "°", tokens);
                        }
                        if want("Infill combination layers") {
                            dirty |= param_usize(ui, "Infill combination", &mut proc.infill_combination, 1..=4, tokens);
                        }
                        if want("Solid infill threshold area") {
                            dirty |= param_drag(ui, "Solid thresh. area", &mut proc.solid_infill_threshold_area, 1.0, 0.0..=200.0, " mm²", tokens);
                        }
                        if want("Detect narrow internal solid infill") {
                            dirty |= param_toggle(ui, "Detect narrow solid infill", &mut proc.detect_narrow_internal_solid_infill, tokens);
                        }
                        if want("Filter out tiny gaps") {
                            dirty |= param_drag(ui, "Filter out tiny gaps", &mut proc.filter_out_gap_fill, 0.1, 0.0..=5.0, " mm", tokens);
                        }
                    }

                    // --- SPEED & ACCELERATION ---
                    if filtering || self.process_tab == ProcessTab::Speed {
                        if !filtering {
                            sub_heading(ui, "PRINT SPEEDS", tokens);
                        }
                        if want("First layer speed") {
                            dirty |= param_drag(ui, "First layer", &mut proc.first_layer_speed, 2.0, 15.0..=150.0, " mm/s", tokens);
                        }
                        if want("First layer infill speed") {
                            dirty |= param_drag(ui, "First layer infill", &mut proc.first_layer_infill_speed, 5.0, 20.0..=200.0, " mm/s", tokens);
                        }
                        if want("Number of slow layers") {
                            dirty |= param_usize(ui, "Slow layers", &mut proc.slow_down_layers, 0..=10, tokens);
                        }
                        if want("Outer wall speed") {
                            dirty |= param_drag(ui, "Outer wall", &mut proc.outer_wall_speed, 5.0, 20.0..=400.0, " mm/s", tokens);
                        }
                        if want("Inner wall speed") {
                            dirty |= param_drag(ui, "Inner wall", &mut proc.inner_wall_speed, 5.0, 30.0..=500.0, " mm/s", tokens);
                        }
                        if want("Small perimeters speed") {
                            dirty |= param_drag(ui, "Small perimeters", &mut proc.small_perimeter_speed_pct, 2.0, 20.0..=100.0, "%", tokens);
                        }
                        if want("Small perimeter threshold") {
                            dirty |= param_drag(ui, "Small perim. thresh", &mut proc.small_perimeter_threshold, 0.5, 0.0..=30.0, " mm", tokens);
                        }
                        if want("Sparse infill speed") {
                            dirty |= param_drag(ui, "Sparse infill", &mut proc.infill_speed, 5.0, 40.0..=600.0, " mm/s", tokens);
                        }
                        if want("Internal solid infill speed") {
                            dirty |= param_drag(ui, "Solid infill", &mut proc.solid_infill_speed, 5.0, 30.0..=450.0, " mm/s", tokens);
                        }
                        if want("Top surface speed") {
                            dirty |= param_drag(ui, "Top surface", &mut proc.top_surface_speed, 5.0, 20.0..=250.0, " mm/s", tokens);
                        }
                        if want("Gap infill speed") {
                            dirty |= param_drag(ui, "Gap infill", &mut proc.gap_infill_speed, 5.0, 20.0..=300.0, " mm/s", tokens);
                        }
                        if want("Bridge speed") {
                            dirty |= param_drag(ui, "Bridging", &mut proc.bridge_speed, 2.0, 10.0..=120.0, " mm/s", tokens);
                        }
                        if want("Internal bridge speed") {
                            dirty |= param_drag(ui, "Internal bridge", &mut proc.internal_bridge_speed, 2.0, 10.0..=180.0, " mm/s", tokens);
                        }
                        if want("Support speed") {
                            dirty |= param_drag(ui, "Support", &mut proc.support_speed, 5.0, 20.0..=300.0, " mm/s", tokens);
                        }
                        if want("Support interface speed") {
                            dirty |= param_drag(ui, "Support interface", &mut proc.support_interface_speed, 5.0, 20.0..=200.0, " mm/s", tokens);
                        }
                        if want("Travel speed") {
                            dirty |= param_drag(ui, "Travel", &mut proc.travel_speed, 10.0, 80.0..=800.0, " mm/s", tokens);
                        }
                        if want("Initial layer travel speed") {
                            dirty |= param_drag(ui, "1st layer travel", &mut proc.initial_layer_travel_speed_pct, 5.0, 20.0..=150.0, "%", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "OVERHANG SPEEDS", tokens);
                        }
                        if want("Enable overhang speed") {
                            dirty |= param_toggle(ui, "Slow down for overhangs", &mut proc.enable_overhang_speed, tokens);
                        }
                        if want("Slow down for curled perimeters") {
                            dirty |= param_toggle(ui, "Slow down curled perimeters", &mut proc.slowdown_for_curled_perimeters, tokens);
                        }
                        if want("Overhang speed 10-25%") {
                            dirty |= param_drag(ui, "Overhang 10-25%", &mut proc.overhang_speed_10_25, 2.0, 10.0..=150.0, " mm/s", tokens);
                        }
                        if want("Overhang speed 25-50%") {
                            dirty |= param_drag(ui, "Overhang 25-50%", &mut proc.overhang_speed_25_50, 2.0, 10.0..=120.0, " mm/s", tokens);
                        }
                        if want("Overhang speed 50-75%") {
                            dirty |= param_drag(ui, "Overhang 50-75%", &mut proc.overhang_speed_50_75, 1.0, 5.0..=80.0, " mm/s", tokens);
                        }
                        if want("Overhang speed 75-100%") {
                            dirty |= param_drag(ui, "Overhang 75-100%", &mut proc.overhang_speed_75_100, 1.0, 5.0..=60.0, " mm/s", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "ACCELERATION & JERK", tokens);
                        }
                        if want("Normal printing acceleration") {
                            dirty |= param_drag(ui, "Normal accel", &mut proc.normal_accel, 250.0, 500.0..=40_000.0, " mm/s²", tokens);
                        }
                        if want("Outer wall acceleration") {
                            dirty |= param_drag(ui, "Outer wall accel", &mut proc.outer_wall_accel, 250.0, 500.0..=25_000.0, " mm/s²", tokens);
                        }
                        if want("Inner wall acceleration") {
                            dirty |= param_drag(ui, "Inner wall accel", &mut proc.inner_wall_accel, 250.0, 500.0..=30_000.0, " mm/s²", tokens);
                        }
                        if want("Sparse infill acceleration") {
                            dirty |= param_drag(ui, "Sparse infill accel", &mut proc.sparse_infill_accel, 250.0, 500.0..=35_000.0, " mm/s²", tokens);
                        }
                        if want("Internal solid infill acceleration") {
                            dirty |= param_drag(ui, "Internal solid accel", &mut proc.internal_solid_infill_accel, 250.0, 500.0..=25_000.0, " mm/s²", tokens);
                        }
                        if want("Travel speed Z") {
                            dirty |= param_drag(ui, "Z travel speed (0=Auto)", &mut proc.travel_speed_z, 1.0, 0.0..=60.0, " mm/s", tokens);
                        }
                        if want("Bridge acceleration") {
                            dirty |= param_drag(ui, "Bridge accel", &mut proc.bridge_accel, 100.0, 200.0..=15_000.0, " mm/s²", tokens);
                        }
                        if want("First layer acceleration") {
                            dirty |= param_drag(ui, "First layer accel", &mut proc.first_layer_accel, 100.0, 200.0..=5_000.0, " mm/s²", tokens);
                        }
                        if want("Top surface acceleration") {
                            dirty |= param_drag(ui, "Top surface accel", &mut proc.top_surface_accel, 100.0, 300.0..=15_000.0, " mm/s²", tokens);
                        }
                        if want("Travel acceleration") {
                            dirty |= param_drag(ui, "Travel accel", &mut proc.travel_accel, 250.0, 500.0..=40_000.0, " mm/s²", tokens);
                        }
                        if want("Accel to decel cruise") {
                            dirty |= ui.checkbox(&mut proc.accel_to_decel_enable, "Enable accel-to-decel").changed();
                        }
                        if proc.accel_to_decel_enable || filtering {
                            if want("Accel to decel factor") {
                                dirty |= param_drag(ui, "Accel-to-decel", &mut proc.accel_to_decel_factor, 5.0, 10.0..=100.0, "%", tokens);
                            }
                        }
                        if want("Extrusion rate smoothing ERS") {
                            dirty |= param_drag(ui, "Extrusion smoothing", &mut proc.extrusion_rate_smoothing, 10.0, 0.0..=1000.0, " mm³/s²", tokens);
                        }
                        if want("XY Jerk") {
                            dirty |= param_drag(ui, "Default XY Jerk", &mut proc.xy_jerk, 0.5, 2.0..=25.0, " mm/s", tokens);
                        }
                        if want("First layer jerk") {
                            dirty |= param_drag(ui, "First layer jerk", &mut proc.first_layer_jerk, 0.5, 1.0..=25.0, " mm/s", tokens);
                        }
                        if want("Outer wall jerk") {
                            dirty |= param_drag(ui, "Outer wall jerk", &mut proc.outer_wall_jerk, 0.5, 1.0..=25.0, " mm/s", tokens);
                        }
                        if want("Inner wall jerk") {
                            dirty |= param_drag(ui, "Inner wall jerk", &mut proc.inner_wall_jerk, 0.5, 1.0..=25.0, " mm/s", tokens);
                        }
                        if want("Infill jerk") {
                            dirty |= param_drag(ui, "Infill jerk", &mut proc.infill_jerk, 0.5, 1.0..=30.0, " mm/s", tokens);
                        }
                        if want("Top surface jerk") {
                            dirty |= param_drag(ui, "Top surface jerk", &mut proc.top_surface_jerk, 0.5, 1.0..=25.0, " mm/s", tokens);
                        }
                        if want("Travel jerk") {
                            dirty |= param_drag(ui, "Travel jerk", &mut proc.travel_jerk, 0.5, 1.0..=30.0, " mm/s", tokens);
                        }
                    }

                    // --- SUPPORT ---
                    if filtering || self.process_tab == ProcessTab::Support {
                        if !filtering {
                            sub_heading(ui, "SUPPORT", tokens);
                        }
                        if want("Enable support") {
                            dirty |= ui.checkbox(&mut proc.enable_support, "Enable support").changed();
                        }
                        if want("Support type tree organic normal manual auto") {
                            dirty |= param_enum(ui, "Type", "suptype_cb", &mut proc.support_type, &SupportType::ALL, |v| v.label(), tokens);
                        }
                        if want("Support style grid snug organic slim strong hybrid") {
                            dirty |= param_enum(ui, "Style", "supstyle_cb", &mut proc.support_style, &SupportStyle::ALL, |v| v.label(), tokens);
                        }
                        if want("Threshold angle overhang") {
                            dirty |= param_drag(ui, "Threshold angle", &mut proc.overhang_threshold_deg, 1.0, 0.0..=89.0, "°", tokens);
                        }
                        if want("Threshold overlap support") {
                            dirty |= param_drag(ui, "Threshold overlap", &mut proc.support_threshold_overlap_pct, 2.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("On build plate only support") {
                            dirty |= ui.checkbox(&mut proc.support_on_build_plate_only, "On build plate only").changed();
                        }
                        if want("Support critical regions only") {
                            dirty |= ui.checkbox(&mut proc.support_critical_regions_only, "Support critical regions only").changed();
                        }
                        if want("Remove small overhangs ignore") {
                            dirty |= ui.checkbox(&mut proc.remove_small_overhangs, "Remove small overhangs").changed();
                        }
                        if want("Dont support bridges") {
                            dirty |= ui.checkbox(&mut proc.dont_support_bridges, "Don't support bridges").changed();
                        }
                        if want("Max bridge length") {
                            dirty |= param_drag(ui, "Max bridge length", &mut proc.max_bridge_length, 0.5, 2.0..=40.0, " mm", tokens);
                        }
                        if want("Initial layer density raft first layer") {
                            dirty |= param_drag(ui, "Initial layer density", &mut proc.raft_first_layer_density, 5.0, 20.0..=100.0, "%", tokens);
                        }
                        if want("Initial layer expansion raft first layer") {
                            dirty |= param_drag(ui, "Initial layer expansion", &mut proc.raft_first_layer_expansion, 0.25, 0.0..=10.0, " mm", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "RAFT", tokens);
                        }
                        if want("Raft layers") {
                            dirty |= param_usize(ui, "Raft layers", &mut proc.raft_layers, 0..=10, tokens);
                        }
                        if proc.raft_layers > 0 || filtering {
                            if want("Raft contact Z distance") {
                                dirty |= param_drag(ui, "Raft contact Z", &mut proc.raft_contact_z, 0.02, 0.0..=0.50, " mm", tokens);
                            }
                            if want("Raft expansion") {
                                dirty |= param_drag(ui, "Raft expansion", &mut proc.raft_expansion, 0.25, 0.0..=12.0, " mm", tokens);
                            }
                        }

                        if !filtering {
                            sub_heading(ui, "FILAMENT FOR SUPPORTS", tokens);
                        }
                        if want("Support raft base filament extruder") {
                            dirty |= param_usize(ui, "Support/raft base (0=Def)", &mut proc.support_filament, 0..=4, tokens);
                        }
                        if want("Support raft interface filament extruder") {
                            dirty |= param_usize(ui, "Support/raft iface (0=Def)", &mut proc.support_interface_filament, 0..=4, tokens);
                        }
                        if want("Dont use interface filament for body") {
                            dirty |= ui.checkbox(&mut proc.support_interface_not_for_body, "Keep base off interface fil.").changed();
                        }

                        if proc.support_type.is_tree() || filtering {
                            if !filtering {
                                sub_heading(ui, "TREE SUPPORT", tokens);
                            }
                            if want("Tree support branch distance") {
                                dirty |= param_drag(ui, "Branch distance", &mut proc.tree_branch_distance, 0.5, 1.0..=20.0, " mm", tokens);
                            }
                            if want("Tree support branch diameter") {
                                dirty |= param_drag(ui, "Branch diameter", &mut proc.tree_branch_diameter, 0.5, 1.5..=16.0, " mm", tokens);
                            }
                            if want("Tree support branch angle") {
                                dirty |= param_drag(ui, "Branch angle", &mut proc.tree_branch_angle, 1.0, 15.0..=65.0, "°", tokens);
                            }
                            if want("Tree support branch diameter angle") {
                                dirty |= param_drag(ui, "Branch diam. angle", &mut proc.tree_branch_diameter_angle, 0.5, 0.0..=20.0, "°", tokens);
                            }
                            if want("Tree support branch density top rate") {
                                dirty |= param_drag(ui, "Branch density", &mut proc.tree_support_top_rate, 5.0, 5.0..=100.0, "%", tokens);
                            }
                            if want("Tree support tip diameter") {
                                dirty |= param_drag(ui, "Tip diameter", &mut proc.tree_tip_diameter, 0.1, 0.4..=5.0, " mm", tokens);
                            }
                            if want("Tree support wall loops count") {
                                dirty |= param_usize(ui, "Tree wall loops (0=Auto)", &mut proc.tree_support_wall_count, 0..=3, tokens);
                            }
                            if want("Tree support adaptive layer height") {
                                dirty |= ui.checkbox(&mut proc.tree_support_adaptive_layer_height, "Adaptive layer height").changed();
                            }
                            if want("Tree support auto brim") {
                                dirty |= ui.checkbox(&mut proc.tree_support_auto_brim, "Auto tree brim").changed();
                            }
                            if want("Tree support brim width") {
                                dirty |= param_drag(ui, "Tree brim width", &mut proc.tree_support_brim_width, 0.5, 0.0..=10.0, " mm", tokens);
                            }
                        }

                        if !filtering {
                            sub_heading(ui, "ADVANCED & INTERFACE", tokens);
                        }
                        if want("Support base pattern rectilinear grid honeycomb lightning hollow") {
                            dirty |= param_enum(ui, "Base pattern", "suppat_cb", &mut proc.support_pattern, &SupportPattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Support base pattern spacing") {
                            dirty |= param_drag(ui, "Base pattern spacing", &mut proc.support_base_pattern_spacing, 0.25, 0.8..=8.0, " mm", tokens);
                        }
                        if want("Support density") {
                            dirty |= param_drag(ui, "Support density", &mut proc.support_density, 1.0, 5.0..=50.0, "%", tokens);
                        }
                        if want("Support wall loops") {
                            dirty |= param_usize(ui, "Support wall loops", &mut proc.support_wall_loops, 0..=3, tokens);
                        }
                        if !proc.support_type.is_tree() || filtering {
                            if want("Normal support expansion") {
                                dirty |= param_drag(ui, "Normal expansion", &mut proc.support_expansion, 0.25, 0.0..=10.0, " mm", tokens);
                            }
                        }
                        if want("Support top Z distance") {
                            dirty |= param_drag(ui, "Top Z distance", &mut proc.support_top_z_distance, 0.02, 0.0..=0.60, " mm", tokens);
                        }
                        if want("Support bottom Z distance") {
                            dirty |= param_drag(ui, "Bottom Z distance", &mut proc.support_bottom_z_distance, 0.02, 0.0..=0.60, " mm", tokens);
                        }
                        if want("Top interface layers") {
                            dirty |= param_usize(ui, "Top interface layers", &mut proc.support_interface_layers, 0..=6, tokens);
                        }
                        if want("Bottom interface layers") {
                            dirty |= param_usize(ui, "Bottom interface layers", &mut proc.support_interface_bottom_layers, 0..=6, tokens);
                        }
                        if want("Support interface pattern auto rectilinear concentric interlaced grid") {
                            dirty |= param_enum(ui, "Interface pattern", "supipat_cb", &mut proc.support_interface_pattern, &SupportInterfacePattern::ALL, |v| v.label(), tokens);
                        }
                        if want("Support interface loop pattern") {
                            dirty |= ui.checkbox(&mut proc.support_interface_loop_pattern, "Interface loop pattern").changed();
                        }
                        if want("Top interface spacing") {
                            dirty |= param_drag(ui, "Top interface spacing", &mut proc.support_interface_spacing, 0.05, 0.20..=1.50, " mm", tokens);
                        }
                        if want("Bottom interface spacing") {
                            dirty |= param_drag(ui, "Bottom interface spacing", &mut proc.support_bottom_interface_spacing, 0.05, 0.20..=1.50, " mm", tokens);
                        }
                        if want("Support object XY distance") {
                            dirty |= param_drag(ui, "Support/object XY dist.", &mut proc.support_xy_distance, 0.02, 0.15..=1.50, " mm", tokens);
                        }
                        if want("Support object first layer gap") {
                            dirty |= param_drag(ui, "First layer XY gap", &mut proc.support_object_first_layer_gap, 0.02, 0.10..=1.50, " mm", tokens);
                        }
                        if want("Independent support layer height") {
                            dirty |= ui.checkbox(&mut proc.independent_support_layer_height, "Independent support layer H").changed();
                        }

                        if !filtering {
                            sub_heading(ui, "SUPPORT IRONING", tokens);
                        }
                        if want("Enable support ironing") {
                            dirty |= ui.checkbox(&mut proc.support_ironing, "Enable support ironing").changed();
                        }
                        if proc.support_ironing || filtering {
                            if want("Support ironing pattern") {
                                dirty |= param_enum(ui, "Ironing pattern", "supiron_cb", &mut proc.support_ironing_pattern, &SupportIroningPattern::ALL, |v| v.label(), tokens);
                            }
                            if want("Support ironing flow") {
                                dirty |= param_drag(ui, "Ironing flow", &mut proc.support_ironing_flow_pct, 1.0, 5.0..=35.0, "%", tokens);
                            }
                            if want("Support ironing spacing") {
                                dirty |= param_drag(ui, "Ironing spacing", &mut proc.support_ironing_spacing, 0.02, 0.06..=0.40, " mm", tokens);
                            }
                        }
                    }

                    // --- COOLING ---
                    if filtering || self.process_tab == ProcessTab::Cooling {
                        if !filtering {
                            sub_heading(ui, "PART COOLING FAN", tokens);
                        }
                        if want("Min fan speed cooling") {
                            dirty |= param_drag(ui, "Min fan speed", &mut proc.min_fan_speed_pct, 2.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("Max fan speed cooling") {
                            dirty |= param_drag(ui, "Max fan speed", &mut proc.max_fan_speed_pct, 2.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("Disable fan first layers cooling") {
                            dirty |= param_usize(ui, "No cooling layers", &mut proc.disable_fan_first_layers, 0..=10, tokens);
                        }
                        if want("Full fan speed at layer cooling") {
                            dirty |= param_usize(ui, "Full fan at layer", &mut proc.full_fan_speed_at_layer, 1..=15, tokens);
                        }
                        if want("Overhang cooling fan") {
                            dirty |= param_drag(ui, "Overhang fan", &mut proc.overhang_fan_pct, 2.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("Auxiliary part cooling fan") {
                            dirty |= param_drag(ui, "Aux part fan", &mut proc.aux_part_fan_pct, 5.0, 0.0..=100.0, "%", tokens);
                        }
                        if want("Exhaust chamber fan") {
                            dirty |= param_drag(ui, "Exhaust fan", &mut proc.exhaust_fan_pct, 5.0, 0.0..=100.0, "%", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "LAYER TIME & SLOWDOWN", tokens);
                        }
                        if want("Slow down printing for better layer cooling") {
                            dirty |= ui.checkbox(&mut proc.slow_down_for_cooling, "Slow down for layer cooling").changed();
                        }
                        if want("Min layer time cooling") {
                            dirty |= param_drag(ui, "Min layer time", &mut proc.min_layer_time_s, 0.5, 0.0..=30.0, " s", tokens);
                        }
                        if want("Min print speed cooling") {
                            dirty |= param_drag(ui, "Min print speed", &mut proc.min_print_speed, 1.0, 5.0..=60.0, " mm/s", tokens);
                        }
                    }

                    // --- MULTIMATERIAL ---
                    if filtering || self.process_tab == ProcessTab::Multimaterial {
                        if !filtering {
                            sub_heading(ui, "WIPE / PRIME TOWER", tokens);
                        }
                        if want("Prime tower wipe tower") {
                            dirty |= ui.checkbox(&mut proc.prime_tower, "Enable prime / wipe tower").changed();
                        }
                        if proc.prime_tower || filtering {
                            if want("Prime tower width") {
                                dirty |= param_drag(ui, "Tower width", &mut proc.prime_tower_width, 1.0, 12.0..=80.0, " mm", tokens);
                            }
                            if want("Prime volume purge") {
                                dirty |= param_drag(ui, "Prime volume", &mut proc.prime_volume, 5.0, 10.0..=150.0, " mm³", tokens);
                            }
                            if want("Wipe tower position X") {
                                dirty |= param_drag(ui, "Tower pos X", &mut proc.wipe_tower_x, 5.0, 10.0..=400.0, " mm", tokens);
                            }
                            if want("Wipe tower position Y") {
                                dirty |= param_drag(ui, "Tower pos Y", &mut proc.wipe_tower_y, 5.0, 10.0..=400.0, " mm", tokens);
                            }
                            if want("Wipe tower brim width") {
                                dirty |= param_drag(ui, "Tower brim width", &mut proc.wipe_tower_brim_width, 0.5, 0.0..=10.0, " mm", tokens);
                            }
                            if want("Wipe tower rotation angle") {
                                dirty |= param_drag(ui, "Tower rotation", &mut proc.wipe_tower_rotation_angle, 5.0, 0.0..=360.0, "°", tokens);
                            }
                            if want("Wipe tower cone angle") {
                                dirty |= param_drag(ui, "Tower cone angle", &mut proc.wipe_tower_cone_angle, 1.0, 0.0..=45.0, "°", tokens);
                            }
                            if want("Wipe tower max purge speed") {
                                dirty |= param_drag(ui, "Max purge speed", &mut proc.wipe_tower_max_purge_speed, 5.0, 5.0..=150.0, " mm³/s", tokens);
                            }
                            if want("Wipe tower no sparse layers") {
                                dirty |= ui.checkbox(&mut proc.wipe_tower_no_sparse_layers, "No sparse layers").changed();
                            }
                        }

                        if !filtering {
                            sub_heading(ui, "FILAMENT ASSIGNMENT & FLUSH", tokens);
                        }
                        if want("Support filament slot") {
                            dirty |= param_usize(ui, "Support filament (0=auto)", &mut proc.support_filament, 0..=8, tokens);
                        }
                        if want("Support interface filament slot") {
                            dirty |= param_usize(ui, "Interface filament (0=auto)", &mut proc.support_interface_filament, 0..=8, tokens);
                        }
                        if want("Flush multiplier volume") {
                            dirty |= param_drag(ui, "Flush multiplier", &mut proc.flush_multiplier, 0.05, 0.0..=3.0, "×", tokens);
                        }
                        if want("Flush into objects infill") {
                            dirty |= ui.checkbox(&mut proc.flush_into_infill, "Flush into object infill").changed();
                        }
                        if want("Flush into support") {
                            dirty |= ui.checkbox(&mut proc.flush_into_support, "Flush into support").changed();
                        }
                        if want("Flush into objects") {
                            dirty |= ui.checkbox(&mut proc.flush_into_objects, "Flush into objects").changed();
                        }
                        if want("Enable filament ramming") {
                            dirty |= ui.checkbox(&mut proc.enable_filament_ramming, "Enable filament ramming").changed();
                        }

                        if !filtering {
                            sub_heading(ui, "INTERLOCKING BEAM", tokens);
                        }
                        if want("Interlocking beam multimaterial") {
                            dirty |= ui.checkbox(&mut proc.interlocking_beam, "Enable interlocking beam").changed();
                        }
                        if proc.interlocking_beam || filtering {
                            if want("Interlocking beam width") {
                                dirty |= param_drag(ui, "Beam width", &mut proc.interlocking_beam_width, 0.25, 0.8..=8.0, " mm", tokens);
                            }
                            if want("Interlocking beam layer count") {
                                dirty |= param_usize(ui, "Beam layer interval", &mut proc.interlocking_beam_layer_count, 1..=6, tokens);
                            }
                        }

                        if !filtering {
                            sub_heading(ui, "OOZE PREVENTION", tokens);
                        }
                        if want("Ooze prevention standby") {
                            dirty |= ui.checkbox(&mut proc.ooze_prevention, "Enable ooze prevention").changed();
                        }
                        if proc.ooze_prevention || filtering {
                            if want("Standby temperature delta") {
                                dirty |= param_drag(ui, "Standby temp delta", &mut proc.standby_temperature_delta, 1.0, -50.0..=0.0, " °C", tokens);
                            }
                        }
                    }

                    // --- OTHERS ---
                    if filtering || self.process_tab == ProcessTab::Others {
                        if !filtering {
                            sub_heading(ui, "BED ADHESION", tokens);
                        }
                        if want("Bed adhesion skirt brim raft") {
                            dirty |= param_enum(ui, "Bed adhesion", "adhesion_cb", &mut proc.adhesion, &AdhesionType::ALL, |v| v.label(), tokens);
                        }
                        if want("Skirt type combined per object") {
                            dirty |= param_enum(ui, "Skirt type", "skirttype_cb", &mut proc.skirt_type, &SkirtType::ALL, |v| v.label(), tokens);
                        }
                        if want("Skirt loops") {
                            dirty |= param_usize(ui, "Skirt loops", &mut proc.skirt_loops, 0..=12, tokens);
                        }
                        if want("Skirt height layers") {
                            dirty |= param_usize(ui, "Skirt height", &mut proc.skirt_height, 1..=20, tokens);
                        }
                        if want("Skirt distance") {
                            dirty |= param_drag(ui, "Skirt distance", &mut proc.skirt_distance, 0.5, 0.5..=20.0, " mm", tokens);
                        }
                        if want("Min skirt extrusion length") {
                            dirty |= param_drag(ui, "Min skirt length", &mut proc.min_skirt_length, 2.0, 0.0..=100.0, " mm", tokens);
                        }
                        if want("Draft shield wind ABS ASA") {
                            dirty |= param_enum(ui, "Draft shield", "draft_cb", &mut proc.draft_shield, &DraftShieldMode::ALL, |v| v.label(), tokens);
                        }
                        if want("Brim type auto outer inner") {
                            dirty |= param_enum(ui, "Brim type", "brimtype_cb", &mut proc.brim_type, &BrimType::ALL, |v| v.label(), tokens);
                        }
                        if want("Brim width") {
                            dirty |= param_drag(ui, "Brim width", &mut proc.brim_width, 0.5, 1.0..=20.0, " mm", tokens);
                        }
                        if want("Brim object gap") {
                            dirty |= param_drag(ui, "Brim-object gap", &mut proc.brim_object_gap, 0.02, 0.0..=0.50, " mm", tokens);
                        }
                        if proc.adhesion == AdhesionType::BrimEars || filtering {
                            if want("Brim ears max angle mouse ears") {
                                dirty |= param_drag(ui, "Brim ears max angle", &mut proc.brim_ears_max_angle, 5.0, 30.0..=175.0, "°", tokens);
                            }
                            if want("Brim ears detection length") {
                                dirty |= param_drag(ui, "Brim ears edge len", &mut proc.brim_ears_detection_length, 0.2, 0.5..=10.0, " mm", tokens);
                            }
                        }
                        if want("Raft layers") {
                            dirty |= param_usize(ui, "Raft layers", &mut proc.raft_layers, 0..=6, tokens);
                        }
                        if want("Raft contact Z distance") {
                            dirty |= param_drag(ui, "Raft contact Z", &mut proc.raft_contact_z, 0.02, 0.05..=0.40, " mm", tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "RETRACTION & MACHINE", tokens);
                        }
                        if want("Retraction length") {
                            dirty |= param_drag(ui, "Retraction len", &mut printer.retraction_length, 0.05, 0.0..=8.0, " mm", tokens);
                        }
                        if want("Retraction speed") {
                            dirty |= param_drag(ui, "Retraction speed", &mut printer.retraction_speed, 2.0, 10.0..=90.0, " mm/s", tokens);
                        }
                        if want("Deretraction speed") {
                            dirty |= param_drag(ui, "Deretraction spd", &mut printer.deretraction_speed, 2.0, 10.0..=90.0, " mm/s", tokens);
                        }
                        if want("Z-hop lift") {
                            dirty |= param_drag(ui, "Z-hop", &mut printer.z_hop, 0.05, 0.0..=2.0, " mm", tokens);
                        }
                        if want("Z-hop type auto slope spiral") {
                            dirty |= param_enum(ui, "Z-hop type", "zhop_cb", &mut printer.z_hop_type, &ZHopType::ALL, |v| v.label(), tokens);
                        }
                        if want("Wipe while retracting") {
                            dirty |= ui.checkbox(&mut printer.wipe_while_retracting, "Wipe while retracting").changed();
                        }
                        if want("Wipe distance") {
                            dirty |= param_drag(ui, "Wipe distance", &mut printer.wipe_distance, 0.1, 0.0..=6.0, " mm", tokens);
                        }
                        if want("Retract on layer change") {
                            dirty |= ui.checkbox(&mut printer.retract_on_layer_change, "Retract on layer change").changed();
                        }
                        if want("Min travel before retract") {
                            dirty |= param_drag(ui, "Min travel retract", &mut printer.min_travel_before_retract, 0.1, 0.2..=10.0, " mm", tokens);
                        }
                        if want("Reduce infill retraction") {
                            dirty |= ui.checkbox(&mut proc.reduce_infill_retraction, "Reduce infill retraction").changed();
                        }
                        if want("Chamber temperature") {
                            dirty |= param_drag(ui, "Chamber temp", &mut printer.chamber_temp, 1.0, 0.0..=80.0, " °C", tokens);
                        }
                        if want("G-code flavor Klipper Marlin Bambu") {
                            dirty |= param_enum(ui, "G-code flavor", "flavor_cb", &mut printer.gcode_flavor, &GcodeFlavor::ALL, |v| v.label(), tokens);
                        }

                        if !filtering {
                            sub_heading(ui, "SPECIAL MODES & G-CODE", tokens);
                        }
                        if want("Print sequence by layer by object") {
                            dirty |= param_enum(ui, "Print sequence", "seq_cb", &mut proc.print_sequence, &PrintSequence::ALL, |v| v.label(), tokens);
                        }
                        if want("Slicing mode regular even odd close holes") {
                            dirty |= param_enum(ui, "Slicing mode", "slicemode_cb", &mut proc.slicing_mode, &SlicingMode::ALL, |v| v.label(), tokens);
                        }
                        if want("Spiral vase mode") {
                            dirty |= ui.checkbox(&mut proc.spiral_vase_mode, "Spiral vase mode").changed();
                        }
                        if want("Prime tower") {
                            dirty |= ui.checkbox(&mut proc.prime_tower, "Enable prime tower").changed();
                        }
                        if want("Label objects exclude octoprint firmware") {
                            dirty |= param_enum(ui, "Label objects", "labelobj_cb", &mut proc.label_objects, &LabelObjectsMode::ALL, |v| v.label(), tokens);
                        }
                        if want("Verbose G-code comments") {
                            dirty |= param_toggle(ui, "Verbose G-code", &mut proc.verbose_gcode, tokens);
                        }
                        if want("Add line numbers G-code") {
                            dirty |= param_toggle(ui, "Add line numbers (N1..)", &mut proc.gcode_add_line_number, tokens);
                        }
                        if want("Skirt start angle") {
                            dirty |= param_drag(ui, "Skirt start angle", &mut proc.skirt_start_angle_deg, 5.0, -180.0..=180.0, "°", tokens);
                        }
                        if want("Brim outer only") {
                            dirty |= param_toggle(ui, "Outer brim only", &mut proc.brim_type_outer_only, tokens);
                        }
                        if want("Smooth timelapse") {
                            dirty |= param_toggle(ui, "Smooth timelapse mode", &mut proc.timelapse_type_smooth, tokens);
                        }
                        if want("Fuzzy skin texture") {
                            dirty |= param_enum(ui, "Fuzzy skin", "fuzzy_cb", &mut proc.fuzzy_skin, &FuzzySkinMode::ALL, |v| v.label(), tokens);
                        }
                        if proc.fuzzy_skin != FuzzySkinMode::None || filtering {
                            if want("Fuzzy skin noise type classic perlin billow ridged") {
                                dirty |= param_enum(ui, "Fuzzy noise", "fnoise_cb", &mut proc.fuzzy_skin_noise_type, &FuzzySkinNoise::ALL, |v| v.label(), tokens);
                            }
                            if want("Fuzzy skin first layer") {
                                dirty |= ui.checkbox(&mut proc.fuzzy_skin_first_layer, "Fuzzy skin on first layer").changed();
                            }
                            if want("Fuzzy skin thickness") {
                                dirty |= param_drag(ui, "Fuzzy thickness", &mut proc.fuzzy_skin_thickness, 0.02, 0.05..=1.0, " mm", tokens);
                            }
                            if want("Fuzzy skin point distance") {
                                dirty |= param_drag(ui, "Fuzzy point dist", &mut proc.fuzzy_skin_point_dist, 0.05, 0.2..=2.0, " mm", tokens);
                            }
                        }
                        if want("Filename format template gcode") {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Filename format").size(12.5).color(tokens.text_secondary));
                                ui.add(egui::TextEdit::singleline(&mut proc.filename_format).desired_width(145.0));
                            });
                        }
                    }
                });

                if dirty {
                    self.project_dirty = true;
                    // Propagate active filament color to objects using slot 0
                    let col = self.filaments[self.active_filament].color;
                    let plate = self.current_plate_mut();
                    for o in &mut plate.objects {
                        o.color = col;
                    }
                    plate.slice_result = None;
                }
            }

            ui.add_space(8.0);

            // SECTION 2: SOLIDCRAFT SCENE / PLATE BROWSER TREE
            if collapsible_section_header(
                ui,
                "PLATE BROWSER",
                &mut self.browser_expanded,
                tokens,
            ) {
                ui.add_space(4.0);
                card_frame(tokens).show(ui, |ui| {
                    let plate_size = self.printers[self.active_printer].build_volume;
                    let overhang_deg = self.processes[self.active_process].overhang_threshold_deg;
                    let plate = &mut self.plates[self.active_plate];

                    // Editable Plate Name (updates top tab & 3D front build-plate nameplate)
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Plate Name")
                                .size(11.5)
                                .color(tokens.text_muted),
                        );
                        ui.add_sized(
                            vec2((ui.available_width() - 4.0).max(90.0), 20.0),
                            egui::TextEdit::singleline(&mut plate.title)
                                .hint_text("Plate name..."),
                        );
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(3.0);

                    if plate.objects.is_empty() {
                        ui.label(
                            RichText::new("Plate is empty. Click Import or add a part.")
                                .size(12.5)
                                .color(tokens.text_muted),
                        );
                    } else {
                        let mut new_sel = plate.selected_id;
                        for obj in &mut plate.objects {
                            let is_sel = new_sel == Some(obj.id);
                            let rep = obj.analyze_safety(plate_size, overhang_deg);
                            let row_fill = if is_sel {
                                tokens.accent_soft
                            } else {
                                Color32::TRANSPARENT
                            };
                            Frame::new()
                                .fill(row_fill)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(5, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let dot_col = if !rep.fits_build_plate {
                                            tokens.danger
                                        } else if rep.overhang_triangles > 0 {
                                            tokens.warning
                                        } else {
                                            tokens.success
                                        };
                                        let (dr, _) = ui.allocate_exact_size(
                                            vec2(8.0, 8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(dr.center(), 3.5, dot_col);

                                        let lbl = ui.selectable_label(
                                            is_sel,
                                            RichText::new(&obj.name)
                                                .size(13.0)
                                                .color(tokens.text_primary),
                                        );
                                        if lbl.clicked() {
                                            new_sel = Some(obj.id);
                                        }

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui
                                                .small_button(if obj.visible { "Hide" } else { "Show" })
                                                .clicked()
                                            {
                                                obj.visible = !obj.visible;
                                            }
                                            ui.label(
                                                RichText::new(format!("{}t", obj.mesh.triangles.len()))
                                                    .size(11.0)
                                                    .monospace()
                                                    .color(tokens.text_muted),
                                            );
                                        });
                                    });
                                });
                        }
                        plate.selected_id = new_sel;
                    }
                });
            }
        });
    }

    fn draw_right_panel(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        ScrollArea::vertical().show(ui, |ui| match self.mode {
            WorkspaceMode::Prepare => self.draw_prepare_inspector(ui, tokens),
            WorkspaceMode::Preview => self.draw_preview_inspector(ui, tokens),
            WorkspaceMode::Calibration => self.draw_calibration_inspector(ui, tokens),
            WorkspaceMode::Device => self.draw_device_sidebar(ui, tokens),
        });
    }

    fn draw_prepare_inspector(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        section_title(ui, "OBJECT INSPECTOR", tokens);
        ui.add_space(4.0);

        let plate_size = self.printers[self.active_printer].build_volume;
        let overhang_deg = self.processes[self.active_process].overhang_threshold_deg;

        let plate = &mut self.plates[self.active_plate];
        let Some(sel_id) = plate.selected_id else {
            card_frame(tokens).show(ui, |ui| {
                ui.label(
                    RichText::new("Select an object in the Plate Browser to inspect transforms and safety checks.")
                        .size(12.5)
                        .color(tokens.text_muted),
                );
            });
            return;
        };

        let Some(obj_idx) = plate.objects.iter().position(|o| o.id == sel_id) else {
            return;
        };

        let mut modified = false;
        let mut clone_req = false;
        let mut repair_req = false;

        // Transform Card
        card_frame(tokens).show(ui, |ui| {
            let obj = &mut plate.objects[obj_idx];
            ui.label(
                RichText::new(&obj.name)
                    .size(14.0)
                    .strong()
                    .color(tokens.text_primary),
            );
            ui.add_space(4.0);

            ui.label(RichText::new("Position (mm)").size(12.0).color(tokens.text_muted));
            ui.horizontal(|ui| {
                modified |= axis_drag(ui, "X", &mut obj.transform.position.x, 0.5, -150.0..=150.0, Color32::from_rgb(239, 83, 80));
                modified |= axis_drag(ui, "Y", &mut obj.transform.position.y, 0.5, -150.0..=150.0, Color32::from_rgb(46, 204, 113));
                modified |= axis_drag(ui, "Z", &mut obj.transform.position.z, 0.5, 0.0..=200.0, Color32::from_rgb(68, 138, 255));
            });

            ui.add_space(3.0);
            ui.label(RichText::new("Rotation (deg)").size(12.0).color(tokens.text_muted));
            ui.horizontal(|ui| {
                modified |= axis_drag(ui, "X", &mut obj.transform.rotation_deg.x, 1.0, -180.0..=180.0, Color32::from_rgb(239, 83, 80));
                modified |= axis_drag(ui, "Y", &mut obj.transform.rotation_deg.y, 1.0, -180.0..=180.0, Color32::from_rgb(46, 204, 113));
                modified |= axis_drag(ui, "Z", &mut obj.transform.rotation_deg.z, 1.0, -180.0..=180.0, Color32::from_rgb(68, 138, 255));
            });

            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Scale").size(12.0).color(tokens.text_muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut obj.transform.uniform_scale, "Uniform");
                });
            });
            ui.horizontal(|ui| {
                let prev = obj.transform.scale;
                let cx = axis_drag(ui, "X", &mut obj.transform.scale.x, 0.02, 0.1..=5.0, Color32::from_rgb(239, 83, 80));
                let cy = axis_drag(ui, "Y", &mut obj.transform.scale.y, 0.02, 0.1..=5.0, Color32::from_rgb(46, 204, 113));
                let cz = axis_drag(ui, "Z", &mut obj.transform.scale.z, 0.02, 0.1..=5.0, Color32::from_rgb(68, 138, 255));
                if obj.transform.uniform_scale {
                    if cx && (obj.transform.scale.x - prev.x).abs() > 1e-5 {
                        let s = obj.transform.scale.x;
                        obj.transform.scale = Vec3::new(s, s, s);
                    } else if cy && (obj.transform.scale.y - prev.y).abs() > 1e-5 {
                        let s = obj.transform.scale.y;
                        obj.transform.scale = Vec3::new(s, s, s);
                    } else if cz && (obj.transform.scale.z - prev.z).abs() > 1e-5 {
                        let s = obj.transform.scale.z;
                        obj.transform.scale = Vec3::new(s, s, s);
                    }
                }
                modified |= cx || cy || cz;
            });

            ui.add_space(6.0);
            let mut auto_orient_req = false;
            ui.horizontal(|ui| {
                if icon_only_button(ui, Icon::Reset, "Reset position, rotation & scale", tokens) {
                    obj.transform = Transform::default();
                    modified = true;
                }
                if icon_only_button(ui, Icon::Rotate, "Rotate +90° around Z axis", tokens) {
                    obj.transform.rotation_deg.z = (obj.transform.rotation_deg.z + 90.0) % 360.0;
                    modified = true;
                }
                if icon_only_button(ui, Icon::Duplicate, "Duplicate object (Ctrl+D)", tokens) {
                    clone_req = true;
                }
                if icon_only_button_active(
                    ui,
                    Icon::AutoOrient,
                    "Auto-orient for maximum bed adhesion & fewest supports, and fit on plate",
                    true,
                    tokens,
                ) {
                    auto_orient_req = true;
                }
            });
            if auto_orient_req {
                let (rot, contact, overhang) =
                    obj.auto_orient_and_fit(plate_size, overhang_deg);
                modified = true;
                self.status_message = format!(
                    "Auto-oriented '{}' ({:.0}°, {:.0}°, {:.0}°) • Bed contact: {:.0} mm² • Overhang: {:.0} mm²",
                    obj.name, rot.x, rot.y, rot.z, contact, overhang
                );
            }
        });

        ui.add_space(8.0);

        // Mesh Safety & Geometry Audit Card (Rust Safety emphasis!)
        let obj = &plate.objects[obj_idx];
        let bounds = obj.world_bounds();
        let dims = bounds.size();
        let report = obj.analyze_safety(plate_size, overhang_deg);

        section_title(ui, "MESH SAFETY AUDIT", tokens);
        ui.add_space(4.0);
        card_frame(tokens).show(ui, |ui| {
            ui.horizontal(|ui| {
                paint_inline_icon(
                    ui,
                    16.0,
                    Icon::Shield,
                    if report.is_watertight && report.fits_build_plate {
                        tokens.success
                    } else {
                        tokens.warning
                    },
                );
                ui.label(
                    RichText::new(if report.is_watertight && report.fits_build_plate {
                        "Manifold & Print-Safe"
                    } else if !report.fits_build_plate {
                        "Exceeds Build Volume"
                    } else {
                        "Open Edges Detected"
                    })
                    .size(13.0)
                    .strong()
                    .color(if report.is_watertight && report.fits_build_plate {
                        tokens.success
                    } else {
                        tokens.warning
                    }),
                );
            });
            ui.add_space(4.0);

            kv_row(ui, "Dimensions", &format!("{:.1} × {:.1} × {:.1} mm", dims.x, dims.y, dims.z), tokens);
            kv_row(ui, "Triangles", &format!("{}", report.triangle_count), tokens);
            kv_row(ui, "Solid Volume", &format!("{:.2} cm³", report.volume_cm3), tokens);
            kv_row(ui, "Surface Area", &format!("{:.1} cm²", report.surface_area_cm2), tokens);
            kv_row(
                ui,
                "Non-Manifold",
                &format!("{} edges", report.non_manifold_edges),
                tokens,
            );
            kv_row(
                ui,
                "Overhang Faces",
                &format!("{} (> {:.0}°)", report.overhang_triangles, overhang_deg),
                tokens,
            );

            ui.add_space(5.0);
            if ui.button("Auto-Repair Winding & Drop to Bed").clicked() {
                repair_req = true;
            }
        });

        if clone_req {
            plate.push_undo();
            let mut copy = plate.objects[obj_idx].clone();
            copy.id = plate.next_obj_id;
            plate.next_obj_id += 1;
            copy.name = format!("{}_copy", copy.name);
            copy.transform.position.x += dims.x + 12.0;
            plate.selected_id = Some(copy.id);
            plate.objects.push(copy);
            plate.slice_result = None;
        }
        if repair_req {
            plate.push_undo();
            let obj = &mut plate.objects[obj_idx];
            obj.mesh.fix_winding();
            obj.transform.position.z = 0.0;
            plate.slice_result = None;
            self.status_message = "Verified mesh winding and snapped object to build plate".to_string();
        } else if modified {
            plate.slice_result = None;
        }
    }

    fn draw_preview_inspector(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        section_title(ui, "TOOLPATH PREVIEW", tokens);
        ui.add_space(4.0);

        let printer = self.printers[self.active_printer].clone();
        let filament = self.filaments[self.active_filament].clone();
        let process = self.processes[self.active_process].clone();

        let Some(slice) = self.plates[self.active_plate].slice_result.clone() else {
            card_frame(tokens).show(ui, |ui| {
                ui.label(
                    RichText::new("No slice data yet. Click 'Slice Plate' to inspect toolpaths.")
                        .size(12.5)
                        .color(tokens.text_muted),
                );
            });
            return;
        };

        // Color Scheme & Playback Controls
        card_frame(tokens).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Color Scheme").size(12.5).color(tokens.text_secondary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("preview_scheme")
                        .width(126.0)
                        .selected_text(self.vp.preview_scheme.label())
                        .show_ui(ui, |ui| {
                            for sc in PreviewColorScheme::ALL {
                                ui.selectable_value(&mut self.vp.preview_scheme, sc, sc.label());
                            }
                        });
                });
            });

            if !slice.layers.is_empty() {
                let max_l = slice.layers.len() - 1;
                self.vp.current_layer = self.vp.current_layer.min(max_l);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Layer {} / {}  (Z = {:.2} mm)",
                            self.vp.current_layer + 1,
                            slice.layers.len(),
                            slice.layers[self.vp.current_layer].z
                        ))
                        .size(12.0)
                        .monospace()
                        .color(tokens.text_primary),
                    );
                });
                ui.spacing_mut().slider_width = ui.available_width() - 6.0;
                ui.add(egui::Slider::new(&mut self.vp.current_layer, 0..=max_l).show_value(false));

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Toolhead").size(12.0).color(tokens.text_muted));
                    ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(80.0);
                    ui.add(
                        egui::Slider::new(&mut self.vp.current_move_frac, 0.02..=1.0)
                            .show_value(false),
                    );
                });
            }
        });

        ui.add_space(6.0);

        // Feature Visibility & Time Breakdown Chart
        section_title(ui, "FEATURE BREAKDOWN", tokens);
        ui.add_space(4.0);
        card_frame(tokens).show(ui, |ui| {
            let total_t = slice.total_time_s.max(0.01);
            for (i, kind) in FeatureKind::ALL.iter().enumerate() {
                let st = slice.feature_stats[i];
                let pct = (st.time_s / total_t * 100.0).clamp(0.0, 100.0);
                let rgb = kind.color_rgb();
                let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.vp.feature_visible[i], "");
                    let (sw, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().rect_filled(sw, CornerRadius::same(2), color);
                    ui.label(RichText::new(kind.label()).size(12.5).color(tokens.text_primary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ({pct:.0}%)",
                                SliceResult::format_duration(st.time_s)
                            ))
                            .size(11.5)
                            .monospace()
                            .color(tokens.text_muted),
                        );
                    });
                });

                // Compact proportional progress bar
                let (bar_rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 3.0), egui::Sense::hover());
                ui.painter().rect_filled(bar_rect, 1.5, tokens.bg_input);
                let fill_w = (bar_rect.width() * (pct / 100.0)).max(if st.segment_count > 0 { 2.0 } else { 0.0 });
                let fill_rect = egui::Rect::from_min_size(bar_rect.min, vec2(fill_w, 3.0));
                ui.painter().rect_filled(fill_rect, 1.5, color);
                ui.add_space(2.0);
            }
        });

        ui.add_space(6.0);

        // Live G-code Inspector for active layer
        section_title(ui, "G-CODE INSPECTOR", tokens);
        ui.add_space(4.0);
        card_frame(tokens).show(ui, |ui| {
            let lines = generate_gcode_snippet(
                &slice,
                &printer,
                &filament,
                &process,
                self.vp.current_layer,
                42,
            );
            ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                for line in &lines {
                    let col = if line.starts_with(';') {
                        tokens.success
                    } else if line.starts_with("G0") {
                        tokens.accent
                    } else {
                        tokens.text_secondary
                    };
                    ui.label(RichText::new(line).size(11.5).monospace().color(col));
                }
            });
        });
    }

    fn draw_calibration_inspector(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        section_title(ui, "CALIBRATION SUITE", tokens);
        ui.add_space(4.0);

        card_frame(tokens).show(ui, |ui| {
            ui.label(
                RichText::new("OrcaSlicer-compatible procedural calibration tests with live G-code band injection.")
                    .size(12.5)
                    .color(tokens.text_muted),
            );
            ui.add_space(6.0);

            for kind in CalibrationKind::ALL {
                let selected = self.cal_kind == kind;
                let btn = egui::Button::new(
                    RichText::new(kind.label()).size(13.0).color(if selected {
                        tokens.accent_text
                    } else {
                        tokens.text_primary
                    }),
                )
                .fill(if selected {
                    tokens.accent
                } else {
                    tokens.bg_input
                })
                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(5));
                if ui
                    .add_sized(vec2(ui.available_width(), 26.0), btn)
                    .clicked()
                {
                    self.cal_kind = kind;
                }
                ui.add_space(2.0);
            }
        });

        ui.add_space(8.0);
        section_title(ui, "TEST PARAMETERS", tokens);
        ui.add_space(4.0);

        card_frame(tokens).show(ui, |ui| {
            match self.cal_kind {
                CalibrationKind::TempTower => {
                    param_drag(ui, "Start Temp", &mut self.cal_temp_start, 1.0, 180.0..=300.0, " °C", tokens);
                    param_drag(ui, "End Temp", &mut self.cal_temp_end, 1.0, 175.0..=295.0, " °C", tokens);
                    param_drag(ui, "Step", &mut self.cal_temp_step, 1.0, 5.0..=15.0, " °C", tokens);
                }
                CalibrationKind::FlowPass1 => {
                    ui.label(
                        RichText::new("Generates a 9-chip array (-20% to +20% flow) to dial in smooth top surfaces.")
                            .size(12.5)
                            .color(tokens.text_secondary),
                    );
                }
                CalibrationKind::PressureAdvance => {
                    param_drag(ui, "Start PA", &mut self.cal_pa_start, 0.002, 0.0..=0.2, "", tokens);
                    param_drag(ui, "End PA", &mut self.cal_pa_end, 0.005, 0.01..=0.5, "", tokens);
                    param_drag(ui, "Step PA", &mut self.cal_pa_step, 0.001, 0.001..=0.05, "", tokens);
                }
                CalibrationKind::Retraction => {
                    param_drag(ui, "Start Retr.", &mut self.cal_retr_start, 0.1, 0.0..=3.0, " mm", tokens);
                    param_drag(ui, "End Retr.", &mut self.cal_retr_end, 0.1, 0.2..=6.0, " mm", tokens);
                    param_drag(ui, "Step", &mut self.cal_retr_step, 0.05, 0.05..=1.0, " mm", tokens);
                }
                CalibrationKind::MaxVolumetric => {
                    param_drag(ui, "Start Flow", &mut self.cal_vol_start, 0.5, 2.0..=20.0, " mm³/s", tokens);
                    param_drag(ui, "End Flow", &mut self.cal_vol_end, 0.5, 8.0..=45.0, " mm³/s", tokens);
                }
            }

            ui.add_space(8.0);
            let gen_btn = egui::Button::new(
                RichText::new("Generate & Slice Test")
                    .size(13.5)
                    .strong()
                    .color(tokens.accent_text),
            )
            .fill(tokens.accent)
            .corner_radius(CornerRadius::same(5));
            if ui
                .add_sized(vec2(ui.available_width(), 30.0), gen_btn)
                .clicked()
            {
                self.generate_calibration();
            }
        });
    }

    fn draw_device_sidebar(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        section_title(ui, "CONNECTION", tokens);
        ui.add_space(4.0);
        card_frame(tokens).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.device.backend, 0, "Klipper / Moonraker");
                ui.selectable_value(&mut self.device.backend, 1, "OctoPrint");
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Printer Host URL").size(12.0).color(tokens.text_muted));
            ui.text_edit_singleline(&mut self.device.host_url);
            ui.label(RichText::new("API Key (optional)").size(12.0).color(tokens.text_muted));
            ui.add(egui::TextEdit::singleline(&mut self.device.api_key).password(true));

            ui.add_space(6.0);
            let btn_lbl = if self.device.connected {
                "Disconnect"
            } else {
                "Connect (Simulated)"
            };
            if ui.add_sized(vec2(ui.available_width(), 28.0), egui::Button::new(btn_lbl)).clicked() {
                self.device.connected = !self.device.connected;
                if self.device.connected {
                    self.device.nozzle_target = self.filaments[self.active_filament].nozzle_temp;
                    self.device.bed_target = self.filaments[self.active_filament].bed_temp;
                    self.device.nozzle_cur = self.device.nozzle_target - 1.2;
                    self.device.bed_cur = self.device.bed_target - 0.4;
                    self.device.console_log.push(format!(
                        "[Device] Connected to {} (simulated telemetry).",
                        self.device.host_url
                    ));
                } else {
                    self.device.nozzle_target = 0.0;
                    self.device.bed_target = 0.0;
                    self.device.console_log.push("[Device] Disconnected.".to_string());
                }
            }
        });

        ui.add_space(8.0);
        section_title(ui, "OVERRIDES", tokens);
        ui.add_space(4.0);
        card_frame(tokens).show(ui, |ui| {
            param_drag(ui, "Speed factor", &mut self.device.speed_pct, 1.0, 20.0..=200.0, "%", tokens);
            param_drag(ui, "Flow factor", &mut self.device.flow_pct, 1.0, 50.0..=150.0, "%", tokens);
            param_drag(ui, "Part fan", &mut self.device.fan_pct, 2.0, 0.0..=100.0, "%", tokens);
        });
    }

    fn draw_device_workspace(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        Frame::new()
            .fill(tokens.bg_app)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    paint_inline_icon(ui, 18.0, Icon::Printer, tokens.accent);
                    ui.label(
                        RichText::new(&self.printers[self.active_printer].name)
                            .size(17.5)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.add_space(8.0);
                    let badge_col = if self.device.connected {
                        tokens.success
                    } else {
                        tokens.warning
                    };
                    ui.label(
                        RichText::new(if self.device.connected {
                            "ONLINE (SIMULATED)"
                        } else {
                            "STANDBY / OFFLINE"
                        })
                        .size(12.5)
                        .monospace()
                        .color(badge_col),
                    );
                });

                ui.add_space(12.0);
                ui.columns(3, |cols| {
                    thermal_card(
                        &mut cols[0],
                        "Hotend Nozzle",
                        self.device.nozzle_cur,
                        &mut self.device.nozzle_target,
                        300.0,
                        Color32::from_rgb(249, 115, 22),
                        tokens,
                    );
                    thermal_card(
                        &mut cols[1],
                        "Heated Bed",
                        self.device.bed_cur,
                        &mut self.device.bed_target,
                        120.0,
                        Color32::from_rgb(68, 138, 255),
                        tokens,
                    );
                    card_frame(tokens).show(&mut cols[2], |ui| {
                        ui.label(RichText::new("Motion Control").size(13.0).strong().color(tokens.text_secondary));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            for cmd in ["G28 (Home)", "X +10", "Y +10", "Z +10"] {
                                if ui.small_button(cmd).clicked() {
                                    self.device.console_log.push(format!("> {cmd}"));
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.small_button("Preheat PLA").clicked() {
                                self.device.nozzle_target = 215.0;
                                self.device.bed_target = 60.0;
                            }
                            if ui.small_button("Cooldown").clicked() {
                                self.device.nozzle_target = 0.0;
                                self.device.bed_target = 0.0;
                            }
                        });
                    });
                });

                ui.add_space(12.0);
                card_frame(tokens).show(ui, |ui| {
                    ui.label(RichText::new("G-CODE CONSOLE").size(12.5).strong().color(tokens.text_secondary));
                    ui.add_space(4.0);
                    ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        for line in &self.device.console_log {
                            ui.label(RichText::new(line).size(12.5).monospace().color(tokens.text_secondary));
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add_sized(
                            vec2(ui.available_width() - 78.0, 26.0),
                            egui::TextEdit::singleline(&mut self.device.console_input)
                                .hint_text("Send G-code command (e.g., M105, G28)..."),
                        );
                        let send = ui.button("Send").clicked()
                            || (resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)));
                        if send && !self.device.console_input.trim().is_empty() {
                            let cmd = self.device.console_input.trim().to_string();
                            self.device.console_log.push(format!("> {cmd}"));
                            self.device.console_log.push("ok (simulated)".to_string());
                            self.device.console_input.clear();
                        }
                    });
                });
            });
    }

    fn draw_status_bar(&mut self, ui: &mut Ui, tokens: &ThemeTokens) {
        ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new(&self.status_message)
                    .size(12.0)
                    .color(tokens.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let p = &self.printers[self.active_printer];
                ui.label(
                    RichText::new(format!(
                        "{} {}  •  {}  •  {}  •  Press ? for shortcuts",
                        p.vendor,
                        p.name,
                        self.filaments[self.active_filament].display_name(),
                        self.processes[self.active_process].name
                    ))
                    .size(11.7)
                    .monospace()
                    .color(tokens.text_muted),
                );
            });
        });
    }

    fn draw_command_palette(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        egui::Window::new("Command Palette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, vec2(0.0, 74.0))
            .default_width(420.0)
            .max_width(420.0)
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    paint_inline_icon(ui, 15.0, Icon::Search, tokens.accent);
                    ui.add_sized(
                        vec2((ui.available_width() - 34.0).max(120.0), 24.0),
                        egui::TextEdit::singleline(&mut self.command_query)
                            .hint_text("Type a command (slice, import, gyroid, temp tower, theme)..."),
                    );
                    if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                        self.command_palette_open = false;
                    }
                });
                ui.separator();

                let q = self.command_query.to_ascii_lowercase();
                let commands: [(&str, &str, &str); 12] = [
                    ("Slice Plate (Parallel)", "Ctrl+R", "slice"),
                    ("Import 3D Model (STL / 3MF / OBJ)", "Ctrl+I", "import"),
                    ("Export G-code", "Ctrl+G", "export"),
                    ("Browse Printer Database (114 printers)", "", "db_printers"),
                    ("Browse Material Database (155 filaments)", "", "db_filaments"),
                    ("Show Keyboard Shortcuts", "?", "shortcuts"),
                    ("Auto-Arrange Objects on Plate", "A", "arrange"),
                    ("Generate Temperature Tower Calibration", "", "temp"),
                    ("Generate Pressure Advance Calibration", "", "pa"),
                    ("Toggle Dark / Light Theme", "T", "theme"),
                    ("Switch to Prepare Workspace", "1", "prepare"),
                    ("Switch to Preview Workspace", "2", "preview"),
                ];

                let mut chosen: Option<&str> = None;
                for (label, keycap, id) in commands {
                    if q.is_empty() || label.to_ascii_lowercase().contains(&q) {
                        let text = if keycap.is_empty() {
                            label.to_string()
                        } else {
                            format!("{label}   [{keycap}]")
                        };
                        if ui
                            .add_sized(
                                vec2(ui.available_width(), 26.0),
                                egui::Button::new(RichText::new(text).size(13.0))
                                    .fill(tokens.bg_card),
                            )
                            .clicked()
                        {
                            chosen = Some(id);
                        }
                    }
                }
                if let Some(id) = chosen {
                    self.command_palette_open = false;
                    match id {
                        "slice" => self.run_slice(true),
                        "import" => self.import_mesh_dialog(),
                        "export" => self.export_gcode_dialog(),
                        "db_printers" => {
                            self.open_settings_tab(AppSettingsTab::Printers);
                        }
                        "db_filaments" => {
                            self.open_settings_tab(AppSettingsTab::Materials);
                        }
                        "shortcuts" => self.shortcuts_open = true,
                        "arrange" => self.auto_arrange(),
                        "temp" => {
                            self.cal_kind = CalibrationKind::TempTower;
                            self.generate_calibration();
                        }
                        "pa" => {
                            self.cal_kind = CalibrationKind::PressureAdvance;
                            self.generate_calibration();
                        }
                        "theme" => self.ui_theme = self.ui_theme.toggle(),
                        "prepare" => self.mode = WorkspaceMode::Prepare,
                        "preview" => self.mode = WorkspaceMode::Preview,
                        _ => {}
                    }
                }
            });
    }

    #[allow(dead_code)]
    fn draw_shortcuts_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        egui::Window::new("Keyboard Shortcuts")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .default_width(640.0)
            .max_width(680.0)
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("KEYBOARD SHORTCUTS")
                            .size(14.5)
                            .strong()
                            .monospace()
                            .color(tokens.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                            self.shortcuts_open = false;
                        }
                    });
                });
                ui.separator();
                ui.add_space(6.0);

                ui.columns(2, |cols| {
                    shortcut_group(
                        &mut cols[0],
                        "FILE & SLICING",
                        &[
                            ("Ctrl + I / O", "Import 3D model (STL / 3MF / OBJ)"),
                            ("Ctrl + R", "Slice plate (parallel) & Preview"),
                            ("Ctrl + G / E", "Export G-code to file"),
                            ("Ctrl + N", "Create new build plate tab"),
                            ("Ctrl + Z / Y", "Undo / Redo plate edit"),
                            ("Ctrl + K", "Open Command Palette"),
                        ],
                        tokens,
                    );
                    cols[0].add_space(8.0);
                    shortcut_group(
                        &mut cols[0],
                        "PLATE & OBJECTS",
                        &[
                            ("A", "Auto-arrange all objects on plate"),
                            ("C", "Center selected object on plate"),
                            ("R", "Rotate selected object +90° Z"),
                            ("Ctrl + D", "Duplicate selected object"),
                            ("S", "Toggle automatic supports"),
                            ("H", "Hide / Show selected object"),
                            ("Del / Backspace", "Remove selected object"),
                        ],
                        tokens,
                    );

                    shortcut_group(
                        &mut cols[1],
                        "CAMERA & VIEWPORT",
                        &[
                            ("F", "Fit camera to model / plate"),
                            ("0 / 7", "Isometric / Top view"),
                            ("Shift + 1 / 3", "Front / Right view"),
                            ("P", "Toggle Perspective / Orthographic"),
                            ("W", "Cycle Shaded / Wireframe / X-Ray"),
                            ("G / O", "Toggle Grid / Overhang highlight"),
                        ],
                        tokens,
                    );
                    cols[1].add_space(8.0);
                    shortcut_group(
                        &mut cols[1],
                        "WORKSPACES & PREVIEW",
                        &[
                            ("1 / 2 / 3 / 4", "Prepare / Preview / Calib / Device"),
                            ("Space", "Play / Pause toolhead simulation"),
                            ("Up / Down  or  ] / [", "Next / Previous sliced layer"),
                            ("B / I", "Toggle Browser / Inspector panels"),
                            ("T", "Toggle Solid Dark / Solid Light theme"),
                            ("? / F1", "Toggle this shortcuts reference"),
                        ],
                        tokens,
                    );
                });
            });
    }

    fn draw_database_modal(
        &mut self,
        ctx: &egui::Context,
        kind: DbModalKind,
        tokens: &ThemeTokens,
    ) {
        let title = match kind {
            DbModalKind::Printers => format!("3D PRINTER DATABASE ({} models)", self.printers.len()),
            DbModalKind::Filaments => {
                format!("MATERIAL & FILAMENT DATABASE ({} profiles)", self.filaments.len())
            }
        };

        let mut close_now = false;
        let mut selected_printer: Option<usize> = None;
        let mut selected_filament: Option<usize> = None;
        let mut toggle_fav_printer: Option<String> = None;
        let mut toggle_fav_filament: Option<String> = None;

        egui::Window::new(&title)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .default_width(720.0)
            .max_width(740.0)
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&title)
                            .size(14.5)
                            .strong()
                            .monospace()
                            .color(tokens.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                            close_now = true;
                        }
                    });
                });
                ui.add_space(6.0);

                // Search bar
                ui.horizontal(|ui| {
                    paint_inline_icon(ui, 15.0, Icon::Search, tokens.accent);
                    ui.add_sized(
                        vec2(ui.available_width(), 24.0),
                        egui::TextEdit::singleline(&mut self.db_search).hint_text(match kind {
                            DbModalKind::Printers => {
                                "Search by vendor, model, CoreXY, Klipper, 350..."
                            }
                            DbModalKind::Filaments => {
                                "Search by polymer, brand, PLA, PETG, ASA, TPU, CF..."
                            }
                        }),
                    );
                });

                ui.add_space(5.0);

                // Category filter chips
                let filters: Vec<&str> = match kind {
                    DbModalKind::Printers => vec![
                        "All", "Bambu Lab", "Prusa", "Creality", "Voron", "QIDI", "Elegoo",
                        "Anycubic", "Sovol",
                    ],
                    DbModalKind::Filaments => vec![
                        "All", "PLA", "PETG", "ABS", "ASA", "TPU", "PA-CF", "PC", "PVA",
                    ],
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for f in filters {
                        let active = self.db_filter == f;
                        let btn = egui::Button::new(RichText::new(f).size(12.0).color(if active {
                            tokens.accent_text
                        } else {
                            tokens.text_secondary
                        }))
                        .fill(if active {
                            tokens.accent
                        } else {
                            tokens.bg_card
                        })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(4));
                        if ui.add(btn).clicked() {
                            self.db_filter = f.to_string();
                        }
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);

                let q = self.db_search.to_ascii_lowercase();
                ScrollArea::vertical().max_height(380.0).show(ui, |ui| match kind {
                    DbModalKind::Printers => {
                        let mut order: Vec<usize> = (0..self.printers.len()).collect();
                        order.sort_by_key(|&i| {
                            let p = &self.printers[i];
                            !self
                                .favorite_printers
                                .contains(&profile_key(&p.vendor, &p.name))
                        });
                        for i in order {
                            let p = &self.printers[i];
                            if self.db_filter != "All" && p.vendor != self.db_filter {
                                continue;
                            }
                            let hay = format!(
                                "{} {} {} {} {:.0}",
                                p.vendor,
                                p.name,
                                p.kinematics.label(),
                                p.gcode_flavor.label(),
                                p.build_volume.x
                            )
                            .to_ascii_lowercase();
                            if !q.is_empty() && !hay.contains(&q) {
                                continue;
                            }
                            let key = profile_key(&p.vendor, &p.name);
                            let is_fav = self.favorite_printers.contains(&key);
                            let is_cur = i == self.active_printer;
                            Frame::new()
                                .fill(if is_cur {
                                    tokens.accent_soft
                                } else {
                                    tokens.bg_card
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_cur {
                                        tokens.accent
                                    } else {
                                        tokens.border_subtle
                                    },
                                ))
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("{} {}", p.vendor, p.name))
                                                        .size(13.5)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                );
                                                if p.enclosed {
                                                    ui.label(
                                                        RichText::new("ENCLOSED")
                                                            .size(10.5)
                                                            .monospace()
                                                            .color(tokens.success),
                                                    );
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{:.0}×{:.0}×{:.0} mm  •  {}  •  Max {:.0} mm/s  •  {:.0} mm/s²  •  Hotend {:.0}°C  •  {}",
                                                    p.build_volume.x,
                                                    p.build_volume.y,
                                                    p.build_volume.z,
                                                    p.kinematics.label(),
                                                    p.max_speed_mm_s,
                                                    p.max_accel_mm_s2,
                                                    p.max_nozzle_temp,
                                                    p.gcode_flavor.label()
                                                ))
                                                .size(11.5)
                                                .monospace()
                                                .color(tokens.text_muted),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui
                                                .button(if is_cur { "Selected" } else { "Use Printer" })
                                                .clicked()
                                            {
                                                selected_printer = Some(i);
                                            }
                                            if star_toggle_button(
                                                ui,
                                                is_fav,
                                                if is_fav {
                                                    "Remove from favorites"
                                                } else {
                                                    "Add to favorites"
                                                },
                                                tokens,
                                            ) {
                                                toggle_fav_printer = Some(key);
                                            }
                                        });
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    }
                    DbModalKind::Filaments => {
                        let mut order: Vec<usize> = (0..self.filaments.len()).collect();
                        order.sort_by_key(|&i| {
                            let f = &self.filaments[i];
                            !self
                                .favorite_filaments
                                .contains(&profile_key(&f.vendor, &f.name))
                        });
                        for i in order {
                            let f = &self.filaments[i];
                            if self.db_filter != "All" && !f.material.starts_with(&self.db_filter) {
                                continue;
                            }
                            let hay = format!("{} {} {}", f.vendor, f.name, f.material)
                                .to_ascii_lowercase();
                            if !q.is_empty() && !hay.contains(&q) {
                                continue;
                            }
                            let key = profile_key(&f.vendor, &f.name);
                            let is_fav = self.favorite_filaments.contains(&key);
                            let is_cur = i == self.active_filament;
                            let sw = Color32::from_rgb(f.color[0], f.color[1], f.color[2]);
                            Frame::new()
                                .fill(if is_cur {
                                    tokens.accent_soft
                                } else {
                                    tokens.bg_card
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_cur {
                                        tokens.accent
                                    } else {
                                        tokens.border_subtle
                                    },
                                ))
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(
                                            vec2(14.0, 14.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(r.center(), 6.0, sw);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(f.display_name())
                                                        .size(13.5)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                );
                                                ui.label(
                                                    RichText::new(&f.material)
                                                        .size(11.0)
                                                        .monospace()
                                                        .color(tokens.accent),
                                                );
                                                if f.needs_enclosure {
                                                    ui.label(
                                                        RichText::new("ENCLOSURE")
                                                            .size(10.5)
                                                            .monospace()
                                                            .color(tokens.warning),
                                                    );
                                                }
                                                if f.abrasive {
                                                    ui.label(
                                                        RichText::new("ABRASIVE")
                                                            .size(10.5)
                                                            .monospace()
                                                            .color(tokens.danger),
                                                    );
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "Nozzle {:.0}°C  •  Bed {:.0}°C  •  Max Vol {:.1} mm³/s  •  Flow {:.2}  •  Fan {:.0}%  •  ${:.0}/kg",
                                                    f.nozzle_temp,
                                                    f.bed_temp,
                                                    f.max_volumetric_speed,
                                                    f.flow_ratio,
                                                    f.fan_percent,
                                                    f.cost_per_kg
                                                ))
                                                .size(11.5)
                                                .monospace()
                                                .color(tokens.text_muted),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui
                                                .button(if is_cur { "Selected" } else { "Use Material" })
                                                .clicked()
                                            {
                                                selected_filament = Some(i);
                                            }
                                            if star_toggle_button(
                                                ui,
                                                is_fav,
                                                if is_fav {
                                                    "Remove from favorites"
                                                } else {
                                                    "Add to favorites"
                                                },
                                                tokens,
                                            ) {
                                                toggle_fav_filament = Some(key);
                                            }
                                        });
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    }
                });
            });

        if let Some(key) = toggle_fav_printer {
            if !self.favorite_printers.remove(&key) {
                self.favorite_printers.insert(key);
            }
            self.persist_prefs();
        }
        if let Some(key) = toggle_fav_filament {
            if !self.favorite_filaments.remove(&key) {
                self.favorite_filaments.insert(key);
            }
            self.persist_prefs();
        }

        if let Some(idx) = selected_printer {
            self.active_printer = idx;
            self.persist_prefs();
            self.current_plate_mut().slice_result = None;
            self.status_message = format!("Selected printer: {}", self.printers[idx].display_name());
            close_now = true;
        }
        if let Some(idx) = selected_filament {
            self.active_filament = idx;
            self.persist_prefs();
            let col = self.filaments[idx].color;
            let plate = self.current_plate_mut();
            for o in &mut plate.objects {
                o.color = col;
            }
            plate.slice_result = None;
            self.status_message = format!("Selected material: {}", self.filaments[idx].display_name());
            close_now = true;
        }
        if close_now {
            self.db_modal = None;
        }
    }

    /// Spacious, modern 2-pane Printer Settings dialog (Basic Info, Extruder, Motion, Multimaterial, Machine G-code).
    fn draw_printer_settings_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        let mut close_now = false;
        let mut modified = false;
        let mut reset_printer = false;
        let mut reset_gcode = false;
        let mut delete_copy = false;
        let mut create_copy_name: Option<String> = None;

        let screen = ctx.screen_rect();
        let win_w = (screen.width() - 48.0).clamp(680.0, 940.0);
        let win_h = (screen.height() - 48.0).clamp(520.0, 660.0);
        let sidebar_w = 208.0_f32;
        let copy_bar_h = if self.printer_copy_name.is_some() { 42.0_f32 } else { 0.0_f32 };
        let header_h = 64.0_f32 + copy_bar_h;
        let footer_h = 46.0_f32;
        let body_h = (win_h - header_h - footer_h - 4.0).max(300.0);

        // Snapshot header badges before mutably borrowing self.printers[active_printer]
        let (printer_title, p_vendor, p_name, is_custom_copy, spec_vol, spec_kin, spec_flv, spec_noz, spec_temps, spec_thumb) = {
            let p = &self.printers[self.active_printer];
            (
                p.display_name(),
                p.vendor.clone(),
                p.name.clone(),
                PrinterProfile::default_for(&p.vendor, &p.name).is_none(),
                format!(
                    "{:.0}×{:.0}×{:.0} mm",
                    p.build_volume.x, p.build_volume.y, p.build_volume.z
                ),
                p.kinematics.label().to_string(),
                p.gcode_flavor.label().to_string(),
                format!("{:.2} mm {}", p.nozzle_diameter, p.nozzle_type.label()),
                format!("{:.0}°C / {:.0}°C", p.max_nozzle_temp, p.max_bed_temp),
                if p.emit_thumbnails {
                    p.thumbnail_format.label().to_string()
                } else {
                    "Off".to_string()
                },
            )
        };

        // Helper: elevated section card with title & optional description
        let ps_card = |ui: &mut Ui,
                       title: &str,
                       subtitle: &str,
                       add_body: &mut dyn FnMut(&mut Ui)| {
            Frame::new()
                .fill(tokens.bg_card)
                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(title)
                                .size(12.0)
                                .strong()
                                .color(tokens.accent),
                        );
                        if !subtitle.is_empty() {
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(subtitle)
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                        }
                        ui.add_space(10.0);
                        ui.spacing_mut().item_spacing.x = 18.0;
                        add_body(ui);
                    });
                });
            ui.add_space(12.0);
        };

        // Helper: clean aligned numeric row inside a column
        let ps_drag = |ui: &mut Ui,
                       label: &str,
                       hint: &str,
                       val: &mut f32,
                       speed: f64,
                       range: std::ops::RangeInclusive<f32>,
                       suffix: &str|
         -> bool {
            let mut ch = false;
            ui.horizontal(|ui| {
                ui.set_min_height(26.0);
                let lbl = ui.label(
                    RichText::new(label)
                        .size(12.5)
                        .color(tokens.text_secondary),
                );
                if !hint.is_empty() {
                    lbl.on_hover_text(hint);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let resp = ui.add_sized(
                        vec2(108.0, 24.0),
                        egui::DragValue::new(val)
                            .speed(speed)
                            .range(range)
                            .suffix(suffix),
                    );
                    if !hint.is_empty() {
                        resp.clone().on_hover_text(hint);
                    }
                    ch = resp.changed();
                });
            });
            ui.add_space(4.0);
            ch
        };

        // Helper: clean left-aligned toggle checkbox with tooltip
        let ps_toggle = |ui: &mut Ui, val: &mut bool, label: &str, hint: &str| -> bool {
            let mut ch = false;
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                let resp = ui.checkbox(
                    val,
                    RichText::new(label).size(12.5).color(tokens.text_primary),
                );
                ch = resp.changed();
                if !hint.is_empty() {
                    resp.on_hover_text(hint);
                }
            });
            ui.add_space(4.0);
            ch
        };

        // Helper: subtle pill badge
        let spec_badge = |ui: &mut Ui, text: &str| {
            Frame::new()
                .fill(tokens.bg_card)
                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(text)
                            .size(11.0)
                            .monospace()
                            .color(tokens.text_secondary),
                    );
                });
        };

        egui::Window::new("Printer Settings")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(win_w, win_h))
            .max_size(vec2(win_w, win_h))
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(0)),
            )
            .show(ctx, |ui| {
                ui.set_width(win_w);
                ui.set_max_width(win_w);
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

                // ── Top Header Bar ──────────────────────────────────────────
                Frame::new()
                    .fill(tokens.bg_header)
                    .corner_radius(CornerRadius {
                        nw: 10,
                        ne: 10,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(18, 12))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 36.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    paint_inline_icon(ui, 16.0, Icon::Printer, tokens.accent);
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(&printer_title)
                                            .size(15.5)
                                            .strong()
                                            .color(tokens.text_primary),
                                    );
                                });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if is_custom_copy {
                                        spec_badge(ui, "Custom Copy");
                                    }
                                    spec_badge(ui, &spec_vol);
                                    spec_badge(ui, &spec_kin);
                                    spec_badge(ui, &spec_flv);
                                    spec_badge(ui, &spec_noz);
                                });
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                                    close_now = true;
                                }
                                ui.add_space(6.0);
                                if is_custom_copy {
                                    let del_btn = egui::Button::new(
                                        RichText::new("Delete Copy")
                                            .size(12.0)
                                            .color(tokens.danger),
                                    )
                                    .fill(tokens.bg_card)
                                    .stroke(Stroke::new(1.0_f32, tokens.danger))
                                    .corner_radius(CornerRadius::same(6));
                                    if ui
                                        .add_sized(vec2(104.0, 28.0), del_btn)
                                        .on_hover_text("Delete this custom printer copy")
                                        .clicked()
                                    {
                                        delete_copy = true;
                                    }
                                } else {
                                    let reset_btn = egui::Button::new(
                                        RichText::new("Reset Defaults")
                                            .size(12.0)
                                            .color(tokens.text_secondary),
                                    )
                                    .fill(tokens.bg_card)
                                    .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                                    .corner_radius(CornerRadius::same(6));
                                    if ui
                                        .add_sized(vec2(114.0, 28.0), reset_btn)
                                        .on_hover_text("Restore all factory defaults for this printer")
                                        .clicked()
                                    {
                                        reset_printer = true;
                                    }
                                }
                                ui.add_space(4.0);
                                let copy_btn = egui::Button::new(
                                    RichText::new("Save Copy")
                                        .size(12.0)
                                        .color(tokens.text_primary),
                                )
                                .fill(tokens.bg_card)
                                .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                                .corner_radius(CornerRadius::same(6));
                                if ui
                                    .add_sized(vec2(88.0, 28.0), copy_btn)
                                    .on_hover_text("Duplicate this printer into a new custom profile (keeps original with all its edits)")
                                    .clicked()
                                {
                                    let mut n = 1usize;
                                    let suggested = loop {
                                        let cand = if n == 1 {
                                            format!("{p_name} (Copy)")
                                        } else {
                                            format!("{p_name} (Copy {n})")
                                        };
                                        if !self.printers.iter().any(|pr| pr.vendor == p_vendor && pr.name == cand) {
                                            break cand;
                                        }
                                        n += 1;
                                    };
                                    self.printer_copy_name = Some(suggested);
                                }
                            });
                        });
                    });

                // Inline Save-Copy prompt bar
                if self.printer_copy_name.is_some() {
                    let mut cancel_copy = false;
                    let mut confirm_copy = false;
                    Frame::new()
                        .fill(tokens.bg_card)
                        .inner_margin(Margin::symmetric(18, 7))
                        .show(ui, |ui| {
                            ui.set_width(win_w - 36.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("New copy under '{p_vendor}':"))
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.accent),
                                );
                                if let Some(ref mut name_buf) = self.printer_copy_name {
                                    let edit = ui.add_sized(
                                        vec2(280.0, 24.0),
                                        egui::TextEdit::singleline(name_buf)
                                            .hint_text("Profile name..."),
                                    );
                                    if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                        confirm_copy = true;
                                    }
                                }
                                let ok_btn = egui::Button::new(
                                    RichText::new("Create Copy")
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.accent_text),
                                )
                                .fill(tokens.accent)
                                .corner_radius(CornerRadius::same(5));
                                if ui.add_sized(vec2(96.0, 26.0), ok_btn).clicked() {
                                    confirm_copy = true;
                                }
                                if ui.small_button("Cancel").clicked() {
                                    cancel_copy = true;
                                }
                            });
                        });
                    if confirm_copy {
                        if let Some(name) = self.printer_copy_name.take() {
                            let trimmed = name.trim().to_string();
                            if !trimmed.is_empty() {
                                create_copy_name = Some(trimmed);
                            }
                        }
                    } else if cancel_copy {
                        self.printer_copy_name = None;
                    }
                }

                // Subtle header divider
                let h_div = ui.allocate_exact_size(vec2(win_w, 1.0), egui::Sense::hover()).0;
                ui.painter().rect_filled(h_div, 0.0, tokens.border_subtle);

                // ── Main 2-Pane Body (Left Rail + Right Content) ────────────
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // Left Navigation Rail (explicit vertical layout inside horizontal_top!)
                    ui.vertical(|ui| {
                        ui.set_width(sidebar_w);
                        ui.set_max_width(sidebar_w);
                        Frame::new()
                            .fill(tokens.bg_app)
                            .inner_margin(Margin::symmetric(10, 12))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(sidebar_w - 20.0);
                                    ui.set_min_height(body_h - 24.0);

                                    ui.label(
                                        RichText::new("SECTIONS")
                                            .size(10.5)
                                            .strong()
                                            .monospace()
                                            .color(tokens.text_muted),
                                    );
                                    ui.add_space(6.0);

                                    for tab in PrinterSettingsTab::ALL {
                                        let sel = self.printer_settings_tab == tab;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            vec2(sidebar_w - 20.0, 48.0),
                                            egui::Sense::click(),
                                        );
                                        let bg = if sel {
                                            tokens.accent_soft
                                        } else if resp.hovered() {
                                            tokens.bg_hover
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
                                        if sel {
                                            let bar = egui::Rect::from_min_size(
                                                egui::pos2(rect.left(), rect.top() + 8.0),
                                                vec2(3.0, rect.height() - 16.0),
                                            );
                                            ui.painter().rect_filled(bar, CornerRadius::same(2), tokens.accent);
                                        }

                                        let icon_rect = egui::Rect::from_center_size(
                                            egui::pos2(rect.left() + 20.0, rect.center().y),
                                            vec2(15.0, 15.0),
                                        );
                                        draw_icon(
                                            ui.painter(),
                                            icon_rect,
                                            tab.icon(),
                                            if sel { tokens.accent } else { tokens.text_muted },
                                        );

                                        ui.painter().text(
                                            egui::pos2(rect.left() + 36.0, rect.top() + 14.0),
                                            egui::Align2::LEFT_CENTER,
                                            tab.label(),
                                            FontId::proportional(13.0),
                                            if sel { tokens.text_primary } else { tokens.text_secondary },
                                        );
                                        ui.painter().text(
                                            egui::pos2(rect.left() + 36.0, rect.top() + 32.0),
                                            egui::Align2::LEFT_CENTER,
                                            tab.subtitle(),
                                            FontId::proportional(10.5),
                                            tokens.text_muted,
                                        );

                                        if resp.clicked() {
                                            self.printer_settings_tab = tab;
                                        }
                                        ui.add_space(4.0);
                                    }

                                    // Push quick summary card to the bottom of the rail
                                    let rem = ui.available_height() - 108.0;
                                    if rem > 8.0 {
                                        ui.add_space(rem);
                                    }
                                    Frame::new()
                                        .fill(tokens.bg_card)
                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(sidebar_w - 40.0);
                                                ui.label(
                                                    RichText::new("ACTIVE SUMMARY")
                                                        .size(10.0)
                                                        .strong()
                                                        .monospace()
                                                        .color(tokens.text_muted),
                                                );
                                                ui.add_space(4.0);
                                                kv_row(ui, "Temps", &spec_temps, tokens);
                                                kv_row(ui, "Thumbs", &spec_thumb, tokens);
                                                kv_row(ui, "Flavor", &spec_flv, tokens);
                                            });
                                        });
                                });
                            });
                    });

                    // Vertical rail divider
                    let v_div = ui
                        .allocate_exact_size(vec2(1.0, body_h), egui::Sense::hover())
                        .0;
                    ui.painter().rect_filled(v_div, 0.0, tokens.border_subtle);

                    // Right Scrollable Content Canvas (explicit vertical layout inside horizontal_top!)
                    let content_w = (win_w - sidebar_w - 1.0).max(460.0);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.set_max_width(content_w);
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .inner_margin(Margin::symmetric(20, 14))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(content_w - 40.0);
                                    ui.set_min_height(body_h - 28.0);

                            // Tab section title bar
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.printer_settings_tab.label())
                                        .size(16.0)
                                        .strong()
                                        .color(tokens.text_primary),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(self.printer_settings_tab.subtitle())
                                        .size(12.0)
                                        .color(tokens.text_muted),
                                );
                            });
                            ui.add_space(10.0);

                            let p = &mut self.printers[self.active_printer];
                            let mut jump_to_toolchange = false;

                            ScrollArea::vertical()
                                .id_salt("printer_settings_scroll")
                                .max_height((body_h - 62.0).max(260.0))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.set_width(content_w - 50.0);
                                    match self.printer_settings_tab {
                                        PrinterSettingsTab::BasicInfo => {
                                            // Card 1: Printable Area & Geometry
                                            ps_card(
                                                ui,
                                                "PRINTABLE AREA & GEOMETRY",
                                                "Build plate dimensions, bed shape, Z-offset and sequential-print extruder clearance.",
                                                &mut |ui| {
                                                    ui.columns(3, |cols| {
                                                        cols[0].horizontal(|ui| {
                                                            ui.label(RichText::new("Width X").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                modified |= ui.add_sized(
                                                                    vec2(92.0, 24.0),
                                                                    egui::DragValue::new(&mut p.build_volume.x).range(80.0..=1000.0).suffix(" mm"),
                                                                ).changed();
                                                            });
                                                        });
                                                        cols[1].horizontal(|ui| {
                                                            ui.label(RichText::new("Depth Y").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                modified |= ui.add_sized(
                                                                    vec2(92.0, 24.0),
                                                                    egui::DragValue::new(&mut p.build_volume.y).range(80.0..=1000.0).suffix(" mm"),
                                                                ).changed();
                                                            });
                                                        });
                                                        cols[2].horizontal(|ui| {
                                                            ui.label(RichText::new("Height Z").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                modified |= ui.add_sized(
                                                                    vec2(92.0, 24.0),
                                                                    egui::DragValue::new(&mut p.build_volume.z).range(80.0..=1000.0).suffix(" mm"),
                                                                ).changed();
                                                            });
                                                        });
                                                    });
                                                    ui.add_space(10.0);
                                                    ui.columns(2, |cols| {
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Bed Shape").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_bed_shape")
                                                                    .width(136.0)
                                                                    .selected_text(p.bed_shape.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for bs in BedShape::ALL {
                                                                            if ui.selectable_value(&mut p.bed_shape, bs, bs.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[0].add_space(4.0);
                                                        modified |= ps_drag(
                                                            &mut cols[0],
                                                            "Clearance Radius",
                                                            "Printhead collision radius for Print-by-Object sequencing.",
                                                            &mut p.extruder_clearance_radius,
                                                            0.5,
                                                            10.0..=150.0,
                                                            " mm",
                                                        );

                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Z-Offset",
                                                            "Global vertical nozzle offset applied to all G1 Z moves.",
                                                            &mut p.z_offset,
                                                            0.01,
                                                            -5.0..=5.0,
                                                            " mm",
                                                        );
                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Clearance Height",
                                                            "Gantry clearance height for Print-by-Object sequencing.",
                                                            &mut p.extruder_clearance_height,
                                                            0.5,
                                                            10.0..=150.0,
                                                            " mm",
                                                        );
                                                    });
                                                },
                                            );

                                            // Card 2: Architecture & Thermal Limits
                                            ps_card(
                                                ui,
                                                "ARCHITECTURE & THERMAL LIMITS",
                                                "Motion kinematics, firmware dialect, hardware drive type, and safe temperature ceilings.",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        // Left column: 4 dropdowns
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Kinematics").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_kinematics")
                                                                    .width(136.0)
                                                                    .selected_text(p.kinematics.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for k in [
                                                                            Kinematics::CoreXY,
                                                                            Kinematics::BedSlinger,
                                                                            Kinematics::CoreXZ,
                                                                            Kinematics::IDEX,
                                                                            Kinematics::Delta,
                                                                        ] {
                                                                            if ui.selectable_value(&mut p.kinematics, k, k.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[0].add_space(4.0);
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("G-code Flavor").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_flavor")
                                                                    .width(136.0)
                                                                    .selected_text(p.gcode_flavor.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for fl in GcodeFlavor::ALL {
                                                                            if ui.selectable_value(&mut p.gcode_flavor, fl, fl.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[0].add_space(4.0);
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Extruder Drive").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_extruder_type")
                                                                    .width(136.0)
                                                                    .selected_text(p.extruder_type.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for et in ExtruderType::ALL {
                                                                            if ui.selectable_value(&mut p.extruder_type, et, et.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[0].add_space(4.0);
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Nozzle Material").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_nozzle_type")
                                                                    .width(136.0)
                                                                    .selected_text(p.nozzle_type.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for nt in NozzleType::ALL {
                                                                            if ui.selectable_value(&mut p.nozzle_type, nt, nt.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });

                                                        // Right column: thermal ceilings
                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Max Nozzle Temp",
                                                            "Maximum safe hotend temperature for this printer.",
                                                            &mut p.max_nozzle_temp,
                                                            1.0,
                                                            200.0..=450.0,
                                                            " °C",
                                                        );
                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Max Bed Temp",
                                                            "Maximum heated bed temperature.",
                                                            &mut p.max_bed_temp,
                                                            1.0,
                                                            0.0..=160.0,
                                                            " °C",
                                                        );
                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Chamber Temp",
                                                            "Target active chamber temperature (emits M141 when active chamber heater is enabled).",
                                                            &mut p.chamber_temp,
                                                            1.0,
                                                            0.0..=90.0,
                                                            " °C",
                                                        );
                                                    });
                                                },
                                            );

                                            // Card 3: Capabilities & Firmware Options
                                            ps_card(
                                                ui,
                                                "HARDWARE CAPABILITIES & FIRMWARE",
                                                "Toggle installed accessories and G-code emission flags for your firmware.",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_toggle(&mut cols[0], &mut p.enclosed, "Enclosed chamber", "Printer has an enclosure suitable for ABS, ASA, PA-CF and PC.");
                                                        modified |= ps_toggle(&mut cols[0], &mut p.has_auxiliary_fan, "Auxiliary part fan (M106 P2)", "Emit M106 P2 commands for side/auxiliary cooling fans.");
                                                        modified |= ps_toggle(&mut cols[0], &mut p.support_chamber_temp_control, "Active chamber heater (M141)", "Emit M141 S... to regulate active heated chambers.");
                                                        modified |= ps_toggle(&mut cols[0], &mut p.support_air_filtration, "Air filtration / BentoBox", "Printer includes internal HEPA/carbon air filtration.");
                                                        modified |= ps_toggle(&mut cols[0], &mut p.adaptive_bed_mesh, "Adaptive bed mesh (KAMP)", "Emit BED_MESH_CALIBRATE ADAPTIVE=1 on Klipper printers.");

                                                        modified |= ps_toggle(&mut cols[1], &mut p.emit_machine_limits_to_gcode, "Emit machine limits (M201/M203)", "Write M201/M203 acceleration & feedrate limits into Marlin G-code header.");
                                                        modified |= ps_toggle(&mut cols[1], &mut p.use_relative_e, "Relative E distances (M83)", "Use M83 relative extrusion distances instead of M82 absolute.");
                                                        modified |= ps_toggle(&mut cols[1], &mut p.use_firmware_retraction, "Firmware retraction (G10/G11)", "Use G10/G11 commands instead of explicit E-axis retractions.");
                                                        modified |= ps_toggle(&mut cols[1], &mut p.disable_m73, "Disable M73 progress", "Suppress M73 P.. R.. progress updates in G-code.");
                                                    });
                                                },
                                            );

                                            // Card 4: Embedded G-code Thumbnails
                                            ps_card(
                                                ui,
                                                "EMBEDDED G-CODE THUMBNAILS",
                                                "Preview images embedded in exported G-code for the printer screen and web UI.",
                                                &mut |ui| {
                                                    ui.horizontal(|ui| {
                                                        let thumb_lbl = format!("Embed thumbnails ({})", p.thumbnail_summary());
                                                        modified |= ui.checkbox(&mut p.emit_thumbnails, RichText::new(thumb_lbl).size(12.5)).changed();
                                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                            if ui.small_button("Restore Printer Default").clicked() {
                                                                let (def_fmt, def_sizes) = PrinterProfile::default_thumbnail_config(
                                                                    &p.vendor,
                                                                    &p.name,
                                                                    p.gcode_flavor,
                                                                );
                                                                p.thumbnail_format = def_fmt;
                                                                p.thumbnail_sizes = def_sizes;
                                                                p.emit_thumbnails = true;
                                                                modified = true;
                                                            }
                                                        });
                                                    });
                                                    if p.emit_thumbnails {
                                                        ui.add_space(8.0);
                                                        ui.horizontal(|ui| {
                                                            ui.label(RichText::new("Format").size(12.0).color(tokens.text_muted));
                                                            ui.add_space(6.0);
                                                            for fmt in ThumbnailFormat::ALL {
                                                                let active = p.thumbnail_format == fmt;
                                                                let btn = egui::Button::new(
                                                                    RichText::new(fmt.label()).size(12.0).color(if active {
                                                                        tokens.accent_text
                                                                    } else {
                                                                        tokens.text_secondary
                                                                    }),
                                                                )
                                                                .fill(if active { tokens.accent } else { tokens.bg_panel })
                                                                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                                .corner_radius(CornerRadius::same(5));
                                                                if ui.add(btn).clicked() {
                                                                    p.thumbnail_format = fmt;
                                                                    modified = true;
                                                                }
                                                            }
                                                        });
                                                        ui.add_space(6.0);
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(RichText::new("Preset Sizes").size(12.0).color(tokens.text_muted));
                                                            ui.add_space(4.0);
                                                            for (lbl, sizes) in [
                                                                ("85, 230, 170 (Artillery X3/X4)", vec![(85, 85), (230, 230), (170, 170)]),
                                                                ("160, 300 (Elegoo N4)", vec![(160, 160), (300, 300)]),
                                                                ("210, 380 (QIDI)", vec![(210, 210), (380, 380)]),
                                                                ("32, 300 (Klipper)", vec![(32, 32), (300, 300)]),
                                                                ("128, 256 (Bambu)", vec![(128, 128), (256, 256)]),
                                                                ("300×300 (Single)", vec![(300, 300)]),
                                                            ] {
                                                                let active = p.thumbnail_sizes == sizes;
                                                                let btn = egui::Button::new(
                                                                    RichText::new(lbl).size(11.5).color(if active {
                                                                        tokens.accent_text
                                                                    } else {
                                                                        tokens.text_secondary
                                                                    }),
                                                                )
                                                                .fill(if active { tokens.accent } else { tokens.bg_panel })
                                                                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                                .corner_radius(CornerRadius::same(5));
                                                                if ui.add(btn).clicked() {
                                                                    p.thumbnail_sizes = sizes;
                                                                    modified = true;
                                                                }
                                                            }
                                                        });
                                                    }
                                                },
                                            );
                                        }

                                        PrinterSettingsTab::Extruder => {
                                            // Card 1: Nozzle & Layer Height Bounds
                                            ps_card(
                                                ui,
                                                "NOZZLE & LAYER HEIGHT LIMITS",
                                                "Physical nozzle orifice and valid adaptive/fixed layer height envelope.",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "Nozzle Diameter", "Orifice diameter in mm.", &mut p.nozzle_diameter, 0.05, 0.15..=1.2, " mm");
                                                        modified |= ps_drag(&mut cols[0], "Min Layer Height", "Minimum reliable layer height for this nozzle.", &mut p.min_layer_height, 0.01, 0.04..=0.4, " mm");

                                                        cols[1].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Nozzle Material").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_ext_nozzle_type")
                                                                    .width(136.0)
                                                                    .selected_text(p.nozzle_type.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for nt in NozzleType::ALL {
                                                                            if ui.selectable_value(&mut p.nozzle_type, nt, nt.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[1].add_space(4.0);
                                                        modified |= ps_drag(&mut cols[1], "Max Layer Height", "Maximum reliable layer height (~75% of nozzle diameter).", &mut p.max_layer_height, 0.01, 0.12..=0.8, " mm");
                                                    });
                                                },
                                            );

                                            // Card 2: Retraction & Prime
                                            ps_card(
                                                ui,
                                                "RETRACTION & PRIME",
                                                "Filament pullback lengths and speeds to prevent stringing during travel moves.",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "Retraction Length", "Distance to retract filament before travel.", &mut p.retraction_length, 0.1, 0.0..=10.0, " mm");
                                                        modified |= ps_drag(&mut cols[0], "Retraction Speed", "Speed when pulling filament back.", &mut p.retraction_speed, 1.0, 10.0..=120.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[0], "Min Travel to Retract", "Skip retraction on travel moves shorter than this.", &mut p.min_travel_before_retract, 0.1, 0.0..=10.0, " mm");

                                                        modified |= ps_drag(&mut cols[1], "Extra on Restart", "Extra filament primed after unretracting (can be negative).", &mut p.retract_restart_extra, 0.02, -2.0..=2.0, " mm");
                                                        modified |= ps_drag(&mut cols[1], "Deretraction Speed", "Speed when priming filament back into the meltzone.", &mut p.deretraction_speed, 1.0, 10.0..=120.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[1], "Toolchange Retract", "Retraction length used during filament/tool changes.", &mut p.retract_length_toolchange, 0.5, 0.0..=30.0, " mm");
                                                    });
                                                },
                                            );

                                            // Card 3: Z-Hop & Wipe
                                            ps_card(
                                                ui,
                                                "Z-HOP & WIPE",
                                                "Nozzle lift clearance over printed parts and oozing wipe behavior.",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "Z-Hop Height", "Vertical lift during retracted travel moves.", &mut p.z_hop, 0.05, 0.0..=3.0, " mm");
                                                        modified |= ps_drag(&mut cols[0], "Z-Hop Above Z", "Only perform Z-hop above this Z height.", &mut p.retract_lift_above, 0.1, 0.0..=50.0, " mm");
                                                        modified |= ps_toggle(&mut cols[0], &mut p.wipe_while_retracting, "Wipe while retracting", "Move along the perimeter while retracting to reduce seam blobs.");

                                                        cols[1].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Z-Hop Type").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                egui::ComboBox::from_id_salt("ps_zhop_type")
                                                                    .width(136.0)
                                                                    .selected_text(p.z_hop_type.label())
                                                                    .show_ui(ui, |ui| {
                                                                        for zt in ZHopType::ALL {
                                                                            if ui.selectable_value(&mut p.z_hop_type, zt, zt.label()).changed() {
                                                                                modified = true;
                                                                            }
                                                                        }
                                                                    });
                                                            });
                                                        });
                                                        cols[1].add_space(4.0);
                                                        modified |= ps_drag(&mut cols[1], "Wipe Distance", "Distance to wipe nozzle along wall during retract.", &mut p.wipe_distance, 0.2, 0.0..=10.0, " mm");
                                                        modified |= ps_drag(&mut cols[1], "Retract Before Wipe", "Percentage of retraction performed before wiping starts.", &mut p.retract_before_wipe_pct, 5.0, 0.0..=100.0, "%");
                                                        modified |= ps_toggle(&mut cols[1], &mut p.retract_on_layer_change, "Retract on layer change", "Always retract before stepping Z to the next layer.");
                                                    });
                                                },
                                            );
                                        }

                                        PrinterSettingsTab::Motion => {
                                            // Card 1: Maximum Feedrates
                                            ps_card(
                                                ui,
                                                "MAXIMUM FEEDRATES",
                                                "Hardware top speeds per axis used for time estimation and M203 limits.",
                                                &mut |ui| {
                                                    ui.columns(3, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "X / Y", "Maximum XY travel/print speed.", &mut p.max_speed_mm_s, 5.0, 50.0..=1500.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[1], "Z Axis", "Maximum Z-axis leadscrew/belt speed.", &mut p.max_speed_z, 1.0, 4.0..=100.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[2], "Extruder E", "Maximum extruder feedrate.", &mut p.max_speed_e, 1.0, 10.0..=200.0, " mm/s");
                                                    });
                                                },
                                            );

                                            // Card 2: Maximum Accelerations
                                            ps_card(
                                                ui,
                                                "MAXIMUM ACCELERATIONS",
                                                "Axis and motion-phase acceleration ceilings (M201 / Klipper SET_VELOCITY_LIMIT).",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "Max Accel X / Y", "Overall XY acceleration ceiling.", &mut p.max_accel_mm_s2, 100.0, 500.0..=60_000.0, " mm/s²");
                                                        modified |= ps_drag(&mut cols[0], "Max Accel Z", "Z-axis acceleration limit.", &mut p.max_accel_z, 25.0, 50.0..=5_000.0, " mm/s²");
                                                        modified |= ps_drag(&mut cols[0], "Max Accel E", "Extruder motor acceleration limit.", &mut p.max_accel_e, 100.0, 500.0..=20_000.0, " mm/s²");

                                                        modified |= ps_drag(&mut cols[1], "Accel Extruding", "Maximum acceleration while extruding.", &mut p.max_accel_extruding, 100.0, 500.0..=60_000.0, " mm/s²");
                                                        modified |= ps_drag(&mut cols[1], "Accel Retracting", "Maximum acceleration during retractions.", &mut p.max_accel_retracting, 100.0, 500.0..=60_000.0, " mm/s²");
                                                        modified |= ps_drag(&mut cols[1], "Accel Travel", "Maximum acceleration during non-printing travel.", &mut p.max_accel_travel, 100.0, 500.0..=60_000.0, " mm/s²");
                                                    });
                                                },
                                            );

                                            // Card 3: Jerk & Junction Deviation
                                            ps_card(
                                                ui,
                                                "JERK & CORNERING",
                                                "Cornering velocity limits for Marlin (M205) and Klipper (SQUARE_CORNER_VELOCITY).",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        modified |= ps_drag(&mut cols[0], "Max Jerk X / Y", "Maximum instantaneous XY cornering speed.", &mut p.max_jerk_xy, 0.5, 1.0..=40.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[0], "Max Jerk E", "Maximum extruder jerk.", &mut p.max_jerk_e, 0.2, 0.5..=20.0, " mm/s");

                                                        modified |= ps_drag(&mut cols[1], "Max Jerk Z", "Maximum Z-axis jerk.", &mut p.max_jerk_z, 0.1, 0.1..=5.0, " mm/s");
                                                        modified |= ps_drag(&mut cols[1], "Junction Deviation", "Marlin Classic/JD cornering deviation.", &mut p.max_junction_deviation, 0.005, 0.005..=0.5, " mm");
                                                    });
                                                },
                                            );
                                        }

                                        PrinterSettingsTab::Multimaterial => {
                                            // Card 1: Toolhead & Filament Changer
                                            ps_card(
                                                ui,
                                                "EXTRUDER & FILAMENT CHANGER",
                                                "Configure independent multi-toolhead printers (IDEX, Prusa XL) or single-nozzle changers (AMS, MMU, CFS, ACE).",
                                                &mut |ui| {
                                                    ui.columns(2, |cols| {
                                                        cols[0].horizontal(|ui| {
                                                            ui.set_min_height(26.0);
                                                            ui.label(RichText::new("Extruder / Toolhead Count").size(12.5).color(tokens.text_secondary));
                                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                modified |= ui.add_sized(
                                                                    vec2(92.0, 24.0),
                                                                    egui::DragValue::new(&mut p.extruder_count).range(1..=16),
                                                                ).changed();
                                                            });
                                                        });
                                                        cols[0].add_space(6.0);
                                                        modified |= ps_toggle(
                                                            &mut cols[0],
                                                            &mut p.single_extruder_multi_material,
                                                            "Single-extruder multi-material",
                                                            "Enable for AMS, AMS Lite, MMU3, CFS, ACE Pro or Co Print filament changers.",
                                                        );

                                                        modified |= ps_drag(
                                                            &mut cols[1],
                                                            "Toolchange Retract",
                                                            "Filament pullback length executed during tool/material swaps.",
                                                            &mut p.retract_length_toolchange,
                                                            0.5,
                                                            0.0..=30.0,
                                                            " mm",
                                                        );
                                                    });
                                                },
                                            );

                                            // Card 2: Active Mode Summary + Quick Jump
                                            let (mode_title, mode_desc) = if p.extruder_count > 1 {
                                                (
                                                    format!("Multi-Toolhead / IDEX ({} extruders)", p.extruder_count),
                                                    "Each toolhead operates independently with dedicated tool-change G-code and minimal purge waste.",
                                                )
                                            } else if p.single_extruder_multi_material {
                                                (
                                                    "Single-Extruder Filament Changer (AMS / MMU / CFS / ACE)".to_string(),
                                                    "Multiple filaments share one hotend. Pair with Prime Tower in Process -> Others for clean color transitions.",
                                                )
                                            } else {
                                                (
                                                    "Single-Extruder Printer".to_string(),
                                                    "Standard single-filament configuration. Increase toolhead count or enable Single-Extruder Multi-Material to activate swaps.",
                                                )
                                            };

                                            ps_card(
                                                ui,
                                                "ACTIVE MULTIMATERIAL MODE",
                                                "",
                                                &mut |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.vertical(|ui| {
                                                            ui.label(RichText::new(&mode_title).size(13.5).strong().color(tokens.text_primary));
                                                            ui.add_space(3.0);
                                                            ui.label(RichText::new(mode_desc).size(12.0).color(tokens.text_secondary));
                                                        });
                                                    });
                                                    ui.add_space(10.0);
                                                    let jump_btn = egui::Button::new(
                                                        RichText::new("Edit Tool-change G-code ->")
                                                            .size(12.0)
                                                            .color(tokens.accent_text),
                                                    )
                                                    .fill(tokens.accent)
                                                    .corner_radius(CornerRadius::same(6));
                                                    if ui.add(jump_btn).clicked() {
                                                        jump_to_toolchange = true;
                                                    }
                                                },
                                            );
                                        }

                                        PrinterSettingsTab::MachineGcode => {
                                            let hooks: [(&str, &str, bool); 8] = [
                                                ("Start", "Executed once before printing begins (homing, heating, bed mesh, purge line).", !p.machine_start_gcode.trim().is_empty()),
                                                ("End", "Executed once after the last layer (park head, cool down, disable motors).", !p.machine_end_gcode.trim().is_empty()),
                                                ("First Layer", "Injected right before layer 0 starts printing.", !p.first_layer_gcode.trim().is_empty()),
                                                ("Before Layer", "Injected before every Z-step to a new layer.", !p.before_layer_change_gcode.trim().is_empty()),
                                                ("Layer Change", "Injected immediately after moving to a new layer Z.", !p.layer_change_gcode.trim().is_empty()),
                                                ("Tool Change", "Executed when switching extruders or AMS/MMU filament slots.", !p.tool_change_gcode.trim().is_empty()),
                                                ("Time-lapse", "Executed on layer changes to trigger camera snapshots (e.g. M240 / TIMELAPSE_TAKE_FRAME).", !p.timelapse_gcode.trim().is_empty()),
                                                ("Pause", "Executed when pausing for filament swaps or embedded magnets (e.g. M600 / PAUSE).", !p.pause_gcode.trim().is_empty()),
                                            ];
                                            let active_hook = self.printer_gcode_hook.min(hooks.len() - 1);

                                            // Hook selector pill bar + Reset G-code button
                                            ui.horizontal_wrapped(|ui| {
                                                for (idx, (lbl, _desc, has_code)) in hooks.iter().enumerate() {
                                                    let sel = active_hook == idx;
                                                    let display = if *has_code {
                                                        format!("* {lbl}")
                                                    } else {
                                                        (*lbl).to_string()
                                                    };
                                                    let btn = egui::Button::new(
                                                        RichText::new(display).size(12.0).color(if sel {
                                                            tokens.accent_text
                                                        } else {
                                                            tokens.text_secondary
                                                        }),
                                                    )
                                                    .fill(if sel { tokens.accent } else { tokens.bg_card })
                                                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                    .corner_radius(CornerRadius::same(6));
                                                    if ui.add(btn).clicked() {
                                                        self.printer_gcode_hook = idx;
                                                    }
                                                }
                                            });
                                            ui.add_space(10.0);

                                            let active_idx = self.printer_gcode_hook.min(hooks.len() - 1);
                                            let (hook_name, hook_desc, _) = hooks[active_idx];
                                            let active_text: &mut String = match active_idx {
                                                0 => &mut p.machine_start_gcode,
                                                1 => &mut p.machine_end_gcode,
                                                2 => &mut p.first_layer_gcode,
                                                3 => &mut p.before_layer_change_gcode,
                                                4 => &mut p.layer_change_gcode,
                                                5 => &mut p.tool_change_gcode,
                                                6 => &mut p.timelapse_gcode,
                                                _ => &mut p.pause_gcode,
                                            };

                                            // Main Code Editor Card
                                            Frame::new()
                                                .fill(tokens.bg_card)
                                                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                .corner_radius(CornerRadius::same(8))
                                                .inner_margin(Margin::symmetric(14, 12))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(format!("{hook_name} G-code"))
                                                                .size(13.0)
                                                                .strong()
                                                                .color(tokens.accent),
                                                        );
                                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                            if ui
                                                                .small_button("Reset All G-code")
                                                                .on_hover_text("Restore default firmware G-code templates")
                                                                .clicked()
                                                            {
                                                                reset_gcode = true;
                                                            }
                                                        });
                                                    });
                                                    ui.label(RichText::new(hook_desc).size(11.5).color(tokens.text_muted));
                                                    ui.add_space(8.0);
                                                    let resp = ui.add(
                                                        egui::TextEdit::multiline(active_text)
                                                            .font(egui::TextStyle::Monospace)
                                                            .desired_rows(13)
                                                            .desired_width(f32::INFINITY)
                                                            .code_editor(),
                                                    );
                                                    modified |= resp.changed();
                                                    ui.add_space(10.0);

                                                    // Clickable placeholder chips
                                                    ui.label(
                                                        RichText::new("INSERT PLACEHOLDER (click to append)")
                                                            .size(10.5)
                                                            .strong()
                                                            .monospace()
                                                            .color(tokens.text_muted),
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.horizontal_wrapped(|ui| {
                                                        for ph in [
                                                            "[first_layer_temperature]",
                                                            "[first_layer_bed_temperature]",
                                                            "[nozzle_diameter]",
                                                            "[bed_size_x]",
                                                            "[bed_size_y]",
                                                            "[layer_num]",
                                                            "[layer_z]",
                                                        ] {
                                                            let chip = egui::Button::new(
                                                                RichText::new(ph)
                                                                    .size(11.0)
                                                                    .monospace()
                                                                    .color(tokens.text_secondary),
                                                            )
                                                            .fill(tokens.bg_panel)
                                                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                            .corner_radius(CornerRadius::same(5));
                                                            if ui.add(chip).clicked() {
                                                                if !active_text.is_empty() && !active_text.ends_with('\n') && !active_text.ends_with(' ') {
                                                                    active_text.push(' ');
                                                                }
                                                                active_text.push_str(ph);
                                                                modified = true;
                                                            }
                                                        }
                                                    });
                                                });
                                        }
                                    }
                                });

                            if jump_to_toolchange {
                                self.printer_settings_tab = PrinterSettingsTab::MachineGcode;
                                self.printer_gcode_hook = 5;
                            }
                                });
                            });
                    });
                });

                // Subtle footer divider
                let f_div = ui.allocate_exact_size(vec2(win_w, 1.0), egui::Sense::hover()).0;
                ui.painter().rect_filled(f_div, 0.0, tokens.border_subtle);

                // ── Bottom Action Footer ────────────────────────────────────
                Frame::new()
                    .fill(tokens.bg_header)
                    .corner_radius(CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 10,
                        se: 10,
                    })
                    .inner_margin(Margin::symmetric(18, 9))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 36.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Changes are saved automatically to ~/.config/ferrislicer/printers_overrides.ini")
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let done_btn = egui::Button::new(
                                    RichText::new("Done")
                                        .size(12.5)
                                        .strong()
                                        .color(tokens.accent_text),
                                )
                                .fill(tokens.accent)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add_sized(vec2(88.0, 28.0), done_btn).clicked() {
                                    close_now = true;
                                }
                            });
                        });
                    });
            });

        if reset_gcode {
            let p = &mut self.printers[self.active_printer];
            p.machine_start_gcode = PrinterProfile::default_start_gcode(p.gcode_flavor);
            p.machine_end_gcode = PrinterProfile::default_end_gcode(p.gcode_flavor);
            p.before_layer_change_gcode = ";BEFORE_LAYER_CHANGE [layer_num] at Z=[layer_z]".to_string();
            p.layer_change_gcode = ";AFTER_LAYER_CHANGE [layer_num]".to_string();
            p.first_layer_gcode = ";FIRST_LAYER_START (Nozzle [first_layer_temperature]C, Bed [first_layer_bed_temperature]C)".to_string();
            modified = true;
            self.status_message = "Reset Machine G-code to firmware defaults".to_string();
        }
        if reset_printer {
            let (vendor, name) = {
                let p = &self.printers[self.active_printer];
                (p.vendor.clone(), p.name.clone())
            };
            if let Some(def) = PrinterProfile::default_for(&vendor, &name) {
                let lbl = def.display_name();
                self.printers[self.active_printer] = def;
                modified = true;
                self.status_message = format!("Reset printer '{lbl}' to factory defaults");
            }
        }
        if let Some(new_name) = create_copy_name {
            let mut copy = self.printers[self.active_printer].clone();
            copy.name = new_name.clone();
            let v = copy.vendor.clone();
            if !self.printers.iter().any(|pr| pr.vendor == v && pr.name == new_name) {
                let lbl = copy.display_name();
                self.printers.push(copy);
                self.printers.sort_by(|a, b| {
                    a.display_name()
                        .to_ascii_lowercase()
                        .cmp(&b.display_name().to_ascii_lowercase())
                });
                if let Some(idx) = self
                    .printers
                    .iter()
                    .position(|pr| pr.vendor == v && pr.name == new_name)
                {
                    self.active_printer = idx;
                }
                self.persist_printer_overrides();
                self.persist_prefs();
                self.status_message = format!("Created printer copy '{lbl}' (original kept intact)");
            } else {
                self.status_message = format!("A printer named '{v} {new_name}' already exists");
            }
        }
        if delete_copy && self.printers.len() > 1 {
            let removed = self.printers.remove(self.active_printer);
            self.active_printer = self.active_printer.min(self.printers.len() - 1);
            self.persist_printer_overrides();
            self.persist_prefs();
            self.current_plate_mut().slice_result = None;
            self.status_message = format!("Deleted custom printer '{}'", removed.display_name());
        }
        if modified {
            self.persist_printer_overrides();
            self.current_plate_mut().slice_result = None;
        }
        if close_now || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.printer_copy_name = None;
            self.printer_settings_open = false;
        }
    }

    /// Spacious, modern 2-pane Material / Filament Settings dialog (Filament, Cooling, Overrides, Multimaterial, G-code).
    fn draw_filament_settings_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        let mut close_now = false;
        let mut modified = false;
        let mut reset_filament = false;
        let mut reset_gcode = false;
        let mut delete_copy = false;
        let mut create_copy_name: Option<String> = None;

        let screen = ctx.screen_rect();
        let win_w = (screen.width() - 48.0).clamp(680.0, 940.0);
        let win_h = (screen.height() - 48.0).clamp(520.0, 660.0);
        let sidebar_w = 208.0_f32;
        let copy_bar_h = if self.filament_copy_name.is_some() { 42.0_f32 } else { 0.0_f32 };
        let header_h = 64.0_f32 + copy_bar_h;
        let footer_h = 46.0_f32;
        let body_h = (win_h - header_h - footer_h - 4.0).max(300.0);

        let (fil_title, f_vendor, f_name, is_custom_copy, fil_swatch, spec_mat, spec_noz, spec_bed, spec_vol, spec_fan, spec_pa) = {
            let f = &self.filaments[self.active_filament];
            (
                f.display_name(),
                f.vendor.clone(),
                f.name.clone(),
                FilamentProfile::default_for(&f.vendor, &f.name).is_none(),
                Color32::from_rgb(f.color[0], f.color[1], f.color[2]),
                f.material.clone(),
                format!("{:.0}°C Nozzle", f.nozzle_temp),
                format!("{:.0}°C Bed", f.bed_temp),
                format!("{:.1} mm³/s", f.max_volumetric_speed),
                format!("{:.0}% / {:.0}%", f.min_fan_speed_pct, f.fan_percent),
                if f.pressure_advance_enabled {
                    format!("{:.3}", f.pressure_advance)
                } else {
                    "Off".to_string()
                },
            )
        };

        let fs_card = |ui: &mut Ui,
                       title: &str,
                       subtitle: &str,
                       add_body: &mut dyn FnMut(&mut Ui)| {
            Frame::new()
                .fill(tokens.bg_card)
                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(title)
                                .size(12.0)
                                .strong()
                                .color(tokens.accent),
                        );
                        if !subtitle.is_empty() {
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(subtitle)
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                        }
                        ui.add_space(10.0);
                        ui.spacing_mut().item_spacing.x = 18.0;
                        add_body(ui);
                    });
                });
            ui.add_space(12.0);
        };

        let fs_drag = |ui: &mut Ui,
                       label: &str,
                       hint: &str,
                       val: &mut f32,
                       speed: f64,
                       range: std::ops::RangeInclusive<f32>,
                       suffix: &str|
         -> bool {
            let mut ch = false;
            ui.horizontal(|ui| {
                ui.set_min_height(26.0);
                let lbl = ui.label(
                    RichText::new(label)
                        .size(12.5)
                        .color(tokens.text_secondary),
                );
                if !hint.is_empty() {
                    lbl.on_hover_text(hint);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let resp = ui.add_sized(
                        vec2(108.0, 24.0),
                        egui::DragValue::new(val)
                            .speed(speed)
                            .range(range)
                            .suffix(suffix),
                    );
                    if !hint.is_empty() {
                        resp.clone().on_hover_text(hint);
                    }
                    ch = resp.changed();
                });
            });
            ui.add_space(4.0);
            ch
        };

        let fs_usize = |ui: &mut Ui,
                        label: &str,
                        hint: &str,
                        val: &mut usize,
                        range: std::ops::RangeInclusive<usize>,
                        suffix: &str|
         -> bool {
            let mut ch = false;
            ui.horizontal(|ui| {
                ui.set_min_height(26.0);
                let lbl = ui.label(
                    RichText::new(label)
                        .size(12.5)
                        .color(tokens.text_secondary),
                );
                if !hint.is_empty() {
                    lbl.on_hover_text(hint);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let resp = ui.add_sized(
                        vec2(108.0, 24.0),
                        egui::DragValue::new(val).range(range).suffix(suffix),
                    );
                    if !hint.is_empty() {
                        resp.clone().on_hover_text(hint);
                    }
                    ch = resp.changed();
                });
            });
            ui.add_space(4.0);
            ch
        };

        let fs_toggle = |ui: &mut Ui, val: &mut bool, label: &str, hint: &str| -> bool {
            let mut ch = false;
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                let resp = ui.checkbox(
                    val,
                    RichText::new(label).size(12.5).color(tokens.text_primary),
                );
                ch = resp.changed();
                if !hint.is_empty() {
                    resp.on_hover_text(hint);
                }
            });
            ui.add_space(4.0);
            ch
        };

        let spec_badge = |ui: &mut Ui, text: &str| {
            Frame::new()
                .fill(tokens.bg_card)
                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(text)
                            .size(11.0)
                            .monospace()
                            .color(tokens.text_secondary),
                    );
                });
        };

        egui::Window::new("Material Settings")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(win_w, win_h))
            .max_size(vec2(win_w, win_h))
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(0)),
            )
            .show(ctx, |ui| {
                ui.set_width(win_w);
                ui.set_max_width(win_w);
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

                // ── Top Header Bar ──────────────────────────────────────────
                Frame::new()
                    .fill(tokens.bg_header)
                    .corner_radius(CornerRadius {
                        nw: 10,
                        ne: 10,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(18, 12))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 36.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    let (dot_r, _) = ui.allocate_exact_size(vec2(13.0, 13.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dot_r.center(), 6.0, fil_swatch);
                                    ui.painter().circle_stroke(dot_r.center(), 6.0, Stroke::new(1.0_f32, tokens.border_strong));
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(&fil_title)
                                            .size(15.5)
                                            .strong()
                                            .color(tokens.text_primary),
                                    );
                                });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if is_custom_copy {
                                        spec_badge(ui, "Custom Copy");
                                    }
                                    spec_badge(ui, &spec_mat);
                                    spec_badge(ui, &spec_noz);
                                    spec_badge(ui, &spec_bed);
                                    spec_badge(ui, &spec_vol);
                                });
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                                    close_now = true;
                                }
                                ui.add_space(6.0);
                                if is_custom_copy {
                                    let del_btn = egui::Button::new(
                                        RichText::new("Delete Copy")
                                            .size(12.0)
                                            .color(tokens.danger),
                                    )
                                    .fill(tokens.bg_card)
                                    .stroke(Stroke::new(1.0_f32, tokens.danger))
                                    .corner_radius(CornerRadius::same(6));
                                    if ui
                                        .add_sized(vec2(104.0, 28.0), del_btn)
                                        .on_hover_text("Delete this custom material copy")
                                        .clicked()
                                    {
                                        delete_copy = true;
                                    }
                                } else {
                                    let reset_btn = egui::Button::new(
                                        RichText::new("Reset Defaults")
                                            .size(12.0)
                                            .color(tokens.text_secondary),
                                    )
                                    .fill(tokens.bg_card)
                                    .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                                    .corner_radius(CornerRadius::same(6));
                                    if ui
                                        .add_sized(vec2(114.0, 28.0), reset_btn)
                                        .on_hover_text("Restore all factory defaults for this material")
                                        .clicked()
                                    {
                                        reset_filament = true;
                                    }
                                }
                                ui.add_space(4.0);
                                let copy_btn = egui::Button::new(
                                    RichText::new("Save Copy")
                                        .size(12.0)
                                        .color(tokens.text_primary),
                                )
                                .fill(tokens.bg_card)
                                .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                                .corner_radius(CornerRadius::same(6));
                                if ui
                                    .add_sized(vec2(88.0, 28.0), copy_btn)
                                    .on_hover_text("Duplicate this material into a new custom profile (keeps original with all its edits)")
                                    .clicked()
                                {
                                    let mut n = 1usize;
                                    let suggested = loop {
                                        let cand = if n == 1 {
                                            format!("{f_name} (Copy)")
                                        } else {
                                            format!("{f_name} (Copy {n})")
                                        };
                                        if !self.filaments.iter().any(|fl| fl.vendor == f_vendor && fl.name == cand) {
                                            break cand;
                                        }
                                        n += 1;
                                    };
                                    self.filament_copy_name = Some(suggested);
                                }
                            });
                        });
                    });

                // Inline Save-Copy prompt bar
                if self.filament_copy_name.is_some() {
                    let mut cancel_copy = false;
                    let mut confirm_copy = false;
                    Frame::new()
                        .fill(tokens.bg_card)
                        .inner_margin(Margin::symmetric(18, 7))
                        .show(ui, |ui| {
                            ui.set_width(win_w - 36.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("New copy under '{f_vendor}':"))
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.accent),
                                );
                                if let Some(ref mut name_buf) = self.filament_copy_name {
                                    let edit = ui.add_sized(
                                        vec2(280.0, 24.0),
                                        egui::TextEdit::singleline(name_buf)
                                            .hint_text("Material name..."),
                                    );
                                    if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                        confirm_copy = true;
                                    }
                                }
                                let ok_btn = egui::Button::new(
                                    RichText::new("Create Copy")
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.accent_text),
                                )
                                .fill(tokens.accent)
                                .corner_radius(CornerRadius::same(5));
                                if ui.add_sized(vec2(96.0, 26.0), ok_btn).clicked() {
                                    confirm_copy = true;
                                }
                                if ui.small_button("Cancel").clicked() {
                                    cancel_copy = true;
                                }
                            });
                        });
                    if confirm_copy {
                        if let Some(name) = self.filament_copy_name.take() {
                            let trimmed = name.trim().to_string();
                            if !trimmed.is_empty() {
                                create_copy_name = Some(trimmed);
                            }
                        }
                    } else if cancel_copy {
                        self.filament_copy_name = None;
                    }
                }

                let h_div = ui.allocate_exact_size(vec2(win_w, 1.0), egui::Sense::hover()).0;
                ui.painter().rect_filled(h_div, 0.0, tokens.border_subtle);

                // ── Main 2-Pane Body ────────────────────────────────────────
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // Left Navigation Rail
                    ui.vertical(|ui| {
                        ui.set_width(sidebar_w);
                        ui.set_max_width(sidebar_w);
                        Frame::new()
                            .fill(tokens.bg_app)
                            .inner_margin(Margin::symmetric(10, 12))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(sidebar_w - 20.0);
                                    ui.set_min_height(body_h - 24.0);

                                    ui.label(
                                        RichText::new("SECTIONS")
                                            .size(10.5)
                                            .strong()
                                            .monospace()
                                            .color(tokens.text_muted),
                                    );
                                    ui.add_space(6.0);

                                    for tab in FilamentSettingsTab::ALL {
                                        let sel = self.filament_settings_tab == tab;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            vec2(sidebar_w - 20.0, 48.0),
                                            egui::Sense::click(),
                                        );
                                        let bg = if sel {
                                            tokens.accent_soft
                                        } else if resp.hovered() {
                                            tokens.bg_hover
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
                                        if sel {
                                            let bar = egui::Rect::from_min_size(
                                                egui::pos2(rect.left(), rect.top() + 8.0),
                                                vec2(3.0, rect.height() - 16.0),
                                            );
                                            ui.painter().rect_filled(bar, CornerRadius::same(2), tokens.accent);
                                        }

                                        let icon_rect = egui::Rect::from_center_size(
                                            egui::pos2(rect.left() + 20.0, rect.center().y),
                                            vec2(15.0, 15.0),
                                        );
                                        draw_icon(
                                            ui.painter(),
                                            icon_rect,
                                            tab.icon(),
                                            if sel { tokens.accent } else { tokens.text_muted },
                                        );

                                        ui.painter().text(
                                            egui::pos2(rect.left() + 36.0, rect.top() + 14.0),
                                            egui::Align2::LEFT_CENTER,
                                            tab.label(),
                                            FontId::proportional(13.0),
                                            if sel { tokens.text_primary } else { tokens.text_secondary },
                                        );
                                        ui.painter().text(
                                            egui::pos2(rect.left() + 36.0, rect.top() + 32.0),
                                            egui::Align2::LEFT_CENTER,
                                            tab.subtitle(),
                                            FontId::proportional(10.5),
                                            tokens.text_muted,
                                        );

                                        if resp.clicked() {
                                            self.filament_settings_tab = tab;
                                        }
                                        ui.add_space(4.0);
                                    }

                                    let rem = ui.available_height() - 108.0;
                                    if rem > 8.0 {
                                        ui.add_space(rem);
                                    }
                                    Frame::new()
                                        .fill(tokens.bg_card)
                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(sidebar_w - 40.0);
                                                ui.label(
                                                    RichText::new("ACTIVE SUMMARY")
                                                        .size(10.0)
                                                        .strong()
                                                        .monospace()
                                                        .color(tokens.text_muted),
                                                );
                                                ui.add_space(4.0);
                                                kv_row(ui, "Fan", &spec_fan, tokens);
                                                kv_row(ui, "PA (K)", &spec_pa, tokens);
                                                kv_row(ui, "Flow", &spec_vol, tokens);
                                            });
                                        });
                                });
                            });
                    });

                    let v_div = ui
                        .allocate_exact_size(vec2(1.0, body_h), egui::Sense::hover())
                        .0;
                    ui.painter().rect_filled(v_div, 0.0, tokens.border_subtle);

                    // Right Scrollable Content Canvas
                    let content_w = (win_w - sidebar_w - 1.0).max(460.0);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.set_max_width(content_w);
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .inner_margin(Margin::symmetric(20, 14))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(content_w - 40.0);
                                    ui.set_min_height(body_h - 28.0);

                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(self.filament_settings_tab.label())
                                                .size(16.0)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(self.filament_settings_tab.subtitle())
                                                .size(12.0)
                                                .color(tokens.text_muted),
                                        );
                                    });
                                    ui.add_space(10.0);

                                    let f = &mut self.filaments[self.active_filament];

                                    ScrollArea::vertical()
                                        .id_salt("filament_settings_scroll")
                                        .max_height((body_h - 62.0).max(260.0))
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.set_width(content_w - 50.0);
                                            match self.filament_settings_tab {
                                                FilamentSettingsTab::Filament => {
                                                    // Card 1: Physical Properties & Cost
                                                    fs_card(
                                                        ui,
                                                        "PHYSICAL PROPERTIES & COST",
                                                        "Spool geometry, polymer density, glass-transition temperature (Tg) and nozzle requirements.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Filament Diameter", "Nominal filament diameter (standard 1.75 mm).", &mut f.diameter_mm, 0.01, 1.50..=3.00, " mm");
                                                                modified |= fs_drag(&mut cols[0], "Spool Cost", "Price per kilogram used for print cost estimates.", &mut f.cost_per_kg, 0.5, 0.0..=500.0, " $/kg");
                                                                modified |= fs_toggle(&mut cols[0], &mut f.needs_enclosure, "Requires enclosed chamber", "Warn if sliced on an open-frame printer.");

                                                                modified |= fs_drag(&mut cols[1], "Density", "Polymer density used to compute filament weight in grams.", &mut f.density_g_cm3, 0.01, 0.50..=3.00, " g/cm³");
                                                                modified |= fs_drag(&mut cols[1], "Softening Temp (Tg)", "Glass transition temperature for heat-creep awareness.", &mut f.softening_temp, 1.0, 30.0..=250.0, " °C");
                                                                modified |= fs_toggle(&mut cols[1], &mut f.abrasive, "Abrasive (CF / GF / Glow)", "Warn when paired with a non-hardened Brass nozzle.");
                                                            });
                                                        },
                                                    );

                                                    // Card 2: Print Temperatures
                                                    fs_card(
                                                        ui,
                                                        "PRINT TEMPERATURES",
                                                        "Nozzle, bed, active chamber and standby temperatures for this spool.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Nozzle Temp", "Printing temperature for layers above layer 0.", &mut f.nozzle_temp, 1.0, 160.0..=400.0, " °C");
                                                                modified |= fs_drag(&mut cols[0], "Bed Temp", "Heated bed temperature for layers above layer 0.", &mut f.bed_temp, 1.0, 0.0..=150.0, " °C");
                                                                modified |= fs_drag(&mut cols[0], "Recommended Min", "Lower bound of safe nozzle temperature range.", &mut f.recommended_nozzle_min, 1.0, 150.0..=380.0, " °C");
                                                                modified |= fs_drag(&mut cols[0], "Chamber Temp", "Target active chamber temperature (M141 when printer supports it).", &mut f.chamber_temp, 1.0, 0.0..=90.0, " °C");

                                                                modified |= fs_drag(&mut cols[1], "First Layer Nozzle", "Hotend temperature for layer 0 bed adhesion.", &mut f.first_layer_nozzle_temp, 1.0, 160.0..=400.0, " °C");
                                                                modified |= fs_drag(&mut cols[1], "First Layer Bed", "Heated bed temperature for layer 0.", &mut f.first_layer_bed_temp, 1.0, 0.0..=150.0, " °C");
                                                                modified |= fs_drag(&mut cols[1], "Recommended Max", "Upper bound of safe nozzle temperature range.", &mut f.recommended_nozzle_max, 1.0, 180.0..=420.0, " °C");
                                                                modified |= fs_drag(&mut cols[1], "Idle / Standby Temp", "Standby nozzle temp when parked (0 = disabled).", &mut f.idle_temp, 1.0, 0.0..=300.0, " °C");
                                                            });
                                                        },
                                                    );

                                                    // Card 3: Flow, Pressure Advance & Shrinkage
                                                    fs_card(
                                                        ui,
                                                        "FLOW, PRESSURE ADVANCE & SHRINKAGE",
                                                        "Extrusion multiplier, meltzone volumetric ceiling, PA factor and dimensional compensation.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Flow Ratio", "Extrusion multiplier (e.g. 0.98 for PLA, 0.95 for PETG).", &mut f.flow_ratio, 0.005, 0.50..=1.50, "");
                                                                modified |= fs_drag(&mut cols[0], "Pressure Advance", "Linear/Pressure Advance K factor (M900 / SET_PRESSURE_ADVANCE).", &mut f.pressure_advance, 0.002, 0.0..=0.50, "");
                                                                modified |= fs_toggle(&mut cols[0], &mut f.pressure_advance_enabled, "Enable Pressure Advance", "Emit firmware Pressure Advance command in G-code header.");

                                                                modified |= fs_drag(&mut cols[1], "Max Volumetric Speed", "Hotend melt-rate ceiling in mm³/s (caps print speed automatically).", &mut f.max_volumetric_speed, 0.5, 1.0..=60.0, " mm³/s");
                                                                modified |= fs_drag(&mut cols[1], "Shrinkage XY", "Horizontal thermal contraction percentage (99.4% for ABS).", &mut f.shrinkage_xy_pct, 0.05, 95.0..=105.0, "%");
                                                                modified |= fs_drag(&mut cols[1], "Shrinkage Z", "Vertical thermal contraction percentage.", &mut f.shrinkage_z_pct, 0.05, 95.0..=105.0, "%");
                                                            });
                                                        },
                                                    );
                                                }

                                                FilamentSettingsTab::Cooling => {
                                                    // Card 1: Part Cooling Fan
                                                    fs_card(
                                                        ui,
                                                        "PART COOLING FAN",
                                                        "Primary part cooling ramp, minimum/maximum speeds and overhang boost.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Max Fan Speed", "Target full part-cooling fan percentage.", &mut f.fan_percent, 1.0, 0.0..=100.0, "%");
                                                                modified |= fs_drag(&mut cols[0], "Overhang / Bridge Fan", "Fan speed boost on bridges and steep overhangs.", &mut f.overhang_fan_speed_pct, 1.0, 0.0..=100.0, "%");
                                                                modified |= fs_usize(&mut cols[0], "No Cooling First Layers", "Keep part cooling fan off for the first N layers.", &mut f.no_cooling_first_layers, 0..=15, " layers");

                                                                modified |= fs_drag(&mut cols[1], "Min Fan Speed", "Baseline cooling speed for slow/large layers.", &mut f.min_fan_speed_pct, 1.0, 0.0..=100.0, "%");
                                                                modified |= fs_usize(&mut cols[1], "Full Fan at Layer", "Layer index where fan reaches full target speed.", &mut f.full_fan_speed_at_layer, 0..=20, "");
                                                                modified |= fs_toggle(&mut cols[1], &mut f.keep_fan_always_on, "Keep fan always on", "Never turn part cooling fan completely off after initial layers.");
                                                            });
                                                        },
                                                    );

                                                    // Card 2: Layer Time & Slow Down
                                                    fs_card(
                                                        ui,
                                                        "LAYER TIME & SLOW DOWN",
                                                        "Automatically throttle print speed on small layers so plastic solidifies cleanly.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Min Layer Time", "Layers faster than this run at Max Fan Speed.", &mut f.fan_min_layer_time_s, 1.0, 1.0..=120.0, " s");
                                                                modified |= fs_drag(&mut cols[0], "Min Print Speed", "Lowest speed allowed when slowing down for cooling.", &mut f.slow_down_min_speed, 1.0, 5.0..=100.0, " mm/s");

                                                                modified |= fs_drag(&mut cols[1], "Max Layer Time", "Layers slower than this run at Min Fan Speed.", &mut f.fan_max_layer_time_s, 1.0, 5.0..=240.0, " s");
                                                                modified |= fs_toggle(&mut cols[1], &mut f.slow_down_for_layer_cooling, "Slow down for layer cooling", "Reduce speed on short layers to meet Min Layer Time.");
                                                            });
                                                        },
                                                    );

                                                    // Card 3: Auxiliary & Exhaust Fans
                                                    fs_card(
                                                        ui,
                                                        "AUXILIARY & CHAMBER EXHAUST FANS",
                                                        "Secondary cooling fans emitted on printers that support M106 P2 / M106 P3.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Auxiliary Part Fan (P2)", "Side blower fan speed for high-speed PLA/PETG cooling.", &mut f.aux_part_fan_pct, 5.0, 0.0..=100.0, "%");
                                                                modified |= fs_drag(&mut cols[1], "Exhaust / Filter Fan (P3)", "Chamber exhaust or BentoBox filtration fan speed.", &mut f.exhaust_fan_pct, 5.0, 0.0..=100.0, "%");
                                                            });
                                                        },
                                                    );
                                                }

                                                FilamentSettingsTab::Overrides => {
                                                    fs_card(
                                                        ui,
                                                        "PER-FILAMENT RETRACTION & Z-HOP OVERRIDES",
                                                        "Override the active printer's retraction, Z-hop and wipe settings specifically for this material (enabled by default for flexible TPU).",
                                                        &mut |ui| {
                                                            modified |= fs_toggle(
                                                                ui,
                                                                &mut f.override_retraction,
                                                                "Override printer retraction, Z-hop & wipe for this filament",
                                                                "When checked, the values below replace the printer profile's extruder retraction settings.",
                                                            );
                                                            ui.add_space(6.0);
                                                            if f.override_retraction {
                                                                ui.columns(2, |cols| {
                                                                    modified |= fs_drag(&mut cols[0], "Retraction Length", "Override retraction distance in mm.", &mut f.retraction_length_override, 0.1, 0.0..=10.0, " mm");
                                                                    modified |= fs_drag(&mut cols[0], "Retraction Speed", "Override retraction speed in mm/s.", &mut f.retraction_speed_override, 1.0, 5.0..=120.0, " mm/s");
                                                                    modified |= fs_drag(&mut cols[0], "Wipe Distance", "Override wipe-while-retracting distance.", &mut f.wipe_distance_override, 0.2, 0.0..=10.0, " mm");

                                                                    modified |= fs_drag(&mut cols[1], "Z-Hop Height", "Override Z-hop lift during travel.", &mut f.z_hop_override, 0.05, 0.0..=3.0, " mm");
                                                                    modified |= fs_drag(&mut cols[1], "Deretraction Speed", "Override prime/deretract speed in mm/s.", &mut f.deretraction_speed_override, 1.0, 5.0..=120.0, " mm/s");
                                                                });
                                                            } else {
                                                                ui.label(
                                                                    RichText::new("Using active printer defaults for retraction, Z-hop and wipe. Enable the toggle above to customize for flexible or oozing filaments.")
                                                                        .size(12.0)
                                                                        .color(tokens.text_muted),
                                                                );
                                                            }
                                                        },
                                                    );
                                                }

                                                FilamentSettingsTab::Multimaterial => {
                                                    fs_card(
                                                        ui,
                                                        "WIPE TOWER, RAMMING & TIP COOLING",
                                                        "Filament-specific parameters for single-extruder changers (AMS, MMU, CFS, ACE) and wipe towers.",
                                                        &mut |ui| {
                                                            ui.columns(2, |cols| {
                                                                modified |= fs_drag(&mut cols[0], "Minimal Purge Volume", "Minimum filament volume purged on the wipe tower when switching to this material.", &mut f.minimal_purge_on_wipe_tower, 1.0, 0.0..=200.0, " mm³");
                                                                modified |= fs_drag(&mut cols[0], "Ramming Volume", "Volume extruded during tip-shaping ramming before unloading.", &mut f.ramming_volume_mm3, 1.0, 0.0..=50.0, " mm³");

                                                                modified |= fs_usize(&mut cols[1], "Tip Cooling Moves", "Number of oscillatory cooling moves inside the heatbreak to form a clean filament tip.", &mut f.cooling_moves, 0..=10, " moves");
                                                            });
                                                        },
                                                    );
                                                }

                                                FilamentSettingsTab::Gcode => {
                                                    let hooks: [(&str, &str, bool); 2] = [
                                                        (
                                                            "Filament Start",
                                                            "Injected immediately after Machine Start G-code and firmware limits.",
                                                            !f.filament_start_gcode.trim().is_empty(),
                                                        ),
                                                        (
                                                            "Filament End",
                                                            "Injected immediately before Machine End G-code when finishing the print.",
                                                            !f.filament_end_gcode.trim().is_empty(),
                                                        ),
                                                    ];
                                                    let active_hook = self.filament_gcode_hook.min(1);

                                                    ui.horizontal(|ui| {
                                                        for (idx, (lbl, _desc, has_code)) in hooks.iter().enumerate() {
                                                            let sel = active_hook == idx;
                                                            let display = if *has_code {
                                                                format!("* {lbl}")
                                                            } else {
                                                                (*lbl).to_string()
                                                            };
                                                            let btn = egui::Button::new(
                                                                RichText::new(display).size(12.0).color(if sel {
                                                                    tokens.accent_text
                                                                } else {
                                                                    tokens.text_secondary
                                                                }),
                                                            )
                                                            .fill(if sel { tokens.accent } else { tokens.bg_card })
                                                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                            .corner_radius(CornerRadius::same(6));
                                                            if ui.add(btn).clicked() {
                                                                self.filament_gcode_hook = idx;
                                                            }
                                                        }
                                                    });
                                                    ui.add_space(10.0);

                                                    let active_idx = self.filament_gcode_hook.min(1);
                                                    let (hook_name, hook_desc, _) = hooks[active_idx];
                                                    let active_text = if active_idx == 0 {
                                                        &mut f.filament_start_gcode
                                                    } else {
                                                        &mut f.filament_end_gcode
                                                    };

                                                    Frame::new()
                                                        .fill(tokens.bg_card)
                                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                        .corner_radius(CornerRadius::same(8))
                                                        .inner_margin(Margin::symmetric(14, 12))
                                                        .show(ui, |ui| {
                                                            ui.vertical(|ui| {
                                                                ui.set_width(ui.available_width());
                                                                ui.horizontal(|ui| {
                                                                    ui.label(
                                                                        RichText::new(format!("{hook_name} G-code"))
                                                                            .size(13.0)
                                                                            .strong()
                                                                            .color(tokens.accent),
                                                                    );
                                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                                        if ui
                                                                            .small_button("Reset Filament G-code")
                                                                            .clicked()
                                                                        {
                                                                            reset_gcode = true;
                                                                        }
                                                                    });
                                                                });
                                                                ui.label(RichText::new(hook_desc).size(11.5).color(tokens.text_muted));
                                                                ui.add_space(8.0);
                                                                let resp = ui.add(
                                                                    egui::TextEdit::multiline(active_text)
                                                                        .font(egui::TextStyle::Monospace)
                                                                        .desired_rows(13)
                                                                        .desired_width(f32::INFINITY)
                                                                        .code_editor(),
                                                                );
                                                                modified |= resp.changed();
                                                                ui.add_space(10.0);

                                                                ui.label(
                                                                    RichText::new("INSERT PLACEHOLDER (click to append)")
                                                                        .size(10.5)
                                                                        .strong()
                                                                        .monospace()
                                                                        .color(tokens.text_muted),
                                                                );
                                                                ui.add_space(4.0);
                                                                ui.horizontal_wrapped(|ui| {
                                                                    for ph in [
                                                                        "[first_layer_temperature]",
                                                                        "[first_layer_bed_temperature]",
                                                                        "[nozzle_diameter]",
                                                                        "[bed_size_x]",
                                                                        "[bed_size_y]",
                                                                    ] {
                                                                        let chip = egui::Button::new(
                                                                            RichText::new(ph)
                                                                                .size(11.0)
                                                                                .monospace()
                                                                                .color(tokens.text_secondary),
                                                                        )
                                                                        .fill(tokens.bg_panel)
                                                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                                        .corner_radius(CornerRadius::same(5));
                                                                        if ui.add(chip).clicked() {
                                                                            if !active_text.is_empty()
                                                                                && !active_text.ends_with('\n')
                                                                                && !active_text.ends_with(' ')
                                                                            {
                                                                                active_text.push(' ');
                                                                            }
                                                                            active_text.push_str(ph);
                                                                            modified = true;
                                                                        }
                                                                    }
                                                                });
                                                            });
                                                        });
                                                }
                                            }
                                        });
                                });
                            });
                    });
                });

                let f_div = ui.allocate_exact_size(vec2(win_w, 1.0), egui::Sense::hover()).0;
                ui.painter().rect_filled(f_div, 0.0, tokens.border_subtle);

                // ── Bottom Action Footer ────────────────────────────────────
                Frame::new()
                    .fill(tokens.bg_header)
                    .corner_radius(CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 10,
                        se: 10,
                    })
                    .inner_margin(Margin::symmetric(18, 9))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 36.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Changes are saved automatically to ~/.config/ferrislicer/filaments_overrides.ini")
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let done_btn = egui::Button::new(
                                    RichText::new("Done")
                                        .size(12.5)
                                        .strong()
                                        .color(tokens.accent_text),
                                )
                                .fill(tokens.accent)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add_sized(vec2(88.0, 28.0), done_btn).clicked() {
                                    close_now = true;
                                }
                            });
                        });
                    });
            });

        if reset_gcode {
            let f = &mut self.filaments[self.active_filament];
            f.filament_start_gcode = "; Filament start G-code".to_string();
            f.filament_end_gcode = "; Filament end G-code".to_string();
            modified = true;
            self.status_message = "Reset Filament G-code to defaults".to_string();
        }
        if reset_filament {
            let (vendor, name) = {
                let f = &self.filaments[self.active_filament];
                (f.vendor.clone(), f.name.clone())
            };
            if let Some(def) = FilamentProfile::default_for(&vendor, &name) {
                let lbl = def.display_name();
                self.filaments[self.active_filament] = def;
                modified = true;
                self.status_message = format!("Reset material '{lbl}' to factory defaults");
            }
        }
        if let Some(new_name) = create_copy_name {
            let mut copy = self.filaments[self.active_filament].clone();
            copy.name = new_name.clone();
            let v = copy.vendor.clone();
            if !self.filaments.iter().any(|fl| fl.vendor == v && fl.name == new_name) {
                let lbl = copy.display_name();
                self.filaments.push(copy);
                self.filaments.sort_by(|a, b| {
                    a.display_name()
                        .to_ascii_lowercase()
                        .cmp(&b.display_name().to_ascii_lowercase())
                });
                if let Some(idx) = self
                    .filaments
                    .iter()
                    .position(|fl| fl.vendor == v && fl.name == new_name)
                {
                    self.active_filament = idx;
                }
                self.persist_filament_overrides();
                self.persist_prefs();
                self.status_message = format!("Created material copy '{lbl}' (original kept intact)");
            } else {
                self.status_message = format!("A material named '{v} {new_name}' already exists");
            }
        }
        if delete_copy && self.filaments.len() > 1 {
            let removed = self.filaments.remove(self.active_filament);
            self.active_filament = self.active_filament.min(self.filaments.len() - 1);
            self.persist_filament_overrides();
            self.persist_prefs();
            self.current_plate_mut().slice_result = None;
            self.status_message = format!("Deleted custom material '{}'", removed.display_name());
        }
        if modified {
            self.persist_filament_overrides();
            self.current_plate_mut().slice_result = None;
        }
        if close_now || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.filament_copy_name = None;
            self.filament_settings_open = false;
        }
    }

    /// Confirmation modal shown when opening a new `.3mf` project while current project has unsaved changes.
    fn draw_unsaved_project_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        let Some(target_path) = self.pending_open_project.clone() else {
            return;
        };
        let target_name = target_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("project.3mf")
            .to_string();

        let mut action: Option<&'static str> = None;
        egui::Window::new("Unsaved Project Changes")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(460.0, 178.0))
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        paint_inline_icon(ui, 16.0, Icon::Layers, tokens.accent);
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Unsaved changes in current project")
                                .size(15.0)
                                .strong()
                                .color(tokens.text_primary),
                        );
                    });
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!(
                            "Opening '{target_name}' will start a new project and replace the current build plate. Do you want to save your current project first?"
                        ))
                        .size(12.5)
                        .color(tokens.text_secondary),
                    );
                    ui.add_space(18.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            RichText::new("Save & Open")
                                .size(12.5)
                                .strong()
                                .color(tokens.accent_text),
                        )
                        .fill(tokens.accent)
                        .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(vec2(112.0, 30.0), save_btn).clicked() {
                            action = Some("save");
                        }
                        ui.add_space(6.0);
                        let discard_btn = egui::Button::new(
                            RichText::new("Discard & Open")
                                .size(12.5)
                                .color(tokens.danger),
                        )
                        .fill(tokens.bg_card)
                        .stroke(Stroke::new(1.0_f32, tokens.danger))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(vec2(118.0, 30.0), discard_btn).clicked() {
                            action = Some("discard");
                        }
                        ui.add_space(6.0);
                        let cancel_btn = egui::Button::new(
                            RichText::new("Cancel")
                                .size(12.5)
                                .color(tokens.text_secondary),
                        )
                        .fill(tokens.bg_card)
                        .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(vec2(78.0, 30.0), cancel_btn).clicked() {
                            action = Some("cancel");
                        }
                    });
                });
            });

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            action = Some("cancel");
        }
        match action {
            Some("save") => {
                if self.save_project_dialog(false) {
                    self.pending_open_project = None;
                    self.open_project_3mf_now(&target_path);
                }
            }
            Some("discard") => {
                self.pending_open_project = None;
                self.open_project_3mf_now(&target_path);
            }
            Some("cancel") => {
                self.pending_open_project = None;
            }
            _ => {}
        }
    }

    fn ensure_sample_thumbs(&mut self, ctx: &egui::Context) {
        let is_dark = self.ui_theme.is_dark();
        if self.sample_thumbs.len() == 6 && self.sample_thumbs_dark == Some(is_dark) {
            return;
        }
        let (base_rgb, bg_rgb, grid_rgb) = if is_dark {
            ([176, 186, 202], [28, 33, 43], [40, 47, 60])
        } else {
            ([112, 126, 148], [228, 234, 244], [210, 218, 230])
        };

        let meshes = [
            make_benchmark_boat(),
            make_calibration_cube(20.0),
            make_temp_tower(5),
            make_retraction_tower(30.0),
            make_flow_chips(9),
            make_overhang_test(),
        ];

        self.sample_thumbs.clear();
        for (idx, mesh) in meshes.iter().enumerate() {
            let img = render_mesh_thumbnail(mesh, 220, 132, base_rgb, bg_rgb, grid_rgb);
            let tex = ctx.load_texture(
                format!("sample_thumb_{idx}"),
                img,
                egui::TextureOptions::LINEAR,
            );
            self.sample_thumbs.push(tex);
        }
        self.sample_thumbs_dark = Some(is_dark);
    }

    fn draw_start_screen(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        self.ensure_sample_thumbs(ctx);

        let (nav_bg, nav_active, nav_fg, nav_muted, nav_disabled) = match self.ui_theme {
            UiTheme::ForgeDark => (
                Color32::from_rgb(132, 54, 24),
                Color32::from_rgb(174, 74, 34),
                Color32::from_rgb(255, 248, 244),
                Color32::from_rgb(242, 198, 174),
                Color32::from_rgba_unmultiplied(248, 224, 210, 95),
            ),
            UiTheme::SolidDark => (
                Color32::from_rgb(24, 76, 120),
                Color32::from_rgb(38, 102, 156),
                Color32::from_rgb(242, 246, 252),
                Color32::from_rgb(174, 204, 232),
                Color32::from_rgba_unmultiplied(220, 234, 248, 95),
            ),
            UiTheme::SolidLight => (
                Color32::from_rgb(35, 92, 142),
                Color32::from_rgb(52, 114, 168),
                Color32::from_rgb(242, 246, 252),
                Color32::from_rgb(174, 204, 232),
                Color32::from_rgba_unmultiplied(220, 234, 248, 95),
            ),
        };
        let nav_hover = Color32::from_rgba_unmultiplied(255, 255, 255, 24);
        let nav_divider = Color32::from_rgba_unmultiplied(255, 255, 255, 36);

        let active_plate_title = self.plates[self.active_plate].title.clone();
        let has_objects = !self.plates[self.active_plate].objects.is_empty();
        let printer_count = self.printers.len();
        let filament_count = self.filaments.len();

        let mut action: Option<&str> = None;
        let mut open_recent: Option<PathBuf> = None;
        let mut load_sample: Option<&str> = None;
        let mut clear_recent = false;

        // LEFT SOLIDCRAFT COBALT-BLUE SIDEBAR
        egui::SidePanel::left("start_screen_nav")
            .resizable(false)
            .exact_width(214.0)
            .frame(Frame::new().fill(nav_bg).inner_margin(Margin::symmetric(10, 14)))
            .show(ctx, |ui| {
                // Back to active plate + Esc badge
                if start_nav_row(
                    ui,
                    &format!("‹  Back to {active_plate_title}"),
                    Some("Esc"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("back");
                }

                ui.add_space(10.0);
                // Active "Start" item
                let _ = start_nav_row(
                    ui,
                    "Start",
                    None,
                    true,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                );
                ui.add_space(4.0);

                if start_nav_row(
                    ui,
                    "New plate",
                    Some("Ctrl+N"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("new_plate");
                }
                if start_nav_row(
                    ui,
                    "Import model...",
                    Some("Ctrl+O"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("import");
                }
                if start_nav_row(
                    ui,
                    "Calibration suite",
                    None,
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("calibration");
                }

                ui.add_space(8.0);
                let (sep_r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(sep_r, 0.0, nav_divider);
                ui.add_space(8.0);

                if start_nav_row(
                    ui,
                    "Export G-code",
                    Some("Ctrl+G"),
                    false,
                    has_objects,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("export");
                }
                if start_nav_row(
                    ui,
                    "Printer database",
                    Some(&format!("{printer_count}")),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("db_printers");
                }
                if start_nav_row(
                    ui,
                    "Material database",
                    Some(&format!("{filament_count}")),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("db_filaments");
                }

                ui.add_space(8.0);
                let (sep_r2, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(sep_r2, 0.0, nav_divider);
                ui.add_space(8.0);

                if start_nav_row(
                    ui,
                    "Toggle theme",
                    Some("T"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("theme");
                }
                if start_nav_row(
                    ui,
                    "Keyboard shortcuts",
                    Some("?"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("shortcuts");
                }
                if start_nav_row(
                    ui,
                    "About FerriSlicer",
                    Some("0.0.1"),
                    false,
                    true,
                    nav_active,
                    nav_hover,
                    nav_fg,
                    nav_muted,
                    nav_disabled,
                ) {
                    action = Some("about");
                }
            });

        // MAIN RIGHT CONTENT CANVAS
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(tokens.bg_app)
                    .inner_margin(Margin::symmetric(34, 24)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    // Header
                    ui.label(
                        RichText::new("Start")
                            .size(27.5)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(
                            "Prepare a build plate, open a recent 3D model, or run a calibration print.",
                        )
                        .size(14.0)
                        .color(tokens.text_muted),
                    );

                    ui.add_space(20.0);

                    // NEW ACTION CARDS (4 equal-width cards like SolidCraft)
                    ui.label(
                        RichText::new("New")
                            .size(14.5)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.add_space(8.0);

                    ui.columns(4, |cols| {
                        if start_action_card(
                            &mut cols[0],
                            Icon::Layers,
                            "New build plate",
                            "Empty plate  •  opens in Prepare",
                            true,
                            tokens,
                        ) {
                            action = Some("new_plate_or_open");
                        }
                        if start_action_card(
                            &mut cols[1],
                            Icon::Import,
                            "Import 3D model...",
                            "STL, 3MF or OBJ (Ctrl+O)",
                            false,
                            tokens,
                        ) {
                            action = Some("import");
                        }
                        if start_action_card(
                            &mut cols[2],
                            Icon::Thermometer,
                            "Calibration suite",
                            "Temp, Flow, PA & Retraction",
                            false,
                            tokens,
                        ) {
                            action = Some("calibration");
                        }
                        if start_action_card(
                            &mut cols[3],
                            Icon::Cube,
                            "Benchmark Boat",
                            "Classic tugboat test print",
                            false,
                            tokens,
                        ) {
                            load_sample = Some("boat");
                        }
                    });

                    ui.add_space(22.0);

                    // RECENT FILES SECTION
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Recent")
                                .size(14.5)
                                .strong()
                                .color(tokens.text_primary),
                        );
                        if !self.recent_files.is_empty() {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Clear history").clicked() {
                                    clear_recent = true;
                                }
                            });
                        }
                    });
                    ui.add_space(8.0);

                    if self.recent_files.is_empty() {
                        // Clean empty-history prompt inviting the user to import or pick a calibration/boat sample
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(18, 16))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    paint_inline_icon(ui, 18.0, Icon::Import, tokens.accent);
                                    ui.add_space(6.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new("No recent 3D models yet")
                                                .size(14.0)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("Import an STL, 3MF, or OBJ file above to start your history—or pick a ready-to-slice benchmark boat or printer calibration test below.")
                                                .size(13.0)
                                                .color(tokens.text_muted),
                                        );
                                    });
                                });
                            });
                    } else {
                        Frame::new()
                            .fill(tokens.bg_panel)
                            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                for (idx, entry) in self.recent_files.iter().enumerate() {
                                    let exists = entry.path.exists();
                                    let row_h = 34.0;
                                    let (row_rect, resp) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), row_h),
                                        egui::Sense::click(),
                                    );
                                    if resp.hovered() && exists {
                                        ui.painter().rect_filled(
                                            row_rect,
                                            CornerRadius::same(5),
                                            tokens.bg_hover,
                                        );
                                    }
                                    let painter = ui.painter();
                                    let cy = row_rect.center().y;
                                    let icon_rect = egui::Rect::from_center_size(
                                        egui::pos2(row_rect.left() + 18.0, cy),
                                        vec2(16.0, 16.0),
                                    );
                                    draw_icon(
                                        painter,
                                        icon_rect,
                                        Icon::Cube,
                                        if exists {
                                            tokens.accent
                                        } else {
                                            tokens.text_muted
                                        },
                                    );
                                    painter.text(
                                        egui::pos2(row_rect.left() + 38.0, cy),
                                        egui::Align2::LEFT_CENTER,
                                        &entry.name,
                                        FontId::proportional(13.5),
                                        if exists {
                                            tokens.text_primary
                                        } else {
                                            tokens.text_muted
                                        },
                                    );
                                    let short_path = if exists {
                                        shorten_home_path(&entry.path)
                                    } else {
                                        format!("missing  •  {}", shorten_home_path(&entry.path))
                                    };
                                    painter.text(
                                        egui::pos2(row_rect.left() + row_rect.width() * 0.34, cy),
                                        egui::Align2::LEFT_CENTER,
                                        short_path,
                                        FontId::monospace(12.0),
                                        tokens.text_muted,
                                    );
                                    painter.text(
                                        egui::pos2(row_rect.right() - 96.0, cy),
                                        egui::Align2::RIGHT_CENTER,
                                        &entry.date_label,
                                        FontId::proportional(12.5),
                                        tokens.text_muted,
                                    );
                                    let tag_color = match entry.format.as_str() {
                                        "3MF" => tokens.success,
                                        "OBJ" => tokens.warning,
                                        _ => tokens.accent,
                                    };
                                    painter.circle_filled(
                                        egui::pos2(row_rect.right() - 56.0, cy),
                                        3.0,
                                        tag_color,
                                    );
                                    painter.text(
                                        egui::pos2(row_rect.right() - 48.0, cy),
                                        egui::Align2::LEFT_CENTER,
                                        &entry.format,
                                        FontId::monospace(12.0),
                                        tokens.text_secondary,
                                    );
                                    if resp.clicked() && exists {
                                        open_recent = Some(entry.path.clone());
                                    }
                                    if idx + 1 < self.recent_files.len() {
                                        painter.line_segment(
                                            [
                                                egui::pos2(row_rect.left() + 8.0, row_rect.bottom()),
                                                egui::pos2(row_rect.right() - 8.0, row_rect.bottom()),
                                            ],
                                            Stroke::new(0.6_f32, tokens.border_subtle),
                                        );
                                    }
                                }
                            });
                    }

                    ui.add_space(22.0);

                    // SAMPLES & CALIBRATION PRINTS (6 visual 3D-rendered cards like SolidCraft)
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Samples & Calibration Prints")
                                .size(14.5)
                                .strong()
                                .color(tokens.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Click any model to open on the build plate")
                                .size(12.5)
                                .color(tokens.text_muted),
                        );
                    });
                    ui.add_space(8.0);

                    let samples: [(&str, &str, &str); 6] = [
                        ("boat", "Benchmark Boat", "60×31×48 mm  •  Tugboat test"),
                        ("cube", "Calibration Cube", "20×20×20 mm  •  XYZ accuracy"),
                        ("temp", "Temperature Tower", "230-190°C  •  Bridging & temp"),
                        ("retraction", "Retraction Tower", "0.0-2.0 mm  •  Stringing test"),
                        ("flow", "Flow Rate Chips", "9 chips  •  Extrusion flow"),
                        ("overhang", "Overhang Test", "35°-65°  •  Cooling & arches"),
                    ];

                    ui.columns(6, |cols| {
                        for (i, &(id, title, sub)) in samples.iter().enumerate() {
                            if let Some(tex) = self.sample_thumbs.get(i) {
                                if start_sample_card(&mut cols[i], tex, title, sub, tokens) {
                                    load_sample = Some(id);
                                }
                            }
                        }
                    });
                });
            });

        if clear_recent {
            self.recent_files.clear();
            save_recent_files(&self.recent_files);
            self.status_message = "Cleared recent file history".to_string();
        }
        if let Some(path) = open_recent {
            let is_3mf = path
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("3mf"));
            if is_3mf {
                self.request_open_project_3mf(path);
            } else {
                self.load_path_into_plate(&path);
                self.project_dirty = true;
            }
        }
        if let Some(sample_id) = load_sample {
            self.load_starter_sample(sample_id, false);
        }
        if let Some(act) = action {
            match act {
                "back" => self.show_start_screen = false,
                "new_plate_or_open" => {
                    if self.plates[self.active_plate].objects.is_empty() {
                        self.show_start_screen = false;
                        self.mode = WorkspaceMode::Prepare;
                    } else if self.plates.len() < 8 {
                        let n = self.plates.len() + 1;
                        self.plates.push(PlateDocument::new_empty(format!("Plate {n}")));
                        self.active_plate = self.plates.len() - 1;
                        self.show_start_screen = false;
                        self.mode = WorkspaceMode::Prepare;
                    } else {
                        self.show_start_screen = false;
                        self.mode = WorkspaceMode::Prepare;
                    }
                }
                "new_plate" => {
                    if self.plates.len() < 8 {
                        let n = self.plates.len() + 1;
                        self.plates.push(PlateDocument::new_empty(format!("Plate {n}")));
                        self.active_plate = self.plates.len() - 1;
                    }
                    self.show_start_screen = false;
                    self.mode = WorkspaceMode::Prepare;
                }
                "import" => self.import_mesh_dialog(),
                "calibration" => {
                    self.show_start_screen = false;
                    self.mode = WorkspaceMode::Calibration;
                }
                "export" => {
                    if has_objects {
                        self.export_gcode_dialog();
                    }
                }
                "db_printers" => {
                    self.open_settings_tab(AppSettingsTab::Printers);
                }
                "db_filaments" => {
                    self.open_settings_tab(AppSettingsTab::Materials);
                }
                "theme" => self.ui_theme = self.ui_theme.toggle(),
                "shortcuts" => self.shortcuts_open = true,
                "about" => self.about_open = true,
                _ => {}
            }
        }
    }

    fn open_settings_tab(&mut self, tab: AppSettingsTab) {
        self.app_settings_open = true;
        self.app_settings_tab = tab;
        self.db_modal = None;
        if matches!(tab, AppSettingsTab::Printers | AppSettingsTab::Materials) {
            self.db_search.clear();
            self.db_filter = "All".to_string();
            self.db_selected_printer = self.active_printer.min(self.printers.len().saturating_sub(1));
            self.db_selected_filament = self.active_filament.min(self.filaments.len().saturating_sub(1));
        }
    }

    fn draw_app_settings_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        const THIRD_PARTY: &[(&str, &str, &str, &str)] = &[
            ("egui", "0.31.1", "MIT OR Apache-2.0", "Immediate-mode GUI framework"),
            ("eframe", "0.31.1", "MIT OR Apache-2.0", "Cross-platform desktop application shell"),
            ("rayon", "1.10.0", "MIT OR Apache-2.0", "Work-stealing data-parallel slicing engine"),
            ("serde", "1.0.219", "MIT OR Apache-2.0", "Zero-copy profile serialization"),
            ("zip", "2.6.1", "MIT", "3MF project & OrcaSlicer preset archive I/O"),
            ("rfd", "0.15.3", "MIT", "Native OS file dialogs"),
            ("animateicons-egui", "0.1.0", "MIT", "Animated Lucide vector icons"),
        ];
        const SHORTCUTS: &[(&str, &[(&str, &str)])] = &[
            (
                "FILE & PROJECT",
                &[
                    ("Ctrl + Shift + O", "Open .3mf project"),
                    ("Ctrl + S", "Save .3mf project"),
                    ("Ctrl + Shift + S", "Save .3mf project as..."),
                    ("Ctrl + I / Ctrl + O", "Import 3D model (STL / 3MF / OBJ)"),
                    ("Ctrl + G / Ctrl + E", "Export G-code"),
                    ("Ctrl + N", "New build plate"),
                ],
            ),
            (
                "SLICING & WORKSPACE",
                &[
                    ("Ctrl + R", "Slice active plate"),
                    ("Ctrl + K", "Open Command Palette"),
                    ("Ctrl + ,", "Open FerriSlicer Settings"),
                    ("B / I", "Toggle left browser / right inspector"),
                    ("T", "Toggle UI theme"),
                    ("? / F1", "Open Shortcuts & Help"),
                    ("Esc", "Close active modal or Start screen"),
                ],
            ),
            (
                "VIEWPORT & EDITING",
                &[
                    ("Right-drag", "Orbit 3D camera"),
                    ("Middle-drag / Shift+Right", "Pan 3D camera"),
                    ("Scroll wheel", "Zoom in / out"),
                    ("Ctrl + Z / Ctrl + Y", "Undo / Redo"),
                    ("Delete", "Delete selected object"),
                ],
            ),
        ];

        let mut close_req = false;
        let mut prefs_changed = false;

        egui::Window::new("FerriSlicer Settings")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(940.0, 640.0))
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    paint_inline_icon(ui, 22.0, Icon::Logo, tokens.accent);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("FerriSlicer Settings")
                                .size(16.0)
                                .strong()
                                .color(tokens.text_primary),
                        );
                        ui.label(
                            RichText::new("Preferences, Printer & Material databases, external slicer import, shortcuts & about")
                                .size(12.0)
                                .color(tokens.text_muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                            close_req = true;
                        }
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                ui.horizontal_top(|ui| {
                    // Left navigation sidebar
                    ui.vertical(|ui| {
                        ui.set_width(196.0);
                        for tab in AppSettingsTab::ALL {
                            let active = self.app_settings_tab == tab;
                            let count_badge = match tab {
                                AppSettingsTab::Printers => Some(self.printers.len()),
                                AppSettingsTab::Materials => Some(self.filaments.len()),
                                _ => None,
                            };
                            let resp = Frame::new()
                                .fill(if active { tokens.accent_soft } else { Color32::TRANSPARENT })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if active { tokens.accent } else { Color32::TRANSPARENT },
                                ))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(174.0);
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(tab.label())
                                                    .size(12.8)
                                                    .strong()
                                                    .color(if active {
                                                        tokens.accent
                                                    } else {
                                                        tokens.text_secondary
                                                    }),
                                            )
                                            .selectable(false),
                                        );
                                        if let Some(cnt) = count_badge {
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                Frame::new()
                                                    .fill(if active {
                                                        tokens.accent.gamma_multiply(0.22)
                                                    } else {
                                                        tokens.bg_card
                                                    })
                                                    .corner_radius(CornerRadius::same(4))
                                                    .inner_margin(Margin::symmetric(5, 1))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(cnt.to_string())
                                                                .size(11.0)
                                                                .monospace()
                                                                .color(if active {
                                                                    tokens.accent
                                                                } else {
                                                                    tokens.text_muted
                                                                }),
                                                        );
                                                    });
                                            });
                                        }
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());
                            if resp.clicked() {
                                if self.app_settings_tab != tab
                                    && matches!(tab, AppSettingsTab::Printers | AppSettingsTab::Materials)
                                {
                                    self.db_search.clear();
                                    self.db_filter = "All".to_string();
                                    self.db_selected_printer =
                                        self.active_printer.min(self.printers.len().saturating_sub(1));
                                    self.db_selected_filament =
                                        self.active_filament.min(self.filaments.len().saturating_sub(1));
                                }
                                self.app_settings_tab = tab;
                            }
                            ui.add_space(4.0);
                        }
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(10.0);

                    // Right content area
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        match self.app_settings_tab {
                            AppSettingsTab::Printers => {
                                if self.draw_settings_printers_db(ui, tokens) {
                                    close_req = true;
                                }
                            }
                            AppSettingsTab::Materials => {
                                if self.draw_settings_materials_db(ui, tokens) {
                                    close_req = true;
                                }
                            }
                            _ => {
                        ScrollArea::vertical().max_height(540.0).show(ui, |ui| {
                            match self.app_settings_tab {
                                AppSettingsTab::Printers | AppSettingsTab::Materials => {}
                                AppSettingsTab::General => {
                                    sub_heading(ui, "APPEARANCE", tokens);
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new("UI Theme")
                                            .size(12.8)
                                            .color(tokens.text_secondary),
                                    );
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for (theme_opt, label, swatch) in [
                                            (UiTheme::ForgeDark, "Forge Dark", Color32::from_rgb(232, 106, 51)),
                                            (UiTheme::SolidDark, "Solid Dark", Color32::from_rgb(68, 138, 255)),
                                            (UiTheme::SolidLight, "Drafting Light", Color32::from_rgb(235, 238, 244)),
                                        ] {
                                            let selected = self.ui_theme == theme_opt;
                                            let resp = Frame::new()
                                                .fill(if selected { tokens.accent_soft } else { tokens.bg_card })
                                                .stroke(Stroke::new(
                                                    if selected { 1.4_f32 } else { 1.0_f32 },
                                                    if selected { swatch } else { tokens.border_subtle },
                                                ))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                                                        ui.painter().circle_filled(dot.center(), 4.5, swatch);
                                                        ui.label(
                                                            RichText::new(label)
                                                                .size(12.5)
                                                                .color(if selected { tokens.text_primary } else { tokens.text_secondary }),
                                                        );
                                                    });
                                                })
                                                .response
                                                .interact(egui::Sense::click());
                                            if resp.clicked() {
                                                self.ui_theme = theme_opt;
                                                prefs_changed = true;
                                            }
                                        }
                                    });

                                    ui.add_space(10.0);
                                    prefs_changed |= param_enum(
                                        ui,
                                        "Viewport theme",
                                        "app_vptheme_cb",
                                        &mut self.vp.viewport_theme,
                                        &crate::theme::ViewportTheme::ALL,
                                        |v| v.label(),
                                        tokens,
                                    );

                                    ui.add_space(12.0);
                                    sub_heading(ui, "WINDOW & STARTUP", tokens);
                                    ui.add_space(4.0);
                                    if ui
                                        .checkbox(&mut self.start_maximized, "Start FerriSlicer maximized (fullscreen window)")
                                        .changed()
                                    {
                                        prefs_changed = true;
                                    }
                                    if ui
                                        .checkbox(&mut self.show_start_on_launch, "Show Start screen on launch")
                                        .changed()
                                    {
                                        prefs_changed = true;
                                    }

                                    ui.add_space(12.0);
                                    sub_heading(ui, "VIEWPORT DEFAULTS", tokens);
                                    ui.add_space(4.0);
                                    prefs_changed |= ui.checkbox(&mut self.vp.show_grid, "Show build plate grid").changed();
                                    prefs_changed |= ui.checkbox(&mut self.vp.show_rulers, "Show bed rulers & dimensions").changed();
                                    prefs_changed |= ui.checkbox(&mut self.vp.show_overhangs, "Highlight overhang surfaces").changed();
                                    prefs_changed |= ui.checkbox(&mut self.vp.show_build_cage, "Show 3D build volume cage").changed();

                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new("All preferences are saved automatically to ~/.config/ferrislicer/prefs.tsv")
                                            .size(11.5)
                                            .color(tokens.text_muted),
                                    );
                                }
                                AppSettingsTab::Import => {
                                    sub_heading(ui, "EXTERNAL SLICER CONFIG IMPORT", tokens);
                                    ui.add_space(6.0);
                                    Frame::new()
                                        .fill(tokens.bg_card)
                                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new("Import Configs from Other Slicers")
                                                        .size(13.5)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(
                                                        "Supports OrcaSlicer (.orca_printer, .orca_filament, .json), Bambu Studio (.bbsflmt, .json), and PrusaSlicer / SuperSlicer (.ini). Before applying, you can choose to create a new prefixed profile or selectively overwrite individual parameters on any existing profile.",
                                                    )
                                                    .size(12.2)
                                                    .color(tokens.text_secondary),
                                                );
                                                ui.add_space(10.0);
                                                if icon_pill_button(
                                                    ui,
                                                    Icon::Import,
                                                    "Import External Slicer Config...",
                                                    true,
                                                    tokens,
                                                ) {
                                                    self.import_orca_dialog();
                                                }
                                            });
                                        });

                                    ui.add_space(14.0);
                                    sub_heading(ui, "LOADED DATABASES & STORAGE", tokens);
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "Printers: {}   |   Filaments: {}   |   Process presets: {}",
                                            self.printers.len(),
                                            self.filaments.len(),
                                            self.processes.len()
                                        ))
                                        .size(12.5)
                                        .color(tokens.text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(
                                            "User overrides & custom copies are stored in ~/.config/ferrislicer/ (printers_overrides.ini, filaments_overrides.ini, processes_overrides.ini).",
                                        )
                                        .size(11.8)
                                        .color(tokens.text_muted),
                                    );
                                }
                                AppSettingsTab::Help => {
                                    for (group, rows) in SHORTCUTS {
                                        sub_heading(ui, group, tokens);
                                        ui.add_space(3.0);
                                        for (key, desc) in *rows {
                                            ui.horizontal(|ui| {
                                                Frame::new()
                                                    .fill(tokens.bg_input)
                                                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                                    .corner_radius(CornerRadius::same(4))
                                                    .inner_margin(Margin::symmetric(6, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(*key)
                                                                .size(11.8)
                                                                .monospace()
                                                                .strong()
                                                                .color(tokens.accent),
                                                        );
                                                    });
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new(*desc)
                                                        .size(12.5)
                                                        .color(tokens.text_secondary),
                                                );
                                            });
                                            ui.add_space(2.0);
                                        }
                                        ui.add_space(8.0);
                                    }
                                }
                                AppSettingsTab::About => {
                                    sub_heading(ui, "FERRISLICER v0.0.1", tokens);
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(
                                            "Fast, memory-safe 3D printing slicer written in 100% safe Rust (egui / eframe + rayon), modeled on OrcaSlicer's slicing physics, preset architecture, and desktop workflow.",
                                        )
                                        .size(12.6)
                                        .color(tokens.text_secondary),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(
                                            "Includes 3D volumetric toolpath preview, lookahead print-time estimation, organic Tree & Normal supports, native .3mf project save/open, OrcaSlicer preset import, ColPic/PNG/QIDI thumbnails, and stdio MCP server (ferrislicer-mcp).",
                                        )
                                        .size(12.2)
                                        .color(tokens.text_muted),
                                    );
                                    ui.add_space(12.0);
                                    sub_heading(ui, "OPEN-SOURCE LIBRARIES", tokens);
                                    ui.add_space(4.0);
                                    for (name, ver, lic, desc) in THIRD_PARTY {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("{name} {ver}"))
                                                    .size(12.2)
                                                    .strong()
                                                    .color(tokens.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!("({lic})"))
                                                    .size(11.5)
                                                    .color(tokens.accent),
                                            );
                                        });
                                        ui.label(
                                            RichText::new(*desc)
                                                .size(11.5)
                                                .color(tokens.text_muted),
                                        );
                                        ui.add_space(3.0);
                                    }
                                }
                            }
                        });
                            }
                        }
                    });
                });
            });

        if prefs_changed {
            self.persist_prefs();
        }
        if close_req {
            self.app_settings_open = false;
        }
    }

    fn db_metric_card(
        ui: &mut egui::Ui,
        label: &str,
        value: &str,
        sub: &str,
        tokens: &ThemeTokens,
    ) {
        Frame::new()
            .fill(tokens.bg_panel)
            .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(9, 7))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(label)
                            .size(10.5)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(value)
                            .size(13.0)
                            .strong()
                            .monospace()
                            .color(tokens.text_primary),
                    );
                    if !sub.is_empty() {
                        ui.label(
                            RichText::new(sub)
                                .size(11.0)
                                .color(tokens.text_secondary),
                        );
                    }
                });
            });
    }

    /// Returns true if the Settings modal should close (e.g., when jumping to Printer Settings editor).
    fn draw_settings_printers_db(&mut self, ui: &mut egui::Ui, tokens: &ThemeTokens) -> bool {
        let mut close_settings = false;
        let mut activate_idx: Option<usize> = None;
        let mut edit_idx: Option<usize> = None;
        let mut duplicate_idx: Option<usize> = None;
        let mut reset_idx: Option<usize> = None;
        let mut delete_idx: Option<usize> = None;
        let mut toggle_fav_key: Option<String> = None;
        let mut launch_import = false;

        // Top search + import action bar
        ui.horizontal(|ui| {
            paint_inline_icon(ui, 18.0, Icon::Search, tokens.accent);
            let search_w = (ui.available_width() - 160.0).max(200.0);
            ui.add_sized(
                vec2(search_w, 32.0),
                egui::TextEdit::singleline(&mut self.db_search)
                    .font(egui::FontId::proportional(13.5))
                    .margin(Margin::symmetric(10, 6))
                    .hint_text("Search vendor, model, CoreXY, Klipper, Marlin, 350..."),
            );
            if !self.db_search.is_empty()
                && ui
                    .add_sized(vec2(28.0, 32.0), egui::Button::new(RichText::new("X").size(13.0)))
                    .on_hover_text("Clear search")
                    .clicked()
            {
                self.db_search.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_pill_button(ui, Icon::Import, "Import...", false, tokens) {
                    launch_import = true;
                }
            });
        });

        ui.add_space(8.0);

        // Quick filter chips (All, Favorites, Custom, major brands)
        let filters = [
            "All",
            "Favorites",
            "Custom",
            "Artillery",
            "Bambu Lab",
            "Prusa",
            "Creality",
            "Voron",
            "QIDI",
            "Elegoo",
            "Anycubic",
            "Sovol",
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for f in filters {
                let active = self.db_filter == f;
                let btn = egui::Button::new(
                    RichText::new(f)
                        .size(13.0)
                        .strong()
                        .color(if active {
                            tokens.accent_text
                        } else {
                            tokens.text_secondary
                        }),
                )
                .fill(if active {
                    tokens.accent
                } else {
                    tokens.bg_card
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if active {
                        tokens.accent
                    } else {
                        tokens.border_subtle
                    },
                ))
                .min_size(vec2(0.0, 28.0))
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    self.db_filter = f.to_string();
                }
            }
        });

        ui.add_space(6.0);

        // Compute filtered + sorted list (favorites first, then active, then alphabetical)
        let q = self.db_search.trim().to_ascii_lowercase();
        let mut filtered: Vec<usize> = (0..self.printers.len())
            .filter(|&i| {
                let p = &self.printers[i];
                let key = profile_key(&p.vendor, &p.name);
                let is_fav = self.favorite_printers.contains(&key);
                let factory = self
                    .factory_printers
                    .iter()
                    .find(|d| d.vendor.eq_ignore_ascii_case(&p.vendor) && d.name.eq_ignore_ascii_case(&p.name));
                let is_custom_or_mod = factory.is_none_or(|d| p.differs_from(d));

                let pass_chip = match self.db_filter.as_str() {
                    "All" => true,
                    "Favorites" => is_fav,
                    "Custom" => is_custom_or_mod,
                    vendor => p.vendor.eq_ignore_ascii_case(vendor),
                };
                if !pass_chip {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {} {} {:.0}x{:.0}x{:.0}",
                    p.vendor,
                    p.name,
                    p.kinematics.label(),
                    p.gcode_flavor.label(),
                    p.build_volume.x,
                    p.build_volume.y,
                    p.build_volume.z
                )
                .to_ascii_lowercase();
                hay.contains(&q)
            })
            .collect();
        filtered.sort_by_key(|&i| {
            let p = &self.printers[i];
            let is_fav = self
                .favorite_printers
                .contains(&profile_key(&p.vendor, &p.name));
            (!is_fav, i != self.active_printer, i)
        });

        ui.label(
            RichText::new(format!(
                "Showing {} of {} printers  •  Click to inspect, double-click to activate",
                filtered.len(),
                self.printers.len()
            ))
            .size(11.5)
            .color(tokens.text_muted),
        );
        ui.add_space(6.0);

        if self.db_selected_printer >= self.printers.len() && !self.printers.is_empty() {
            self.db_selected_printer = 0;
        }

        // Master-Detail 2-column layout
        let total_w = (ui.available_width() - 4.0).max(520.0);
        let left_w = (total_w * 0.50).floor();
        let right_w = (total_w - left_w - 16.0).max(220.0).floor();

        ui.horizontal_top(|ui| {
            // Left: Master scrollable list
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.set_max_width(left_w);
                ScrollArea::vertical()
                    .id_salt("settings_printers_master_scroll")
                    .max_height(430.0)
                    .show(ui, |ui| {
                        if filtered.is_empty() {
                            Frame::new()
                                .fill(tokens.bg_card)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(16))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("No printers match the current filter.")
                                            .size(12.5)
                                            .color(tokens.text_muted),
                                    );
                                });
                        }
                        for i in &filtered {
                            let idx = *i;
                            let p = &self.printers[idx];
                            let key = profile_key(&p.vendor, &p.name);
                            let is_fav = self.favorite_printers.contains(&key);
                            let is_active = idx == self.active_printer;
                            let is_selected = idx == self.db_selected_printer;
                            let factory = self.factory_printers.iter().find(|d| {
                                d.vendor.eq_ignore_ascii_case(&p.vendor)
                                    && d.name.eq_ignore_ascii_case(&p.name)
                            });
                            let is_custom = factory.is_none();
                            let is_mod = factory.is_some_and(|d| p.differs_from(d));

                            let fill = if is_selected {
                                tokens.accent_soft
                            } else {
                                tokens.bg_card
                            };
                            let border = if is_selected {
                                tokens.accent
                            } else if is_active {
                                tokens.accent.gamma_multiply(0.55)
                            } else {
                                tokens.border_subtle
                            };

                            let card_resp = Frame::new()
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, border))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(9, 7))
                                .show(ui, |ui| {
                                    ui.set_width(left_w - 28.0);
                                    ui.set_max_width(left_w - 28.0);
                                    ui.horizontal(|ui| {
                                        let text_w = (left_w - 66.0).max(140.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(text_w);
                                            ui.set_max_width(text_w);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!("{} {}", p.vendor, p.name))
                                                        .size(12.8)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                            if is_active || is_custom || is_mod {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    if is_active {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("ACTIVE")
                                                                    .size(10.0)
                                                                    .strong()
                                                                    .monospace()
                                                                    .color(tokens.accent),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    }
                                                    if is_custom {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("CUSTOM")
                                                                    .size(10.0)
                                                                    .monospace()
                                                                    .color(tokens.success),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    } else if is_mod {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("MOD")
                                                                    .size(10.0)
                                                                    .monospace()
                                                                    .color(tokens.warning),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    }
                                                });
                                            }
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "{:.0}×{:.0}×{:.0} mm  •  {}  •  {}",
                                                        p.build_volume.x,
                                                        p.build_volume.y,
                                                        p.build_volume.z,
                                                        p.kinematics.label(),
                                                        p.gcode_flavor.label()
                                                    ))
                                                    .size(11.2)
                                                    .monospace()
                                                    .color(tokens.text_muted),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if star_toggle_button(
                                                ui,
                                                is_fav,
                                                if is_fav {
                                                    "Remove from favorites"
                                                } else {
                                                    "Add to favorites"
                                                },
                                                tokens,
                                            ) {
                                                toggle_fav_key = Some(key);
                                            }
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());

                            if card_resp.double_clicked() {
                                self.db_selected_printer = idx;
                                activate_idx = Some(idx);
                            } else if card_resp.clicked() {
                                self.db_selected_printer = idx;
                            }
                            ui.add_space(4.0);
                        }
                    });
            });

            ui.add_space(8.0);

            // Right: Detail Inspector panel
            ui.vertical(|ui| {
                ui.set_width(right_w);
                if let Some(p) = self.printers.get(self.db_selected_printer).cloned() {
                    let sel = self.db_selected_printer;
                    let key = profile_key(&p.vendor, &p.name);
                    let is_fav = self.favorite_printers.contains(&key);
                    let is_active = sel == self.active_printer;
                    let factory = self.factory_printers.iter().find(|d| {
                        d.vendor.eq_ignore_ascii_case(&p.vendor)
                            && d.name.eq_ignore_ascii_case(&p.name)
                    });
                    let is_custom = factory.is_none();
                    let is_mod = factory.is_some_and(|d| p.differs_from(d));

                    Frame::new()
                        .fill(tokens.bg_card)
                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_min_height(410.0);
                            ui.vertical(|ui| {
                                // Header
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&p.vendor)
                                                .size(11.0)
                                                .strong()
                                                .color(tokens.accent),
                                        );
                                        ui.label(
                                            RichText::new(&p.name)
                                                .size(15.5)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if star_toggle_button(
                                            ui,
                                            is_fav,
                                            if is_fav { "Remove favorite" } else { "Add favorite" },
                                            tokens,
                                        ) {
                                            toggle_fav_key = Some(key);
                                        }
                                    });
                                });

                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if is_active {
                                        ui.label(
                                            RichText::new("ACTIVE PRINTER")
                                                .size(10.5)
                                                .strong()
                                                .monospace()
                                                .color(tokens.accent),
                                        );
                                    }
                                    if p.enclosed {
                                        ui.label(
                                            RichText::new("ENCLOSED")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.success),
                                        );
                                    }
                                    if is_custom {
                                        ui.label(
                                            RichText::new("CUSTOM PROFILE")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.success),
                                        );
                                    } else if is_mod {
                                        ui.label(
                                            RichText::new("MODIFIED")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.warning),
                                        );
                                    }
                                });

                                ui.add_space(10.0);

                                // 2x2 Key Specs Grid
                                ui.columns(2, |cols| {
                                    Self::db_metric_card(
                                        &mut cols[0],
                                        "BUILD VOLUME",
                                        &format!(
                                            "{:.0}×{:.0}×{:.0} mm",
                                            p.build_volume.x, p.build_volume.y, p.build_volume.z
                                        ),
                                        &format!("Nozzle {:.2} mm ({})", p.nozzle_diameter, p.nozzle_type.label()),
                                        tokens,
                                    );
                                    Self::db_metric_card(
                                        &mut cols[1],
                                        "ARCHITECTURE",
                                        p.kinematics.label(),
                                        &format!("{}  •  {}", p.gcode_flavor.label(), p.extruder_type.label()),
                                        tokens,
                                    );
                                });
                                ui.add_space(6.0);
                                ui.columns(2, |cols| {
                                    Self::db_metric_card(
                                        &mut cols[0],
                                        "MOTION LIMITS",
                                        &format!("{:.0} mm/s", p.max_speed_mm_s),
                                        &format!("Accel {:.0} mm/s²  •  Jerk {:.0}", p.max_accel_mm_s2, p.max_jerk_xy),
                                        tokens,
                                    );
                                    Self::db_metric_card(
                                        &mut cols[1],
                                        "THERMAL & RETRACT",
                                        &format!("{:.0}°C / {:.0}°C", p.max_nozzle_temp, p.max_bed_temp),
                                        &format!("Retract {:.1} mm  •  Z-hop {:.2} mm", p.retraction_length, p.z_hop),
                                        tokens,
                                    );
                                });

                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Thumbnails: {}  •  Start G-code: {} lines",
                                        p.thumbnail_format.label(),
                                        p.machine_start_gcode.lines().count()
                                    ))
                                    .size(11.5)
                                    .color(tokens.text_muted),
                                );

                                ui.add_space(14.0);
                                ui.separator();
                                ui.add_space(10.0);

                                // Primary actions
                                ui.horizontal(|ui| {
                                    let act_btn = egui::Button::new(
                                        RichText::new(if is_active {
                                            "Currently Active"
                                        } else {
                                            "Set as Active Printer"
                                        })
                                        .size(12.6)
                                        .strong()
                                        .color(if is_active {
                                            tokens.text_muted
                                        } else {
                                            Color32::WHITE
                                        }),
                                    )
                                    .fill(if is_active {
                                        tokens.bg_panel
                                    } else {
                                        tokens.accent
                                    })
                                    .corner_radius(CornerRadius::same(6));
                                    if ui.add_enabled(!is_active, act_btn).clicked() {
                                        activate_idx = Some(sel);
                                    }
                                    if icon_pill_button(ui, Icon::Settings, "Edit Settings...", false, tokens) {
                                        edit_idx = Some(sel);
                                    }
                                });

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui.button(RichText::new("Duplicate").size(12.0)).clicked() {
                                        duplicate_idx = Some(sel);
                                    }
                                    if is_mod && ui.button(RichText::new("Reset to Default").size(12.0)).clicked() {
                                        reset_idx = Some(sel);
                                    }
                                    if is_custom && self.printers.len() > 1 {
                                        let del_btn = egui::Button::new(
                                            RichText::new("Delete Custom")
                                                .size(12.0)
                                                .color(tokens.danger),
                                        );
                                        if ui.add(del_btn).clicked() {
                                            delete_idx = Some(sel);
                                        }
                                    }
                                });
                            });
                        });
                }
            });
        });

        // Apply deferred actions
        if let Some(key) = toggle_fav_key {
            if !self.favorite_printers.remove(&key) {
                self.favorite_printers.insert(key);
            }
            self.persist_prefs();
        }
        if let Some(idx) = activate_idx {
            self.active_printer = idx;
            self.persist_prefs();
            self.current_plate_mut().slice_result = None;
            self.status_message = format!("Active printer: {}", self.printers[idx].display_name());
        }
        if let Some(idx) = edit_idx {
            self.active_printer = idx;
            self.persist_prefs();
            self.printer_settings_open = true;
            close_settings = true;
        }
        if let Some(idx) = duplicate_idx {
            let mut copy = self.printers[idx].clone();
            let base = copy.name.clone();
            let mut n = 1usize;
            loop {
                let candidate = if n == 1 {
                    format!("{base} (Copy)")
                } else {
                    format!("{base} (Copy {n})")
                };
                if !self
                    .printers
                    .iter()
                    .any(|x| x.vendor.eq_ignore_ascii_case(&copy.vendor) && x.name.eq_ignore_ascii_case(&candidate))
                {
                    copy.name = candidate;
                    break;
                }
                n += 1;
            }
            self.printers.push(copy);
            let new_idx = self.printers.len() - 1;
            self.db_selected_printer = new_idx;
            PrinterProfile::save_overrides(&self.printers);
            self.status_message = format!("Duplicated printer '{}'", self.printers[new_idx].display_name());
        }
        if let Some(idx) = reset_idx {
            let p = &self.printers[idx];
            if let Some(def) = self
                .factory_printers
                .iter()
                .find(|d| d.vendor.eq_ignore_ascii_case(&p.vendor) && d.name.eq_ignore_ascii_case(&p.name))
                .cloned()
            {
                self.printers[idx] = def;
                PrinterProfile::save_overrides(&self.printers);
                self.current_plate_mut().slice_result = None;
                self.status_message = format!("Reset printer '{}' to factory defaults", self.printers[idx].display_name());
            }
        }
        if let Some(idx) = delete_idx {
            if self.printers.len() > 1 {
                let removed = self.printers.remove(idx);
                if self.active_printer == idx {
                    self.active_printer = idx.min(self.printers.len() - 1);
                } else if self.active_printer > idx {
                    self.active_printer -= 1;
                }
                self.db_selected_printer = idx.min(self.printers.len() - 1);
                PrinterProfile::save_overrides(&self.printers);
                self.persist_prefs();
                self.status_message = format!("Deleted custom printer '{}'", removed.display_name());
            }
        }
        if launch_import {
            self.import_orca_dialog();
        }

        close_settings
    }

    /// Returns true if the Settings modal should close (e.g., when jumping to Filament Settings editor).
    fn draw_settings_materials_db(&mut self, ui: &mut egui::Ui, tokens: &ThemeTokens) -> bool {
        let mut close_settings = false;
        let mut activate_idx: Option<usize> = None;
        let mut edit_idx: Option<usize> = None;
        let mut duplicate_idx: Option<usize> = None;
        let mut reset_idx: Option<usize> = None;
        let mut delete_idx: Option<usize> = None;
        let mut toggle_fav_key: Option<String> = None;
        let mut launch_import = false;

        // Top search + import bar
        ui.horizontal(|ui| {
            paint_inline_icon(ui, 18.0, Icon::Search, tokens.accent);
            let search_w = (ui.available_width() - 160.0).max(200.0);
            ui.add_sized(
                vec2(search_w, 32.0),
                egui::TextEdit::singleline(&mut self.db_search)
                    .font(egui::FontId::proportional(13.5))
                    .margin(Margin::symmetric(10, 6))
                    .hint_text("Search brand, polymer, PLA, PETG, ASA, TPU, PA-CF..."),
            );
            if !self.db_search.is_empty()
                && ui
                    .add_sized(vec2(28.0, 32.0), egui::Button::new(RichText::new("X").size(13.0)))
                    .on_hover_text("Clear search")
                    .clicked()
            {
                self.db_search.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_pill_button(ui, Icon::Import, "Import...", false, tokens) {
                    launch_import = true;
                }
            });
        });

        ui.add_space(8.0);

        let filters = [
            "All",
            "Favorites",
            "Custom",
            "PLA",
            "PETG",
            "ABS",
            "ASA",
            "TPU",
            "PA-CF",
            "PC",
            "PVA",
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for f in filters {
                let active = self.db_filter == f;
                let btn = egui::Button::new(
                    RichText::new(f)
                        .size(13.0)
                        .strong()
                        .color(if active {
                            tokens.accent_text
                        } else {
                            tokens.text_secondary
                        }),
                )
                .fill(if active {
                    tokens.accent
                } else {
                    tokens.bg_card
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if active {
                        tokens.accent
                    } else {
                        tokens.border_subtle
                    },
                ))
                .min_size(vec2(0.0, 28.0))
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    self.db_filter = f.to_string();
                }
            }
        });

        ui.add_space(6.0);

        let q = self.db_search.trim().to_ascii_lowercase();
        let mut filtered: Vec<usize> = (0..self.filaments.len())
            .filter(|&i| {
                let f = &self.filaments[i];
                let key = profile_key(&f.vendor, &f.name);
                let is_fav = self.favorite_filaments.contains(&key);
                let factory = self
                    .factory_filaments
                    .iter()
                    .find(|d| d.vendor.eq_ignore_ascii_case(&f.vendor) && d.name.eq_ignore_ascii_case(&f.name));
                let is_custom_or_mod = factory.is_none_or(|d| f.differs_from(d));

                let pass_chip = match self.db_filter.as_str() {
                    "All" => true,
                    "Favorites" => is_fav,
                    "Custom" => is_custom_or_mod,
                    mat => f.material.to_ascii_uppercase().starts_with(mat),
                };
                if !pass_chip {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                let hay = format!("{} {} {}", f.vendor, f.name, f.material).to_ascii_lowercase();
                hay.contains(&q)
            })
            .collect();
        filtered.sort_by_key(|&i| {
            let f = &self.filaments[i];
            let is_fav = self
                .favorite_filaments
                .contains(&profile_key(&f.vendor, &f.name));
            (!is_fav, i != self.active_filament, i)
        });

        ui.label(
            RichText::new(format!(
                "Showing {} of {} materials  •  Click to inspect, double-click to activate",
                filtered.len(),
                self.filaments.len()
            ))
            .size(11.5)
            .color(tokens.text_muted),
        );
        ui.add_space(6.0);

        if self.db_selected_filament >= self.filaments.len() && !self.filaments.is_empty() {
            self.db_selected_filament = 0;
        }

        let total_w = (ui.available_width() - 4.0).max(520.0);
        let left_w = (total_w * 0.50).floor();
        let right_w = (total_w - left_w - 16.0).max(220.0).floor();

        ui.horizontal_top(|ui| {
            // Left: Master scrollable list
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.set_max_width(left_w);
                ScrollArea::vertical()
                    .id_salt("settings_materials_master_scroll")
                    .max_height(430.0)
                    .show(ui, |ui| {
                        if filtered.is_empty() {
                            Frame::new()
                                .fill(tokens.bg_card)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(16))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("No materials match the current filter.")
                                            .size(12.5)
                                            .color(tokens.text_muted),
                                    );
                                });
                        }
                        for i in &filtered {
                            let idx = *i;
                            let f = &self.filaments[idx];
                            let key = profile_key(&f.vendor, &f.name);
                            let is_fav = self.favorite_filaments.contains(&key);
                            let is_active = idx == self.active_filament;
                            let is_selected = idx == self.db_selected_filament;
                            let factory = self.factory_filaments.iter().find(|d| {
                                d.vendor.eq_ignore_ascii_case(&f.vendor)
                                    && d.name.eq_ignore_ascii_case(&f.name)
                            });
                            let is_custom = factory.is_none();
                            let is_mod = factory.is_some_and(|d| f.differs_from(d));
                            let sw = Color32::from_rgb(f.color[0], f.color[1], f.color[2]);

                            let fill = if is_selected {
                                tokens.accent_soft
                            } else {
                                tokens.bg_card
                            };
                            let border = if is_selected {
                                tokens.accent
                            } else if is_active {
                                tokens.accent.gamma_multiply(0.55)
                            } else {
                                tokens.border_subtle
                            };

                            let card_resp = Frame::new()
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, border))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(9, 7))
                                .show(ui, |ui| {
                                    ui.set_width(left_w - 28.0);
                                    ui.set_max_width(left_w - 28.0);
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(
                                            vec2(13.0, 13.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(r.center(), 5.5, sw);
                                        let text_w = (left_w - 86.0).max(120.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(text_w);
                                            ui.set_max_width(text_w);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(f.display_name())
                                                        .size(12.8)
                                                        .strong()
                                                        .color(tokens.text_primary),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                            if is_active || is_custom || is_mod {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.0;
                                                    if is_active {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("ACTIVE")
                                                                    .size(10.0)
                                                                    .strong()
                                                                    .monospace()
                                                                    .color(tokens.accent),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    }
                                                    if is_custom {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("CUSTOM")
                                                                    .size(10.0)
                                                                    .monospace()
                                                                    .color(tokens.success),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    } else if is_mod {
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new("MOD")
                                                                    .size(10.0)
                                                                    .monospace()
                                                                    .color(tokens.warning),
                                                            )
                                                            .selectable(false),
                                                        );
                                                    }
                                                });
                                            }
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "{}  •  {:.0}°C / {:.0}°C  •  {:.1} mm³/s",
                                                        f.material,
                                                        f.nozzle_temp,
                                                        f.bed_temp,
                                                        f.max_volumetric_speed
                                                    ))
                                                    .size(11.2)
                                                    .monospace()
                                                    .color(tokens.text_muted),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if star_toggle_button(
                                                ui,
                                                is_fav,
                                                if is_fav {
                                                    "Remove from favorites"
                                                } else {
                                                    "Add to favorites"
                                                },
                                                tokens,
                                            ) {
                                                toggle_fav_key = Some(key);
                                            }
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());

                            if card_resp.double_clicked() {
                                self.db_selected_filament = idx;
                                activate_idx = Some(idx);
                            } else if card_resp.clicked() {
                                self.db_selected_filament = idx;
                            }
                            ui.add_space(4.0);
                        }
                    });
            });

            ui.add_space(8.0);

            // Right: Detail Inspector panel
            ui.vertical(|ui| {
                ui.set_width(right_w);
                if let Some(f) = self.filaments.get(self.db_selected_filament).cloned() {
                    let sel = self.db_selected_filament;
                    let key = profile_key(&f.vendor, &f.name);
                    let is_fav = self.favorite_filaments.contains(&key);
                    let is_active = sel == self.active_filament;
                    let factory = self.factory_filaments.iter().find(|d| {
                        d.vendor.eq_ignore_ascii_case(&f.vendor)
                            && d.name.eq_ignore_ascii_case(&f.name)
                    });
                    let is_custom = factory.is_none();
                    let is_mod = factory.is_some_and(|d| f.differs_from(d));
                    let sw = Color32::from_rgb(f.color[0], f.color[1], f.color[2]);

                    Frame::new()
                        .fill(tokens.bg_card)
                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_min_height(410.0);
                            ui.vertical(|ui| {
                                // Header with swatch
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(
                                        vec2(26.0, 26.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(r.center(), 11.0, sw);
                                    ui.painter().circle_stroke(
                                        r.center(),
                                        11.0,
                                        Stroke::new(1.0_f32, tokens.border_strong),
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}  •  {}", f.vendor, f.material))
                                                .size(11.0)
                                                .strong()
                                                .color(tokens.accent),
                                        );
                                        ui.label(
                                            RichText::new(&f.name)
                                                .size(15.0)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if star_toggle_button(
                                            ui,
                                            is_fav,
                                            if is_fav { "Remove favorite" } else { "Add favorite" },
                                            tokens,
                                        ) {
                                            toggle_fav_key = Some(key);
                                        }
                                    });
                                });

                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if is_active {
                                        ui.label(
                                            RichText::new("ACTIVE MATERIAL")
                                                .size(10.5)
                                                .strong()
                                                .monospace()
                                                .color(tokens.accent),
                                        );
                                    }
                                    if f.needs_enclosure {
                                        ui.label(
                                            RichText::new("ENCLOSURE")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.warning),
                                        );
                                    }
                                    if f.abrasive {
                                        ui.label(
                                            RichText::new("ABRASIVE")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.danger),
                                        );
                                    }
                                    if is_custom {
                                        ui.label(
                                            RichText::new("CUSTOM PROFILE")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.success),
                                        );
                                    } else if is_mod {
                                        ui.label(
                                            RichText::new("MODIFIED")
                                                .size(10.5)
                                                .monospace()
                                                .color(tokens.warning),
                                        );
                                    }
                                });

                                ui.add_space(10.0);

                                // 2x2 Key Specs Grid
                                ui.columns(2, |cols| {
                                    Self::db_metric_card(
                                        &mut cols[0],
                                        "NOZZLE / BED TEMP",
                                        &format!("{:.0}°C / {:.0}°C", f.nozzle_temp, f.bed_temp),
                                        &format!("1st layer {:.0}°C / {:.0}°C", f.first_layer_nozzle_temp, f.first_layer_bed_temp),
                                        tokens,
                                    );
                                    Self::db_metric_card(
                                        &mut cols[1],
                                        "FLOW & VOLUMETRIC",
                                        &format!("{:.1} mm³/s", f.max_volumetric_speed),
                                        &format!("Flow {:.2}  •  PA {:.3}", f.flow_ratio, f.pressure_advance),
                                        tokens,
                                    );
                                });
                                ui.add_space(6.0);
                                ui.columns(2, |cols| {
                                    Self::db_metric_card(
                                        &mut cols[0],
                                        "COOLING",
                                        &format!("Fan {:.0}% - {:.0}%", f.min_fan_speed_pct, f.fan_percent),
                                        &format!("Off first {} layers  •  Min {:.0}s", f.no_cooling_first_layers, f.fan_min_layer_time_s),
                                        tokens,
                                    );
                                    Self::db_metric_card(
                                        &mut cols[1],
                                        "PHYSICAL & COST",
                                        &format!("${:.0}/kg", f.cost_per_kg),
                                        &format!("{:.2} g/cm³  •  {:.2} mm", f.density_g_cm3, f.diameter_mm),
                                        tokens,
                                    );
                                });

                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Softening: {:.0}°C  •  Shrinkage XY: {:.2}%",
                                        f.softening_temp, f.shrinkage_xy_pct
                                    ))
                                    .size(11.5)
                                    .color(tokens.text_muted),
                                );

                                ui.add_space(14.0);
                                ui.separator();
                                ui.add_space(10.0);

                                // Primary actions
                                ui.horizontal(|ui| {
                                    let act_btn = egui::Button::new(
                                        RichText::new(if is_active {
                                            "Currently Active"
                                        } else {
                                            "Set as Active Material"
                                        })
                                        .size(12.6)
                                        .strong()
                                        .color(if is_active {
                                            tokens.text_muted
                                        } else {
                                            Color32::WHITE
                                        }),
                                    )
                                    .fill(if is_active {
                                        tokens.bg_panel
                                    } else {
                                        tokens.accent
                                    })
                                    .corner_radius(CornerRadius::same(6));
                                    if ui.add_enabled(!is_active, act_btn).clicked() {
                                        activate_idx = Some(sel);
                                    }
                                    if icon_pill_button(ui, Icon::Settings, "Edit Settings...", false, tokens) {
                                        edit_idx = Some(sel);
                                    }
                                });

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui.button(RichText::new("Duplicate").size(12.0)).clicked() {
                                        duplicate_idx = Some(sel);
                                    }
                                    if is_mod && ui.button(RichText::new("Reset to Default").size(12.0)).clicked() {
                                        reset_idx = Some(sel);
                                    }
                                    if is_custom && self.filaments.len() > 1 {
                                        let del_btn = egui::Button::new(
                                            RichText::new("Delete Custom")
                                                .size(12.0)
                                                .color(tokens.danger),
                                        );
                                        if ui.add(del_btn).clicked() {
                                            delete_idx = Some(sel);
                                        }
                                    }
                                });
                            });
                        });
                }
            });
        });

        // Apply deferred actions
        if let Some(key) = toggle_fav_key {
            if !self.favorite_filaments.remove(&key) {
                self.favorite_filaments.insert(key);
            }
            self.persist_prefs();
        }
        if let Some(idx) = activate_idx {
            self.active_filament = idx;
            self.persist_prefs();
            let col = self.filaments[idx].color;
            let plate = self.current_plate_mut();
            for o in &mut plate.objects {
                o.color = col;
            }
            plate.slice_result = None;
            self.status_message = format!("Active material: {}", self.filaments[idx].display_name());
        }
        if let Some(idx) = edit_idx {
            self.active_filament = idx;
            self.persist_prefs();
            self.filament_settings_open = true;
            close_settings = true;
        }
        if let Some(idx) = duplicate_idx {
            let mut copy = self.filaments[idx].clone();
            let base = copy.name.clone();
            let mut n = 1usize;
            loop {
                let candidate = if n == 1 {
                    format!("{base} (Copy)")
                } else {
                    format!("{base} (Copy {n})")
                };
                if !self
                    .filaments
                    .iter()
                    .any(|x| x.vendor.eq_ignore_ascii_case(&copy.vendor) && x.name.eq_ignore_ascii_case(&candidate))
                {
                    copy.name = candidate;
                    break;
                }
                n += 1;
            }
            self.filaments.push(copy);
            let new_idx = self.filaments.len() - 1;
            self.db_selected_filament = new_idx;
            FilamentProfile::save_overrides(&self.filaments);
            self.status_message = format!("Duplicated material '{}'", self.filaments[new_idx].display_name());
        }
        if let Some(idx) = reset_idx {
            let f = &self.filaments[idx];
            if let Some(def) = self
                .factory_filaments
                .iter()
                .find(|d| d.vendor.eq_ignore_ascii_case(&f.vendor) && d.name.eq_ignore_ascii_case(&f.name))
                .cloned()
            {
                self.filaments[idx] = def;
                FilamentProfile::save_overrides(&self.filaments);
                self.current_plate_mut().slice_result = None;
                self.status_message = format!("Reset material '{}' to factory defaults", self.filaments[idx].display_name());
            }
        }
        if let Some(idx) = delete_idx {
            if self.filaments.len() > 1 {
                let removed = self.filaments.remove(idx);
                if self.active_filament == idx {
                    self.active_filament = idx.min(self.filaments.len() - 1);
                } else if self.active_filament > idx {
                    self.active_filament -= 1;
                }
                self.db_selected_filament = idx.min(self.filaments.len() - 1);
                FilamentProfile::save_overrides(&self.filaments);
                self.persist_prefs();
                self.status_message = format!("Deleted custom material '{}'", removed.display_name());
            }
        }
        if launch_import {
            self.import_orca_dialog();
        }

        close_settings
    }

    fn draw_import_review_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        if self.import_review_items.is_empty() {
            self.import_review_open = false;
            return;
        }
        if self.import_review_selected_idx >= self.import_review_items.len() {
            self.import_review_selected_idx = 0;
        }

        let mut close_req = false;
        let mut apply_req = false;

        let source_label = self.import_review_items[0].source.label();
        let source_prefix = self.import_review_items[0].source.prefix();

        egui::Window::new(format!("Import Config - {source_label}"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .fixed_size(egui::vec2(860.0, 620.0))
            .frame(
                Frame::window(&ctx.style())
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Header bar
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Review External Slicer Import")
                            .size(16.0)
                            .strong()
                            .color(tokens.text_primary),
                    );
                    ui.add_space(6.0);
                    Frame::new()
                        .fill(tokens.accent.gamma_multiply(0.18))
                        .stroke(Stroke::new(1.0_f32, tokens.accent.gamma_multiply(0.5)))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(source_label)
                                    .size(11.5)
                                    .strong()
                                    .color(tokens.accent),
                            );
                        });
                    ui.label(
                        RichText::new(&self.import_review_file)
                            .size(12.0)
                            .color(tokens.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(RichText::new("X").size(12.5).strong()).clicked() {
                            close_req = true;
                        }
                    });
                });
                ui.add_space(8.0);

                // Preset selector tabs (for bundles containing printer + filament + process)
                ui.horizontal_wrapped(|ui| {
                    for idx in 0..self.import_review_items.len() {
                        let active = idx == self.import_review_selected_idx;
                        let kind_lbl = self.import_review_items[idx].kind.label();
                        let raw_short = {
                            let r = &self.import_review_items[idx].raw_name;
                            if r.chars().count() > 28 {
                                format!("{}...", r.chars().take(25).collect::<String>())
                            } else {
                                r.clone()
                            }
                        };
                        let bg = if active {
                            tokens.accent.gamma_multiply(0.16)
                        } else {
                            tokens.bg_card
                        };
                        let border = if active {
                            tokens.accent
                        } else {
                            tokens.border_subtle
                        };
                        Frame::new()
                            .fill(bg)
                            .stroke(Stroke::new(1.0_f32, border))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.import_review_items[idx].include, "");
                                    let resp = ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("{kind_lbl}: {raw_short}"))
                                                .size(12.2)
                                                .strong()
                                                .color(if active {
                                                    tokens.text_primary
                                                } else {
                                                    tokens.text_secondary
                                                }),
                                        )
                                        .selectable(false)
                                        .sense(egui::Sense::click()),
                                    );
                                    if resp.clicked() {
                                        self.import_review_selected_idx = idx;
                                    }
                                });
                            });
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                // Active staged item details
                let sel_idx = self.import_review_selected_idx;
                let mut target_changed = false;
                let item_kind = self.import_review_items[sel_idx].kind;
                let item_included = self.import_review_items[sel_idx].include;

                if !item_included {
                    ui.label(
                        RichText::new("This preset is unchecked and will be skipped on import.")
                            .size(12.5)
                            .color(tokens.text_muted),
                    );
                } else {
                    // Mode selector: Create New vs Overwrite Existing
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Import Action:")
                                .size(12.8)
                                .strong()
                                .color(tokens.text_primary),
                        );
                        ui.add_space(6.0);
                        let is_new =
                            self.import_review_items[sel_idx].mode == ImportTargetMode::CreateNew;
                        if ui
                            .selectable_label(
                                is_new,
                                RichText::new(format!("Create New Profile ({source_prefix} ...)"))
                                    .size(12.5)
                                    .strong(),
                            )
                            .clicked()
                        {
                            self.import_review_items[sel_idx].mode = ImportTargetMode::CreateNew;
                        }
                        if ui
                            .selectable_label(
                                !is_new,
                                RichText::new("Overwrite Existing Profile (Select Parameters)")
                                    .size(12.5)
                                    .strong(),
                            )
                            .clicked()
                        {
                            self.import_review_items[sel_idx].mode =
                                ImportTargetMode::OverwriteExisting;
                            target_changed = true;
                        }
                    });

                    ui.add_space(8.0);

                    match self.import_review_items[sel_idx].mode {
                        ImportTargetMode::CreateNew => {
                            Frame::new()
                                .fill(tokens.bg_card)
                                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "A new {} profile will be added without modifying your existing profiles.",
                                                item_kind.label().to_lowercase()
                                            ))
                                            .size(12.4)
                                            .color(tokens.text_secondary),
                                        );
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("New profile name:")
                                                    .size(12.5)
                                                    .strong()
                                                    .color(tokens.text_primary),
                                            );
                                            ui.add(
                                                egui::TextEdit::singleline(
                                                    &mut self.import_review_items[sel_idx]
                                                        .suggested_new_name,
                                                )
                                                .desired_width(360.0),
                                            );
                                            if ui
                                                .button(format!("Use {source_prefix} prefix"))
                                                .clicked()
                                            {
                                                let raw = self.import_review_items[sel_idx]
                                                    .raw_name
                                                    .trim()
                                                    .to_string();
                                                self.import_review_items[sel_idx]
                                                    .suggested_new_name =
                                                    format!("{source_prefix} {raw}");
                                            }
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Imported parameters detected: {}  |  Source preset name: {}",
                                                self.import_review_items[sel_idx].explicit_keys.len(),
                                                self.import_review_items[sel_idx].raw_name
                                            ))
                                            .size(11.8)
                                            .color(tokens.text_muted),
                                        );
                                    });
                                });
                        }
                        ImportTargetMode::OverwriteExisting => {
                            // Target profile picker
                            Frame::new()
                                .fill(tokens.bg_card)
                                .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Target profile to update:")
                                                    .size(12.5)
                                                    .strong()
                                                    .color(tokens.text_primary),
                                            );
                                            let cur_target =
                                                self.import_review_items[sel_idx].target_idx;
                                            let selected_text = match item_kind {
                                                ImportKind::Printer => self
                                                    .printers
                                                    .get(cur_target)
                                                    .map(|p| {
                                                        let act = if cur_target == self.active_printer {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        format!("{} {}{}", p.vendor, p.name, act)
                                                    })
                                                    .unwrap_or_default(),
                                                ImportKind::Filament => self
                                                    .filaments
                                                    .get(cur_target)
                                                    .map(|f| {
                                                        let act = if cur_target == self.active_filament {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        format!("{} {}{}", f.vendor, f.name, act)
                                                    })
                                                    .unwrap_or_default(),
                                                ImportKind::Process => self
                                                    .processes
                                                    .get(cur_target)
                                                    .map(|p| {
                                                        let act = if cur_target == self.active_process {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        format!("{}{}", p.name, act)
                                                    })
                                                    .unwrap_or_default(),
                                            };

                                            egui::ComboBox::from_id_salt((
                                                "import_target_combo",
                                                sel_idx,
                                            ))
                                            .width(340.0)
                                            .selected_text(selected_text)
                                            .show_ui(ui, |ui| match item_kind {
                                                ImportKind::Printer => {
                                                    for (i, p) in self.printers.iter().enumerate() {
                                                        let act = if i == self.active_printer {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        let lbl =
                                                            format!("{} {}{}", p.vendor, p.name, act);
                                                        if ui
                                                            .selectable_value(
                                                                &mut self.import_review_items[sel_idx]
                                                                    .target_idx,
                                                                i,
                                                                lbl,
                                                            )
                                                            .changed()
                                                        {
                                                            target_changed = true;
                                                        }
                                                    }
                                                }
                                                ImportKind::Filament => {
                                                    for (i, f) in self.filaments.iter().enumerate() {
                                                        let act = if i == self.active_filament {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        let lbl =
                                                            format!("{} {}{}", f.vendor, f.name, act);
                                                        if ui
                                                            .selectable_value(
                                                                &mut self.import_review_items[sel_idx]
                                                                    .target_idx,
                                                                i,
                                                                lbl,
                                                            )
                                                            .changed()
                                                        {
                                                            target_changed = true;
                                                        }
                                                    }
                                                }
                                                ImportKind::Process => {
                                                    for (i, p) in self.processes.iter().enumerate() {
                                                        let act = if i == self.active_process {
                                                            " (Active)"
                                                        } else {
                                                            ""
                                                        };
                                                        let lbl = format!("{}{}", p.name, act);
                                                        if ui
                                                            .selectable_value(
                                                                &mut self.import_review_items[sel_idx]
                                                                    .target_idx,
                                                                i,
                                                                lbl,
                                                            )
                                                            .changed()
                                                        {
                                                            target_changed = true;
                                                        }
                                                    }
                                                }
                                            });
                                        });

                                        // Warning if target model name does not appear to match imported name
                                        let target_name_lower = match item_kind {
                                            ImportKind::Printer => self
                                                .printers
                                                .get(self.import_review_items[sel_idx].target_idx)
                                                .map(|p| format!("{} {}", p.vendor, p.name).to_ascii_lowercase())
                                                .unwrap_or_default(),
                                            ImportKind::Filament => self
                                                .filaments
                                                .get(self.import_review_items[sel_idx].target_idx)
                                                .map(|f| format!("{} {}", f.vendor, f.name).to_ascii_lowercase())
                                                .unwrap_or_default(),
                                            ImportKind::Process => self
                                                .processes
                                                .get(self.import_review_items[sel_idx].target_idx)
                                                .map(|p| p.name.to_ascii_lowercase())
                                                .unwrap_or_default(),
                                        };
                                        let raw_lower = self.import_review_items[sel_idx]
                                            .raw_name
                                            .to_ascii_lowercase();
                                        let seems_different = !target_name_lower.is_empty()
                                            && !raw_lower.contains(&target_name_lower)
                                            && !target_name_lower
                                                .split_whitespace()
                                                .any(|w| w.len() >= 4 && raw_lower.contains(w));
                                        if seems_different {
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(format!(
                                                    "WARNING: Imported preset '{}' may be a different model than the selected target. Review checked parameters carefully or switch to 'Create New Profile'.",
                                                    self.import_review_items[sel_idx].raw_name
                                                ))
                                                .size(11.8)
                                                .strong()
                                                .color(tokens.accent),
                                            );
                                        }
                                    });
                                });

                            if target_changed {
                                recompute_staged_diffs(
                                    &mut self.import_review_items[sel_idx],
                                    &self.printers,
                                    &self.filaments,
                                    &self.processes,
                                );
                            }

                            ui.add_space(8.0);

                            // Diff controls: count + Select All / None + Filter
                            let total_diffs = self.import_review_items[sel_idx].diffs.len();
                            let checked_diffs = self.import_review_items[sel_idx]
                                .diffs
                                .iter()
                                .filter(|d| d.selected)
                                .count();
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Parameter changes: {checked_diffs} of {total_diffs} selected"
                                    ))
                                    .size(12.4)
                                    .strong()
                                    .color(tokens.text_primary),
                                );
                                ui.add_space(8.0);
                                if ui.small_button("Select All").clicked() {
                                    for d in &mut self.import_review_items[sel_idx].diffs {
                                        d.selected = true;
                                    }
                                }
                                if ui.small_button("Select None").clicked() {
                                    for d in &mut self.import_review_items[sel_idx].diffs {
                                        d.selected = false;
                                    }
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.import_review_filter)
                                            .hint_text("Filter parameters...")
                                            .desired_width(180.0),
                                    );
                                });
                            });

                            ui.add_space(6.0);

                            // Scrollable parameter diff table with individual checkboxes
                            let filter_q = self.import_review_filter.trim().to_ascii_lowercase();
                            egui::ScrollArea::vertical()
                                .id_salt(("import_diff_scroll", sel_idx))
                                .max_height(310.0)
                                .show(ui, |ui| {
                                    if self.import_review_items[sel_idx].diffs.is_empty() {
                                        Frame::new()
                                            .fill(tokens.bg_card)
                                            .corner_radius(CornerRadius::same(6))
                                            .inner_margin(Margin::same(14))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new("No parameter differences detected against the selected profile.")
                                                        .size(12.5)
                                                        .color(tokens.text_muted),
                                                );
                                            });
                                    } else {
                                        for diff in &mut self.import_review_items[sel_idx].diffs {
                                            if !filter_q.is_empty()
                                                && !diff.label.to_ascii_lowercase().contains(&filter_q)
                                                && !diff.category.to_ascii_lowercase().contains(&filter_q)
                                            {
                                                continue;
                                            }
                                            Frame::new()
                                                .fill(if diff.selected {
                                                    tokens.bg_card
                                                } else {
                                                    tokens.bg_panel
                                                })
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    if diff.selected {
                                                        tokens.border_subtle
                                                    } else {
                                                        tokens.border_subtle.gamma_multiply(0.45)
                                                    },
                                                ))
                                                .corner_radius(CornerRadius::same(5))
                                                .inner_margin(Margin::symmetric(8, 5))
                                                .show(ui, |ui| {
                                                    ui.vertical(|ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.checkbox(&mut diff.selected, "");
                                                            ui.label(
                                                                RichText::new(format!("[{}]", diff.category))
                                                                    .size(11.0)
                                                                    .color(tokens.text_muted),
                                                            );
                                                            ui.label(
                                                                RichText::new(diff.label)
                                                                    .size(12.4)
                                                                    .strong()
                                                                    .color(if diff.selected {
                                                                        tokens.text_primary
                                                                    } else {
                                                                        tokens.text_muted
                                                                    }),
                                                            );
                                                            if !diff.is_multiline {
                                                                ui.with_layout(
                                                                    Layout::right_to_left(Align::Center),
                                                                    |ui| {
                                                                        ui.label(
                                                                            RichText::new(&diff.new_value)
                                                                                .size(12.2)
                                                                                .strong()
                                                                                .color(if diff.selected {
                                                                                    tokens.accent
                                                                                } else {
                                                                                    tokens.text_muted
                                                                                }),
                                                                        );
                                                                        ui.label(
                                                                            RichText::new("->")
                                                                                .size(12.0)
                                                                                .monospace()
                                                                                .color(tokens.text_muted),
                                                                        );
                                                                        ui.label(
                                                                            RichText::new(&diff.old_value)
                                                                                .size(12.0)
                                                                                .color(tokens.text_secondary),
                                                                        );
                                                                    },
                                                                );
                                                            } else {
                                                                let old_lines = diff.old_value.lines().count();
                                                                let new_lines = diff.new_value.lines().count();
                                                                ui.with_layout(
                                                                    Layout::right_to_left(Align::Center),
                                                                    |ui| {
                                                                        ui.label(
                                                                            RichText::new(format!(
                                                                                "{old_lines} lines -> {new_lines} lines"
                                                                            ))
                                                                            .size(11.8)
                                                                            .color(tokens.accent),
                                                                        );
                                                                    },
                                                                );
                                                            }
                                                        });
                                                        if diff.is_multiline {
                                                            ui.indent(&diff.key, |ui| {
                                                                egui::CollapsingHeader::new(
                                                                    RichText::new("Preview G-code changes")
                                                                        .size(11.5)
                                                                        .color(tokens.text_secondary),
                                                                )
                                                                .id_salt(("gcode_diff", sel_idx, &diff.key))
                                                                .show(ui, |ui| {
                                                                    ui.columns(2, |cols| {
                                                                        cols[0].label(
                                                                            RichText::new("Current")
                                                                                .size(11.2)
                                                                                .strong()
                                                                                .color(tokens.text_muted),
                                                                        );
                                                                        let mut old_s = diff.old_value.clone();
                                                                        cols[0].add(
                                                                            egui::TextEdit::multiline(&mut old_s)
                                                                                .font(egui::TextStyle::Monospace)
                                                                                .desired_rows(5)
                                                                                .interactive(false),
                                                                        );
                                                                        cols[1].label(
                                                                            RichText::new("Imported")
                                                                                .size(11.2)
                                                                                .strong()
                                                                                .color(tokens.accent),
                                                                        );
                                                                        let mut new_s = diff.new_value.clone();
                                                                        cols[1].add(
                                                                            egui::TextEdit::multiline(&mut new_s)
                                                                                .font(egui::TextStyle::Monospace)
                                                                                .desired_rows(5)
                                                                                .interactive(false),
                                                                        );
                                                                    });
                                                                });
                                                            });
                                                        }
                                                    });
                                                });
                                            ui.add_space(3.0);
                                        }
                                    }
                                });
                        }
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // Footer: summary + Cancel / Apply Import
                let included_count = self.import_review_items.iter().filter(|i| i.include).count();
                let new_count = self
                    .import_review_items
                    .iter()
                    .filter(|i| i.include && i.mode == ImportTargetMode::CreateNew)
                    .count();
                let upd_count = included_count.saturating_sub(new_count);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Ready to apply: {new_count} new profile(s), {upd_count} updated profile(s)"
                        ))
                        .size(12.2)
                        .color(tokens.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let apply_enabled = included_count > 0;
                        let apply_btn = egui::Button::new(
                            RichText::new("Apply Import")
                                .size(13.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(if apply_enabled {
                            tokens.accent
                        } else {
                            tokens.border_subtle
                        })
                        .corner_radius(CornerRadius::same(6));
                        if ui.add_enabled(apply_enabled, apply_btn).clicked() {
                            apply_req = true;
                        }
                        if ui
                            .button(RichText::new("Cancel").size(12.8))
                            .clicked()
                        {
                            close_req = true;
                        }
                    });
                });
            });

        if apply_req {
            let summary = apply_staged_imports(
                &self.import_review_items,
                &mut self.printers,
                &mut self.filaments,
                &mut self.processes,
            );
            if let Some(idx) = summary.last_printer_idx {
                self.active_printer = idx;
                PrinterProfile::save_overrides(&self.printers);
            }
            if let Some(idx) = summary.last_filament_idx {
                self.active_filament = idx;
                FilamentProfile::save_overrides(&self.filaments);
            }
            if let Some(idx) = summary.last_process_idx {
                self.active_process = idx;
                ProcessProfile::save_overrides(&self.processes);
            }
            self.persist_prefs();
            self.current_plate_mut().slice_result = None;
            self.status_message = format!(
                "Applied {} import: {} printer(s), {} filament(s), {} process(es)",
                source_label,
                summary.printers_imported,
                summary.filaments_imported,
                summary.processes_imported
            );
            self.import_review_open = false;
            self.import_review_items.clear();
        } else if close_req {
            self.import_review_open = false;
            self.import_review_items.clear();
        }
    }

    #[allow(dead_code)]
    fn draw_about_modal(&mut self, ctx: &egui::Context, tokens: &ThemeTokens) {
        const THIRD_PARTY: &[(&str, &str, &str, &str)] = &[
            ("egui", "0.31.1", "MIT OR Apache-2.0", "Immediate-mode GUI framework"),
            ("eframe", "0.31.1", "MIT OR Apache-2.0", "Cross-platform desktop application shell"),
            ("animateicons-egui", "0.1.1", "MIT", "Animated vector UI icons (animateicons-rs)"),
            ("Lucide Icons", "via animateicons", "ISC", "Vector iconography set"),
            ("rayon", "1.12.0", "MIT OR Apache-2.0", "Multi-threaded parallel slicing engine"),
            ("png", "0.18.1", "MIT OR Apache-2.0", "PNG encoding for G-code thumbnails & captures"),
            ("quick-xml", "0.42.0", "MIT", "XML parser for 3MF mesh models"),
            ("zip", "9.9.0", "MIT", "ZIP archive reader for 3MF packages"),
            ("rfd", "0.18.0", "MIT", "Native OS file open/save dialogs"),
            ("serde", "1.0.229", "MIT OR Apache-2.0", "Data serialization framework"),
            ("thiserror", "2.0.21", "MIT OR Apache-2.0", "Structured error definitions"),
            ("kurbo", "0.11.3", "Apache-2.0 OR MIT", "2D Bézier path & vector geometry"),
            ("winit", "0.30.13", "Apache-2.0", "Cross-platform window management"),
            ("glow", "0.16.0", "MIT OR Apache-2.0 OR Zlib", "OpenGL / GPU rendering bindings"),
            ("epaint / egui_glow", "0.31.1", "MIT OR Apache-2.0", "2D mesh tessellation & GPU painter"),
            ("flate2", "1.1.11", "MIT OR Apache-2.0", "DEFLATE stream decompression"),
        ];

        egui::Window::new("About FerriSlicer")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(560.0, 560.0))
            .frame(
                Frame::new()
                    .fill(tokens.bg_panel)
                    .stroke(Stroke::new(1.2_f32, tokens.accent))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Header with brand + icon close button
                ui.horizontal(|ui| {
                    paint_inline_icon(ui, 26.0, Icon::Logo, tokens.accent);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("FerriSlicer  v0.0.1")
                                .size(17.0)
                                .strong()
                                .color(tokens.text_primary),
                        );
                        ui.label(
                            RichText::new("Fast, Parallel 3D Printing Slicer")
                                .size(12.5)
                                .color(tokens.text_muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if window_chrome_button(ui, Icon::WinClose, "Close (Esc)", true, tokens) {
                            self.about_open = false;
                        }
                    });
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Multi-threaded 3D slicer with hybrid GPU + pixel-exact Z-buffer preview, organic Tree & Normal supports, 114 printer profiles, 155 filaments, and native Klipper / Bambu / Marlin G-code export with embedded thumbnails.",
                    )
                    .size(12.7)
                    .color(tokens.text_secondary),
                );

                ui.add_space(10.0);

                // Dark Theme Selector card (Solid Dark vs Forge Dark #e86a33)
                Frame::new()
                    .fill(tokens.bg_card)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("DARK THEME")
                                    .size(12.0)
                                    .strong()
                                    .monospace()
                                    .color(tokens.accent),
                            );
                            ui.add_space(8.0);
                            for (theme_opt, label, swatch) in [
                                (
                                    UiTheme::SolidDark,
                                    "Solid Dark (Cobalt)",
                                    Color32::from_rgb(68, 138, 255),
                                ),
                                (
                                    UiTheme::ForgeDark,
                                    "Forge Dark",
                                    Color32::from_rgb(232, 106, 51),
                                ),
                            ] {
                                let selected = self.ui_theme == theme_opt;
                                let btn = Frame::new()
                                    .fill(if selected { tokens.accent_soft } else { tokens.bg_input })
                                    .stroke(Stroke::new(
                                        if selected { 1.4_f32 } else { 1.0_f32 },
                                        if selected { swatch } else { tokens.border_subtle },
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (dot_rect, _) = ui.allocate_exact_size(
                                                vec2(10.0, 10.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().circle_filled(
                                                dot_rect.center(),
                                                4.5,
                                                swatch,
                                            );
                                            ui.label(
                                                RichText::new(label)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(if selected {
                                                        tokens.text_primary
                                                    } else {
                                                        tokens.text_secondary
                                                    }),
                                            );
                                        });
                                    });
                                let resp = ui.interact(
                                    btn.response.rect,
                                    ui.id().with(("about_theme", label)),
                                    egui::Sense::click(),
                                );
                                if resp.clicked() {
                                    self.ui_theme = theme_opt;
                                    self.status_message =
                                        format!("Theme switched to {}", theme_opt.label());
                                }
                            }
                        });
                    });

                ui.add_space(8.0);

                // Application License card
                Frame::new()
                    .fill(tokens.bg_card)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("LICENSE")
                                    .size(12.0)
                                    .strong()
                                    .monospace()
                                    .color(tokens.text_muted),
                            );
                            ui.add_space(6.0);
                            Frame::new()
                                .fill(tokens.accent_soft)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("MIT License")
                                            .size(12.0)
                                            .strong()
                                            .monospace()
                                            .color(tokens.accent),
                                    );
                                });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new("© 2026 FerriSlicer Contributors")
                                        .size(12.0)
                                        .color(tokens.text_muted),
                                );
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Released under the MIT License (see LICENSE). Free to use, copy, modify, merge, publish, and distribute with attribution, provided \"as is\" without warranty.",
                            )
                            .size(12.0)
                            .color(tokens.text_secondary),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Repository:")
                                    .size(12.0)
                                    .color(tokens.text_muted),
                            );
                            ui.hyperlink_to(
                                RichText::new("github.com/FerriTools/FerriSlicer")
                                    .size(12.0)
                                    .color(tokens.accent),
                                "https://github.com/FerriTools/FerriSlicer",
                            );
                        });
                    });

                ui.add_space(10.0);

                // Third-Party Dependencies & Licenses header
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("OPEN-SOURCE COMPONENTS & LICENSES")
                            .size(12.0)
                            .strong()
                            .monospace()
                            .color(tokens.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} components", THIRD_PARTY.len()))
                                .size(11.5)
                                .monospace()
                                .color(tokens.text_muted),
                        );
                    });
                });
                ui.add_space(4.0);

                Frame::new()
                    .fill(tokens.bg_card)
                    .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .id_salt("about_licenses_scroll")
                            .auto_shrink([false, false])
                            .max_height(245.0)
                            .show(ui, |ui| {
                                for (idx, (name, ver, lic, desc)) in
                                    THIRD_PARTY.iter().enumerate()
                                {
                                    if idx > 0 {
                                        ui.separator();
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(*name)
                                                .size(13.0)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(*ver)
                                                .size(11.5)
                                                .monospace()
                                                .color(tokens.text_muted),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                Frame::new()
                                                    .fill(tokens.bg_input)
                                                    .stroke(Stroke::new(
                                                        1.0_f32,
                                                        tokens.border_subtle,
                                                    ))
                                                    .corner_radius(CornerRadius::same(4))
                                                    .inner_margin(Margin::symmetric(6, 1))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(*lic)
                                                                .size(11.3)
                                                                .monospace()
                                                                .color(tokens.text_secondary),
                                                        );
                                                    });
                                            },
                                        );
                                    });
                                    ui.label(
                                        RichText::new(*desc)
                                            .size(11.7)
                                            .color(tokens.text_muted),
                                    );
                                }
                            });
                    });
            });
    }
}

#[allow(clippy::too_many_arguments)]
fn start_nav_row(
    ui: &mut Ui,
    label: &str,
    hint: Option<&str>,
    active: bool,
    enabled: bool,
    active_bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    muted: Color32,
    disabled_fg: Color32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), 30.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, CornerRadius::same(5), active_bg);
    } else if enabled && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(5), hover_bg);
    }
    let text_col = if !enabled { disabled_fg } else { fg };
    painter.text(
        egui::pos2(rect.left() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        text_col,
    );
    if let Some(h) = hint {
        let hint_col = if !enabled { disabled_fg } else { muted };
        if h == "Esc" {
            let badge = egui::Rect::from_center_size(
                egui::pos2(rect.right() - 22.0, rect.center().y),
                vec2(28.0, 18.0),
            );
            painter.rect_stroke(
                badge,
                CornerRadius::same(4),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 75)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                h,
                FontId::monospace(11.0),
                fg,
            );
        } else {
            painter.text(
                egui::pos2(rect.right() - 10.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                h,
                FontId::monospace(11.5),
                hint_col,
            );
        }
    }
    enabled && resp.clicked()
}

fn start_action_card(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    subtitle: &str,
    primary: bool,
    tokens: &ThemeTokens,
) -> bool {
    let desired = vec2(ui.available_width(), 68.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    let hovered = resp.hovered();
    let bg = if primary {
        if hovered {
            Color32::from_rgba_unmultiplied(
                tokens.accent.r(),
                tokens.accent.g(),
                tokens.accent.b(),
                48,
            )
        } else {
            tokens.accent_soft
        }
    } else if hovered {
        tokens.bg_hover
    } else {
        tokens.bg_panel
    };
    let border = if primary || hovered {
        tokens.accent
    } else {
        tokens.border_subtle
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.2_f32, border),
        egui::StrokeKind::Inside,
    );

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        vec2(22.0, 22.0),
    );
    draw_icon(
        painter,
        icon_rect,
        icon,
        if primary {
            tokens.accent
        } else {
            tokens.text_secondary
        },
    );
    painter.text(
        egui::pos2(rect.left() + 48.0, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::proportional(14.0),
        if primary {
            tokens.accent
        } else {
            tokens.text_primary
        },
    );
    painter.text(
        egui::pos2(rect.left() + 48.0, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(12.0),
        tokens.text_muted,
    );
    resp.clicked()
}

fn start_sample_card(
    ui: &mut Ui,
    tex: &egui::TextureHandle,
    title: &str,
    subtitle: &str,
    tokens: &ThemeTokens,
) -> bool {
    let w = ui.available_width().max(110.0);
    let img_h = (w * 0.60).clamp(84.0, 128.0);
    let total_h = img_h + 44.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, total_h), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();

    painter.rect_filled(
        rect,
        CornerRadius::same(8),
        if hovered {
            tokens.bg_hover
        } else {
            tokens.bg_panel
        },
    );
    let img_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
        vec2(w - 8.0, img_h - 4.0),
    );
    painter.image(
        tex.id(),
        img_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(
            1.1_f32,
            if hovered {
                tokens.accent
            } else {
                tokens.border_subtle
            },
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.left() + 8.0, img_rect.bottom() + 14.0),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.0),
        tokens.text_primary,
    );
    painter.text(
        egui::pos2(rect.left() + 8.0, img_rect.bottom() + 29.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.3),
        tokens.text_muted,
    );
    resp.clicked()
}

fn shortcut_group(ui: &mut Ui, heading: &str, rows: &[(&str, &str)], tokens: &ThemeTokens) {
    card_frame(tokens).show(ui, |ui| {
        ui.label(
            RichText::new(heading)
                .size(11.5)
                .strong()
                .monospace()
                .color(tokens.accent),
        );
        ui.add_space(4.0);
        for &(keys, desc) in rows {
            ui.horizontal(|ui| {
                Frame::new()
                    .fill(tokens.bg_input)
                    .stroke(Stroke::new(1.0_f32, tokens.border_strong))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(keys)
                                .size(11.5)
                                .monospace()
                                .strong()
                                .color(tokens.text_primary),
                        );
                    });
                ui.label(RichText::new(desc).size(12.0).color(tokens.text_secondary));
            });
            ui.add_space(2.0);
        }
    });
}

// =============================================================================
// Reusable SolidCraft-Style UI Helpers
// =============================================================================

fn card_frame(tokens: &ThemeTokens) -> Frame {
    Frame::new()
        .fill(tokens.bg_card)
        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
}

fn section_title(ui: &mut Ui, text: &str, tokens: &ThemeTokens) {
    ui.label(
        RichText::new(text)
            .size(12.0)
            .strong()
            .monospace()
            .color(tokens.text_muted),
    );
}

fn collapsible_section_header(
    ui: &mut Ui,
    title: &str,
    open: &mut bool,
    tokens: &ThemeTokens,
) -> bool {
    let resp = ui
        .horizontal(|ui| {
            paint_inline_icon(
                ui,
                12.0,
                if *open {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                },
                tokens.text_muted,
            );
            ui.label(
                RichText::new(title)
                    .size(12.0)
                    .strong()
                    .monospace()
                    .color(tokens.text_secondary),
            );
        })
        .response;
    if ui.interact(resp.rect, ui.id().with(title), egui::Sense::click()).clicked() {
        *open = !*open;
    }
    *open
}

fn icon_pill_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    active: bool,
    tokens: &ThemeTokens,
) -> bool {
    let desired = vec2(label.len() as f32 * 6.4 + 34.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    let hovered = resp.hovered();
    let bg = if active {
        tokens.accent
    } else if hovered {
        tokens.bg_hover
    } else {
        tokens.bg_card
    };
    let fg = if active {
        tokens.accent_text
    } else {
        tokens.text_primary
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(
            1.0_f32,
            if active || hovered {
                tokens.accent
            } else {
                tokens.border_subtle
            },
        ),
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 6.0, rect.center().y - 7.0),
        vec2(14.0, 14.0),
    );
    draw_animated_icon(ui.ctx(), painter, icon_rect, resp.id, icon, hovered, fg);
    painter.text(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );
    resp.clicked()
}

/// Smooth 8-direction edge & corner resizing for the unified borderless window.
fn handle_borderless_window_resize(ctx: &egui::Context) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let screen = ctx.screen_rect();
    let m = 6.0_f32;
    let left = pos.x <= screen.left() + m;
    let right = pos.x >= screen.right() - m;
    let top = pos.y <= screen.top() + m;
    let bottom = pos.y >= screen.bottom() - m;

    let dir = match (left, right, top, bottom) {
        (true, _, true, _) => Some(egui::ResizeDirection::NorthWest),
        (_, true, true, _) => Some(egui::ResizeDirection::NorthEast),
        (true, _, _, true) => Some(egui::ResizeDirection::SouthWest),
        (_, true, _, true) => Some(egui::ResizeDirection::SouthEast),
        (true, _, _, _) => Some(egui::ResizeDirection::West),
        (_, true, _, _) => Some(egui::ResizeDirection::East),
        (_, _, true, _) => Some(egui::ResizeDirection::North),
        (_, _, _, true) => Some(egui::ResizeDirection::South),
        _ => None,
    };

    if let Some(d) = dir {
        let cursor = match d {
            egui::ResizeDirection::NorthWest | egui::ResizeDirection::SouthEast => {
                egui::CursorIcon::ResizeNwSe
            }
            egui::ResizeDirection::NorthEast | egui::ResizeDirection::SouthWest => {
                egui::CursorIcon::ResizeNeSw
            }
            egui::ResizeDirection::East | egui::ResizeDirection::West => {
                egui::CursorIcon::ResizeHorizontal
            }
            egui::ResizeDirection::North | egui::ResizeDirection::South => {
                egui::CursorIcon::ResizeVertical
            }
        };
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
        }
    }
}

fn tab_close_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    tooltip: &str,
    tokens: &ThemeTokens,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, CornerRadius::same(3), Color32::from_rgb(214, 64, 78));
    }
    let fg = if hovered {
        Color32::WHITE
    } else {
        tokens.text_muted
    };
    draw_animated_icon(
        ui.ctx(),
        painter,
        rect.shrink(3.0),
        ui.make_persistent_id(id_salt),
        Icon::WinClose,
        hovered,
        fg,
    );
    resp.on_hover_text(tooltip).clicked()
}

fn window_chrome_button(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    is_close: bool,
    tokens: &ThemeTokens,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    if hovered {
        let bg = if is_close {
            Color32::from_rgb(214, 64, 78)
        } else {
            tokens.bg_hover
        };
        painter.rect_filled(rect, CornerRadius::same(4), bg);
    }
    let fg = if hovered && is_close {
        Color32::WHITE
    } else if hovered {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    draw_animated_icon(
        ui.ctx(),
        painter,
        rect.shrink2(vec2(7.0, 5.0)),
        resp.id,
        icon,
        hovered,
        fg,
    );
    resp.on_hover_text(tooltip).clicked()
}

fn icon_only_button_active(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    active: bool,
    tokens: &ThemeTokens,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(5),
        if active {
            tokens.accent
        } else if hovered {
            tokens.bg_hover
        } else {
            tokens.bg_card
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(
            1.0_f32,
            if active || hovered {
                tokens.accent
            } else {
                tokens.border_subtle
            },
        ),
        egui::StrokeKind::Inside,
    );
    draw_animated_icon(
        ui.ctx(),
        painter,
        rect.shrink(5.0),
        resp.id,
        icon,
        hovered,
        if active {
            tokens.accent_text
        } else {
            tokens.text_primary
        },
    );
    resp.on_hover_text(tooltip).clicked()
}

fn icon_only_button(ui: &mut Ui, icon: Icon, tooltip: &str, tokens: &ThemeTokens) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(5),
        if hovered {
            tokens.bg_hover
        } else {
            tokens.bg_card
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(
            1.0_f32,
            if hovered {
                tokens.accent
            } else {
                tokens.border_subtle
            },
        ),
        egui::StrokeKind::Inside,
    );
    draw_animated_icon(
        ui.ctx(),
        painter,
        rect.shrink(5.0),
        resp.id,
        icon,
        hovered,
        tokens.text_primary,
    );
    resp.on_hover_text(tooltip).clicked()
}

fn sub_heading(ui: &mut Ui, text: &str, tokens: &ThemeTokens) {
    ui.add_space(10.0);
    Frame::new()
        .fill(tokens.bg_app)
        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (bar, _) = ui.allocate_exact_size(vec2(3.0, 13.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(bar, CornerRadius::same(2), tokens.accent);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(text)
                        .size(11.5)
                        .strong()
                        .monospace()
                        .color(tokens.accent),
                );
            });
        });
    ui.add_space(5.0);
}

fn param_enum<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    id: &str,
    value: &mut T,
    variants: &[T],
    to_label: impl Fn(T) -> &'static str,
    tokens: &ThemeTokens,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(27.0);
        ui.label(RichText::new(label).size(13.2).color(tokens.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::ComboBox::from_id_salt(id)
                .width(124.0)
                .selected_text(RichText::new(to_label(*value)).size(12.8))
                .show_ui(ui, |ui| {
                    for &v in variants {
                        if ui
                            .selectable_value(value, v, RichText::new(to_label(v)).size(12.8))
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
        });
    });
    ui.add_space(2.0);
    changed
}

fn param_drag(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f64,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
    tokens: &ThemeTokens,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(27.0);
        ui.label(RichText::new(label).size(13.2).color(tokens.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            changed = ui
                .add_sized(
                    vec2(102.0, 24.0),
                    egui::DragValue::new(value)
                        .speed(speed)
                        .range(range)
                        .suffix(suffix),
                )
                .changed();
        });
    });
    ui.add_space(2.0);
    changed
}

fn param_usize(
    ui: &mut Ui,
    label: &str,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    tokens: &ThemeTokens,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(27.0);
        ui.label(RichText::new(label).size(13.2).color(tokens.text_primary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            changed = ui
                .add_sized(vec2(102.0, 24.0), egui::DragValue::new(value).range(range))
                .changed();
        });
    });
    ui.add_space(2.0);
    changed
}

fn param_toggle(ui: &mut Ui, label: &str, value: &mut bool, tokens: &ThemeTokens) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(26.0);
        changed = ui
            .checkbox(
                value,
                RichText::new(label).size(13.2).color(tokens.text_primary),
            )
            .changed();
    });
    ui.add_space(2.0);
    changed
}

fn axis_drag(
    ui: &mut Ui,
    axis: &str,
    val: &mut f32,
    speed: f64,
    range: std::ops::RangeInclusive<f32>,
    color: Color32,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.label(RichText::new(axis).size(12.0).strong().monospace().color(color));
        changed = ui
            .add(egui::DragValue::new(val).speed(speed).range(range).max_decimals(1))
            .changed();
    });
    changed
}

fn kv_row(ui: &mut Ui, k: &str, v: &str, tokens: &ThemeTokens) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k).size(12.0).color(tokens.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(v)
                    .size(12.0)
                    .monospace()
                    .color(tokens.text_primary),
            );
        });
    });
}

fn thermal_card(
    ui: &mut Ui,
    title: &str,
    current: f32,
    target: &mut f32,
    max_temp: f32,
    accent: Color32,
    tokens: &ThemeTokens,
) {
    card_frame(tokens).show(ui, |ui| {
        ui.horizontal(|ui| {
            paint_inline_icon(ui, 14.0, Icon::Thermometer, accent);
            ui.label(RichText::new(title).size(13.0).strong().color(tokens.text_secondary));
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{current:.1}°C"))
                    .size(21.5)
                    .strong()
                    .monospace()
                    .color(tokens.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    egui::DragValue::new(target)
                        .speed(1.0)
                        .range(0.0..=max_temp)
                        .suffix("°C"),
                );
                ui.label(RichText::new("Target").size(11.5).color(tokens.text_muted));
            });
        });
    });
}

/// Custom dropdown trigger styled like a SolidCraft ComboBox, paired with a sticky-search popup.
fn dropdown_trigger_button(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    swatch: Option<Color32>,
    is_open: bool,
    tokens: &ThemeTokens,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 24.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if is_open || resp.hovered() {
            tokens.bg_hover
        } else {
            tokens.bg_input
        };
        let border = if is_open {
            tokens.accent
        } else if resp.hovered() {
            tokens.border_strong
        } else {
            tokens.border_subtle
        };
        ui.painter()
            .rect(rect, CornerRadius::same(4), bg, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);

        let mut text_x = rect.left() + 8.0;
        if let Some(sw) = swatch {
            ui.painter()
                .circle_filled(egui::pos2(text_x + 3.5, rect.center().y), 3.5, sw);
            text_x += 12.0;
        }

        // Clip text cleanly before the right chevron
        let text_clip = egui::Rect::from_min_max(
            egui::pos2(text_x, rect.top() + 2.0),
            egui::pos2((rect.right() - 20.0).max(text_x + 10.0), rect.bottom() - 2.0),
        );
        ui.painter().with_clip_rect(text_clip).text(
            egui::pos2(text_x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            FontId::proportional(12.5),
            tokens.text_primary,
        );

        // Draw crisp chevron (points up when open, down when closed)
        let cx = rect.right() - 10.0;
        let cy = rect.center().y;
        let chev = if is_open {
            [
                egui::pos2(cx - 3.5, cy + 1.5),
                egui::pos2(cx, cy - 2.0),
                egui::pos2(cx + 3.5, cy + 1.5),
            ]
        } else {
            [
                egui::pos2(cx - 3.5, cy - 1.5),
                egui::pos2(cx, cy + 2.0),
                egui::pos2(cx + 3.5, cy - 1.5),
            ]
        };
        ui.painter().add(egui::Shape::line(
            chev.to_vec(),
            Stroke::new(1.4_f32, tokens.text_secondary),
        ));
    }
    resp
}

/// Crisp vector star button used to mark/unmark favorite printers and materials.
fn star_toggle_button(ui: &mut Ui, is_fav: bool, tooltip: &str, tokens: &ThemeTokens) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::click());
    let hovered = resp.hovered();
    let gold = Color32::from_rgb(245, 158, 11);
    if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), tokens.bg_hover);
    }
    let icon = if is_fav {
        Icon::StarFilled
    } else {
        Icon::StarOutline
    };
    let color = if is_fav || hovered {
        gold
    } else {
        tokens.text_muted
    };
    draw_animated_icon(
        ui.ctx(),
        ui.painter(),
        rect.shrink(2.5),
        resp.id,
        icon,
        hovered,
        color,
    );
    resp.on_hover_text(tooltip).clicked()
}

/// Sanitize a name for filesystem-safe G-code filenames: spaces and unsafe punctuation become `_`.
fn sanitize_filename_part(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_us = false;
    for ch in raw.trim().chars() {
        let is_sep = ch.is_whitespace() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|');
        if is_sep {
            if !last_us && !out.is_empty() {
                out.push('_');
                last_us = true;
            }
        } else {
            out.push(ch);
            last_us = ch == '_';
        }
    }
    out.trim_matches('_').to_string()
}

/// Returns true if the plate title is still an untouched generic placeholder like "Plate 1".
fn is_generic_plate_title(title: &str) -> bool {
    let t = title.trim();
    if t.is_empty() {
        return true;
    }
    if let Some(rest) = t.strip_prefix("Plate ") {
        return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
    }
    false
}

/// Build the proposed G-code filename:
/// `<plate_or_project_name>_<duration_min>m_<material>.gcode` with underscores instead of spaces.
fn suggested_gcode_filename(
    plate_title: &str,
    first_object_name: Option<&str>,
    duration_s: f32,
    material: &str,
) -> String {
    let base_raw = if !is_generic_plate_title(plate_title) {
        plate_title.trim()
    } else if let Some(obj_name) = first_object_name.filter(|s| !s.trim().is_empty()) {
        // Strip common 3D model extensions (.stl, .3mf, .obj)
        std::path::Path::new(obj_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(obj_name)
    } else if !plate_title.trim().is_empty() {
        plate_title.trim()
    } else {
        "FerriSlicer_Project"
    };

    let base = sanitize_filename_part(base_raw);
    let base = if base.is_empty() {
        "FerriSlicer_Project".to_string()
    } else {
        base
    };
    let minutes = (duration_s / 60.0).round().max(1.0) as u32;
    let mat = sanitize_filename_part(material);
    let mat = if mat.is_empty() { "PLA".to_string() } else { mat };

    format!("{base}_{minutes}m_{mat}.gcode")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_gcode_filename_uses_plate_or_project_minutes_and_material() {
        // Custom plate name with spaces -> underscores + minutes + material
        assert_eq!(
            suggested_gcode_filename("Carcasa Superior", Some("part.stl"), 2700.0, "PETG"),
            "Carcasa_Superior_45m_PETG.gcode"
        );
        // Generic "Plate 1" -> falls back to project/model name without extension
        assert_eq!(
            suggested_gcode_filename("Plate 1", Some("Mi Barco Benchy.stl"), 5460.0, "PLA"),
            "Mi_Barco_Benchy_91m_PLA.gcode"
        );
        // Empty plate title & no object -> safe fallback
        assert_eq!(
            suggested_gcode_filename("", None, 120.0, "PA-CF"),
            "FerriSlicer_Project_2m_PA-CF.gcode"
        );
    }

    #[test]
    fn prefs_roundtrip_saves_last_used_and_multiple_favorites() {
        let mut prefs = AppPrefs {
            last_printer: Some(profile_key("Prusa", "CORE One")),
            last_filament: Some(profile_key("Bambu", "PETG HF")),
            start_maximized: true,
            show_start_on_launch: false,
            ui_theme: Some(UiTheme::ForgeDark),
            viewport_theme: Some(crate::theme::ViewportTheme::BlueprintSlate),
            show_build_cage: true,
            ..AppPrefs::default()
        };
        prefs.favorite_printers.insert(profile_key("Prusa", "CORE One"));
        prefs.favorite_printers.insert(profile_key("Voron", "2.4 R2 350"));
        prefs.favorite_filaments.insert(profile_key("Bambu", "PETG HF"));
        prefs.favorite_filaments.insert(profile_key("Polymaker", "PolyTerra PLA"));

        let serialized = serialize_prefs_str(&prefs);
        let parsed = parse_prefs_str(&serialized);

        assert_eq!(parsed.last_printer.as_deref(), Some("Prusa|CORE One"));
        assert_eq!(parsed.last_filament.as_deref(), Some("Bambu|PETG HF"));
        assert_eq!(parsed.favorite_printers.len(), 2);
        assert!(parsed.favorite_printers.contains("Voron|2.4 R2 350"));
        assert_eq!(parsed.favorite_filaments.len(), 2);
        assert!(parsed.favorite_filaments.contains("Polymaker|PolyTerra PLA"));
        assert!(parsed.start_maximized);
        assert!(!parsed.show_start_on_launch);
        assert_eq!(parsed.ui_theme, Some(UiTheme::ForgeDark));
        assert_eq!(parsed.viewport_theme, Some(crate::theme::ViewportTheme::BlueprintSlate));
        assert!(parsed.show_build_cage);
    }

    #[test]
    fn ui_source_has_no_unsupported_egui_glyphs() {
        // egui's bundled Ubuntu-Light font misses arrows, geometric triangles, checkmarks,
        // warning signs, and emojis (rendering them as empty squares). Keep UI strings safe.
        const FORBIDDEN: &[char] = &[
            '\u{2190}', '\u{2191}', '\u{2192}', '\u{2193}', // arrows
            '\u{25B2}', '\u{25B6}', '\u{25B8}', '\u{25BC}', '\u{25BE}', '\u{25CB}', // triangles/circle
            '\u{2605}', '\u{2606}', '\u{26A0}', // stars/warning
            '\u{2713}', '\u{2714}', '\u{2715}', '\u{2716}', '\u{2717}', // checks/crosses
        ];
        let src = include_str!("ui.rs");
        for (idx, line) in src.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for &ch in FORBIDDEN {
                assert!(
                    !line.contains(ch),
                    "Unsupported egui glyph U+{:04X} found in src/ui.rs line {}: {}",
                    ch as u32,
                    idx + 1,
                    trimmed
                );
            }
        }
    }
}
