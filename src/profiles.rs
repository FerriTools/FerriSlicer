use serde::{Deserialize, Serialize};

use crate::mesh::Vec3;

/// Supported embedded G-code thumbnail formats for printer displays & web UIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThumbnailFormat {
    /// Standard Base64 PNG (`; thumbnail begin WxH LEN`) for Klipper/Mainsail/Fluidd, Prusa, Bambu, Creality.
    Png,
    /// MKS / Artillery / Elegoo / QIDI ColPic v3 binary TFT format (`;simage:`, `;gimage:`, `;mimage:`).
    ColPic,
    /// Both ColPic (for local TFT screen) and standard Base64 PNG (for Fluidd/Mainsail/Moonraker).
    ColPicAndPng,
}

impl ThumbnailFormat {
    pub const ALL: [Self; 3] = [Self::Png, Self::ColPic, Self::ColPicAndPng];

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG (Standard)",
            Self::ColPic => "ColPic (TFT simage/gimage)",
            Self::ColPicAndPng => "ColPic + PNG (TFT + Web)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::ColPic => "COLPIC",
            Self::ColPicAndPng => "COLPIC+PNG",
        }
    }
}

/// Supported G-code firmware dialects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GcodeFlavor {
    Klipper,
    Marlin,
    Bambu,
}

impl GcodeFlavor {
    pub const ALL: [Self; 3] = [Self::Klipper, Self::Marlin, Self::Bambu];

    pub fn label(self) -> &'static str {
        match self {
            Self::Klipper => "Klipper",
            Self::Marlin => "Marlin 2",
            Self::Bambu => "Bambu / RepRap",
        }
    }

    /// Standard slicer header identifier for the firmware dialect.
    pub fn header_id(self) -> &'static str {
        match self {
            Self::Klipper => "klipper",
            Self::Marlin => "marlin2",
            Self::Bambu => "bambu",
        }
    }
}

/// Build plate geometry shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BedShape {
    Rectangular,
    Circular,
}

impl BedShape {
    pub const ALL: [Self; 2] = [Self::Rectangular, Self::Circular];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rectangular => "Rectangular",
            Self::Circular => "Circular (Delta)",
        }
    }
}

/// Filament feed mechanism of the toolhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtruderType {
    DirectDrive,
    Bowden,
}

impl ExtruderType {
    pub const ALL: [Self; 2] = [Self::DirectDrive, Self::Bowden];

    pub fn label(self) -> &'static str {
        match self {
            Self::DirectDrive => "Direct Drive",
            Self::Bowden => "Bowden",
        }
    }
}

/// Nozzle wear-resistance material (warns when printing abrasive filaments on Brass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NozzleType {
    Brass,
    StainlessSteel,
    HardenedSteel,
    TungstenCarbide,
}

impl NozzleType {
    pub const ALL: [Self; 4] = [
        Self::Brass,
        Self::StainlessSteel,
        Self::HardenedSteel,
        Self::TungstenCarbide,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Brass => "Brass",
            Self::StainlessSteel => "Stainless Steel",
            Self::HardenedSteel => "Hardened Steel",
            Self::TungstenCarbide => "Tungsten Carbide",
        }
    }

    pub fn handles_abrasive(self) -> bool {
        matches!(self, Self::HardenedSteel | Self::TungstenCarbide)
    }
}

/// Mechanical motion architecture of a 3D printer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kinematics {
    CoreXY,
    BedSlinger,
    CoreXZ,
    IDEX,
    Delta,
}

impl Kinematics {
    pub fn label(self) -> &'static str {
        match self {
            Self::CoreXY => "CoreXY",
            Self::BedSlinger => "Bed Slinger",
            Self::CoreXZ => "CoreXZ",
            Self::IDEX => "IDEX",
            Self::Delta => "Delta",
        }
    }
}

/// Hardware constraints, build volume, and thermal envelope of a 3D printer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrinterProfile {
    pub vendor: String,
    pub name: String,
    pub kinematics: Kinematics,
    pub bed_shape: BedShape,
    pub extruder_type: ExtruderType,
    pub nozzle_type: NozzleType,
    pub enclosed: bool,
    pub build_volume: Vec3,
    pub z_offset: f32,
    pub nozzle_diameter: f32,
    pub max_nozzle_temp: f32,
    pub max_bed_temp: f32,
    pub max_speed_mm_s: f32,
    pub max_accel_mm_s2: f32,
    pub gcode_flavor: GcodeFlavor,
    pub retraction_length: f32,
    pub retraction_speed: f32,
    pub deretraction_speed: f32,
    pub retract_restart_extra: f32,
    pub retract_before_wipe_pct: f32,
    pub retract_lift_above: f32,
    pub retract_length_toolchange: f32,
    pub z_hop: f32,
    pub z_hop_type: ZHopType,
    pub wipe_while_retracting: bool,
    pub wipe_distance: f32,
    pub retract_on_layer_change: bool,
    pub min_travel_before_retract: f32,
    pub chamber_temp: f32,
    // Hardware accessories & probing
    pub has_auxiliary_fan: bool,
    pub support_chamber_temp_control: bool,
    pub support_air_filtration: bool,
    pub adaptive_bed_mesh: bool,
    pub extruder_clearance_radius: f32,
    pub extruder_clearance_height: f32,
    // Multimaterial hardware
    pub extruder_count: usize,
    pub single_extruder_multi_material: bool,
    // OrcaSlicer Motion Ability limits
    pub max_speed_z: f32,
    pub max_speed_e: f32,
    pub max_accel_z: f32,
    pub max_accel_e: f32,
    pub max_accel_extruding: f32,
    pub max_accel_retracting: f32,
    pub max_accel_travel: f32,
    pub max_jerk_xy: f32,
    pub max_jerk_z: f32,
    pub max_jerk_e: f32,
    pub max_junction_deviation: f32,
    // OrcaSlicer Extruder & Firmware flags
    pub min_layer_height: f32,
    pub max_layer_height: f32,
    pub use_relative_e: bool,
    pub use_firmware_retraction: bool,
    pub emit_machine_limits_to_gcode: bool,
    pub disable_m73: bool,
    pub emit_thumbnails: bool,
    pub thumbnail_format: ThumbnailFormat,
    pub thumbnail_sizes: Vec<(u32, u32)>,
    // OrcaSlicer Machine G-code templates (supports [first_layer_temperature], [first_layer_bed_temperature], [layer_num], [layer_z], etc.)
    pub machine_start_gcode: String,
    pub machine_end_gcode: String,
    pub before_layer_change_gcode: String,
    pub layer_change_gcode: String,
    pub first_layer_gcode: String,
    pub pause_gcode: String,
    pub tool_change_gcode: String,
    pub timelapse_gcode: String,
}

impl PrinterProfile {
    pub const NOZZLE_SIZES: [f32; 4] = [0.20, 0.40, 0.60, 0.80];

    pub fn default_start_gcode(flavor: GcodeFlavor) -> String {
        match flavor {
            GcodeFlavor::Klipper => concat!(
                "G21 ; Millimeters\n",
                "G90 ; Absolute coordinates\n",
                "M83 ; Relative extrusion mode\n",
                "M140 S[first_layer_bed_temperature] ; Heat bed\n",
                "M104 S[first_layer_temperature] ; Heat nozzle\n",
                "G28 ; Home all axes\n",
                "M190 S[first_layer_bed_temperature] ; Wait for bed\n",
                "M109 S[first_layer_temperature] ; Wait for nozzle\n",
                "G92 E0\n",
                "G1 Z0.28 F1200\n",
                "G1 X10 Y10 E6 F1500 ; Purge line"
            )
            .to_string(),
            GcodeFlavor::Bambu => concat!(
                "G21 ; Millimeters\n",
                "G90 ; Absolute coordinates\n",
                "M83 ; Relative extrusion mode\n",
                "M140 S[first_layer_bed_temperature] ; Heat bed\n",
                "M104 S[first_layer_temperature] ; Heat nozzle\n",
                "G28 ; Home all axes\n",
                "M190 S[first_layer_bed_temperature] ; Wait for bed\n",
                "M109 S[first_layer_temperature] ; Wait for nozzle\n",
                "G92 E0\n",
                "G1 X18 Y18 Z0.28 F6000\n",
                "G1 X120 E10 F1800 ; Bambu prime line"
            )
            .to_string(),
            GcodeFlavor::Marlin => concat!(
                "G21 ; Millimeters\n",
                "G90 ; Absolute coordinates\n",
                "M83 ; Relative extrusion mode\n",
                "M140 S[first_layer_bed_temperature] ; Heat bed\n",
                "M104 S[first_layer_temperature] ; Heat nozzle\n",
                "G28 ; Home all axes\n",
                "M190 S[first_layer_bed_temperature] ; Wait for bed\n",
                "M109 S[first_layer_temperature] ; Wait for nozzle\n",
                "G92 E0\n",
                "G1 Z0.28 F1200\n",
                "G1 X10 Y20 E8 F1200 ; Prime line"
            )
            .to_string(),
        }
    }

    pub fn default_end_gcode(flavor: GcodeFlavor) -> String {
        match flavor {
            GcodeFlavor::Klipper => concat!(
                "M106 S0 ; Fan off\n",
                "M104 S0 ; Hotend off\n",
                "M140 S0 ; Bed off\n",
                "G91 ; Relative positioning\n",
                "G1 E-1.5 F2400 ; Retract\n",
                "G1 Z10 F1800 ; Lift nozzle\n",
                "G90 ; Absolute positioning\n",
                "G1 X0 Y[bed_present_y] F6000 ; Present print\n",
                "M84 ; Disable steppers"
            )
            .to_string(),
            GcodeFlavor::Bambu => concat!(
                "M106 S0 ; Part fan off\n",
                "M104 S0 ; Hotend off\n",
                "M140 S0 ; Bed off\n",
                "G91\n",
                "G1 E-1.5 F2400\n",
                "G1 Z10 F1800\n",
                "G90\n",
                "G1 X0 Y[bed_present_y] F9000 ; Park toolhead\n",
                "M84"
            )
            .to_string(),
            GcodeFlavor::Marlin => concat!(
                "M106 S0 ; Fan off\n",
                "M104 S0 ; Hotend off\n",
                "M140 S0 ; Bed off\n",
                "G91 ; Relative positioning\n",
                "G1 E-2.0 F1800 ; Retract\n",
                "G1 Z10 F1200 ; Lift nozzle\n",
                "G90 ; Absolute positioning\n",
                "G1 X0 Y[bed_present_y] F4800 ; Present print\n",
                "M84 ; Disable steppers"
            )
            .to_string(),
        }
    }

    pub fn default_for(vendor: &str, name: &str) -> Option<Self> {
        Self::presets()
            .into_iter()
            .find(|p| p.vendor == vendor && p.name == name)
    }

    /// Best-matched factory thumbnail format & resolutions for each printer family's display/firmware.
    pub fn default_thumbnail_config(
        vendor: &str,
        name: &str,
        flavor: GcodeFlavor,
    ) -> (ThumbnailFormat, Vec<(u32, u32)>) {
        if vendor.eq_ignore_ascii_case("Artillery") {
            if name.contains("X3") {
                // Artillery Sidewinder X3 Pro/Plus TFT expects ColPic v3: simage(85), gimage(230), mimage(170)
                return (ThumbnailFormat::ColPic, vec![(85, 85), (230, 230), (170, 170)]);
            } else if name.contains("X4") {
                // X4 Pro/Plus runs Klipper + MKS TFT: ColPic for screen + PNG for Fluidd/Mainsail
                return (
                    ThumbnailFormat::ColPicAndPng,
                    vec![(85, 85), (230, 230), (170, 170)],
                );
            } else {
                // Genius Pro / Sidewinder X2 MKS TFT
                return (ThumbnailFormat::ColPic, vec![(100, 100), (200, 200)]);
            }
        }
        if vendor.eq_ignore_ascii_case("Elegoo") {
            if name.contains("Neptune 3") {
                return (ThumbnailFormat::ColPic, vec![(160, 160), (200, 200)]);
            } else if name.contains("Neptune 4") || name.contains("OrangeStorm") {
                return (ThumbnailFormat::ColPicAndPng, vec![(160, 160), (300, 300)]);
            } else {
                // Centauri / Centauri Carbon
                return (ThumbnailFormat::Png, vec![(144, 144), (300, 300)]);
            }
        }
        if vendor.eq_ignore_ascii_case("QIDI") {
            return (ThumbnailFormat::ColPicAndPng, vec![(210, 210), (380, 380)]);
        }
        if flavor == GcodeFlavor::Bambu {
            return (ThumbnailFormat::Png, vec![(128, 128), (256, 256)]);
        }
        if vendor.eq_ignore_ascii_case("Prusa") {
            return (ThumbnailFormat::Png, vec![(16, 16), (220, 124)]);
        }
        if vendor.eq_ignore_ascii_case("Creality") {
            if flavor == GcodeFlavor::Klipper {
                return (ThumbnailFormat::Png, vec![(96, 96), (300, 300)]);
            } else {
                return (ThumbnailFormat::Png, vec![(200, 200)]);
            }
        }
        if vendor.eq_ignore_ascii_case("Anycubic") {
            return (ThumbnailFormat::Png, vec![(230, 230)]);
        }
        if vendor.eq_ignore_ascii_case("Flashforge") {
            return (ThumbnailFormat::Png, vec![(140, 110)]);
        }
        if flavor == GcodeFlavor::Klipper {
            (ThumbnailFormat::Png, vec![(32, 32), (300, 300)])
        } else {
            (ThumbnailFormat::Png, vec![(200, 200)])
        }
    }

    /// Configured embedded G-code thumbnail resolutions for this printer.
    pub fn best_thumbnail_sizes(&self) -> &[(u32, u32)] {
        &self.thumbnail_sizes
    }

    pub fn thumbnail_summary(&self) -> String {
        let sizes = self
            .best_thumbnail_sizes()
            .iter()
            .map(|(w, h)| format!("{w}×{h}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} · {}", self.thumbnail_format.short_label(), sizes)
    }

    pub fn display_name(&self) -> String {
        format!("{} {} ({:.2}mm)", self.vendor, self.name, self.nozzle_diameter)
    }

    /// Comprehensive alphabetically sorted database of 100+ real-world 3D printers.
    pub fn presets() -> Vec<Self> {
        let mut list = Vec::with_capacity(110);
        let mut add = |vendor: &str,
                       name: &str,
                       kinematics: Kinematics,
                       enclosed: bool,
                       vol: (f32, f32, f32),
                       max_n: f32,
                       max_b: f32,
                       speed: f32,
                       accel: f32,
                       flavor: GcodeFlavor,
                       retr: f32,
                       retr_spd: f32,
                       z_hop: f32| {
            let bed_shape = if kinematics == Kinematics::Delta {
                BedShape::Circular
            } else {
                BedShape::Rectangular
            };
            let extruder_type = if retr >= 3.5 {
                ExtruderType::Bowden
            } else {
                ExtruderType::DirectDrive
            };
            let nozzle_type = if (vendor == "Bambu Lab"
                && (name.contains("X1") || name.contains("H2")))
                || (vendor == "QIDI" && (name.contains("Plus4") || name.contains("Q1")))
                || (vendor == "Creality" && (name.contains("K1C") || name.contains("K2")))
                || (vendor == "Elegoo" && name.contains("Carbon"))
                || (vendor == "Prusa" && (name.contains("CORE") || name.contains("XL")))
                || (vendor == "Flashforge" && (name.contains("Pro") || name.contains("Ultra")))
                || vendor == "Voron"
                || vendor == "RatRig"
            {
                NozzleType::HardenedSteel
            } else if vendor == "Bambu Lab" {
                NozzleType::StainlessSteel
            } else {
                NozzleType::Brass
            };
            let has_auxiliary_fan = (vendor == "Bambu Lab"
                && (name.contains("X1") || name.contains("P1S") || name.contains("H2")))
                || (vendor == "Creality" && (name.starts_with("K1") || name.starts_with("K2")))
                || (vendor == "QIDI")
                || (vendor == "Elegoo" && (name.contains("Neptune 4") || name.contains("Carbon")))
                || (vendor == "Anycubic" && name.contains("S1"))
                || (vendor == "Flashforge" && name.contains("5M Pro"))
                || (vendor == "Sovol" && name == "SV08");
            let support_chamber_temp_control = (vendor == "Bambu Lab"
                && (name == "X1E" || name.starts_with("H2")))
                || (vendor == "QIDI" && !name.contains("Smart"))
                || (vendor == "Creality" && (name.contains("K2") || name.contains("Sermoon")))
                || (vendor == "Flashforge" && name.contains("Guider"))
                || (vendor == "Raise3D" && name.contains("Pro3"))
                || (vendor == "Ultimaker" && name == "S7");
            let adaptive_bed_mesh = flavor == GcodeFlavor::Klipper;
            let extruder_count = if vendor == "Prusa" && name.contains("5-Head") {
                5
            } else if kinematics == Kinematics::IDEX
                || (vendor == "Bambu Lab" && name == "H2D")
                || (vendor == "Flashforge" && name.contains("Creator Pro 2"))
                || (vendor == "Raise3D" && name.contains("Pro3"))
                || vendor == "Ultimaker"
            {
                2
            } else {
                1
            };
            let single_extruder_multi_material = extruder_count == 1
                && (vendor == "Bambu Lab"
                    || (vendor == "Anycubic" && (name.contains("Kobra 3") || name.contains("S1")))
                    || (vendor == "Creality" && (name.contains("K2") || name.contains("Hi Combo")))
                    || (vendor == "Flashforge" && name == "AD5X")
                    || (vendor == "Prusa"
                        && (name.contains("MK4") || name.contains("CORE One"))));
            let (thumb_fmt, thumb_sizes) = Self::default_thumbnail_config(vendor, name, flavor);

            list.push(Self {
                vendor: vendor.to_string(),
                name: name.to_string(),
                kinematics,
                bed_shape,
                extruder_type,
                nozzle_type,
                enclosed,
                build_volume: Vec3::new(vol.0, vol.1, vol.2),
                z_offset: 0.0,
                nozzle_diameter: 0.40,
                max_nozzle_temp: max_n,
                max_bed_temp: max_b,
                max_speed_mm_s: speed,
                max_accel_mm_s2: accel,
                gcode_flavor: flavor,
                retraction_length: retr,
                retraction_speed: retr_spd,
                deretraction_speed: retr_spd,
                retract_restart_extra: 0.0,
                retract_before_wipe_pct: if extruder_type == ExtruderType::DirectDrive {
                    0.0
                } else {
                    50.0
                },
                retract_lift_above: 0.0,
                retract_length_toolchange: if extruder_count > 1 || single_extruder_multi_material {
                    10.0
                } else {
                    2.0
                },
                z_hop,
                z_hop_type: ZHopType::Auto,
                wipe_while_retracting: true,
                wipe_distance: if extruder_type == ExtruderType::DirectDrive {
                    1.5
                } else {
                    2.5
                },
                retract_on_layer_change: true,
                min_travel_before_retract: 1.5,
                chamber_temp: if support_chamber_temp_control {
                    55.0
                } else if enclosed {
                    40.0
                } else {
                    0.0
                },
                has_auxiliary_fan,
                support_chamber_temp_control,
                support_air_filtration: enclosed,
                adaptive_bed_mesh,
                extruder_clearance_radius: if kinematics == Kinematics::Delta {
                    55.0
                } else {
                    65.0
                },
                extruder_clearance_height: 36.0,
                extruder_count,
                single_extruder_multi_material,
                max_speed_z: if matches!(kinematics, Kinematics::CoreXY | Kinematics::Delta) {
                    20.0
                } else {
                    12.0
                },
                max_speed_e: if flavor == GcodeFlavor::Klipper || flavor == GcodeFlavor::Bambu {
                    120.0
                } else {
                    60.0
                },
                max_accel_z: if matches!(kinematics, Kinematics::CoreXY | Kinematics::Delta) {
                    500.0
                } else {
                    200.0
                },
                max_accel_e: 5_000.0,
                max_accel_extruding: accel,
                max_accel_retracting: accel.min(5_000.0),
                max_accel_travel: accel,
                max_jerk_xy: if flavor == GcodeFlavor::Klipper {
                    9.0
                } else {
                    7.0
                },
                max_jerk_z: 0.4,
                max_jerk_e: 3.0,
                max_junction_deviation: 0.01,
                min_layer_height: 0.08,
                max_layer_height: 0.28,
                use_relative_e: flavor != GcodeFlavor::Marlin,
                use_firmware_retraction: false,
                emit_machine_limits_to_gcode: flavor == GcodeFlavor::Marlin,
                disable_m73: false,
                emit_thumbnails: true,
                thumbnail_format: thumb_fmt,
                thumbnail_sizes: thumb_sizes,
                machine_start_gcode: if vendor.eq_ignore_ascii_case("Artillery") && name.contains("X3") {
                    concat!(
                        "M140 S60\n",
                        "M104 S140\n",
                        "M190 S[first_layer_bed_temperature]\n",
                        "M109 S[temperature_vitrification]\n",
                        "G28;\n",
                        "M420 S1\n",
                        "NOZZLE_WIPE\n",
                        "M140 S[first_layer_bed_temperature];\n",
                        "M109 S[first_layer_temperature];\n",
                        "DRAW_LINE_ONLY"
                    )
                    .to_string()
                } else {
                    Self::default_start_gcode(flavor)
                },
                machine_end_gcode: if vendor.eq_ignore_ascii_case("Artillery") && name.contains("X3") {
                    concat!(
                        "G91 ; Relative positioning\n",
                        "G1 E-2 F2700 ; Retract\n",
                        "G1 E-2 Z0.2 F2400 ; Retract and raise Z\n",
                        "G1 X5 Y5 F3000 ; Wipe out\n",
                        "G1 Z10 ; Raise Z more\n",
                        "G90 ; Absolute positioning\n",
                        "G1 X0 Y[bed_present_y] F3000 ; Present print\n",
                        "M106 S0 ; Turn-off fan\n",
                        "M104 S0 ; Turn-off hotend\n",
                        "M140 S0 ; Turn-off bed\n",
                        "M84 ; Disable steppers"
                    )
                    .to_string()
                } else {
                    Self::default_end_gcode(flavor)
                },
                before_layer_change_gcode: ";BEFORE_LAYER_CHANGE [layer_num] at Z=[layer_z]"
                    .to_string(),
                layer_change_gcode: ";AFTER_LAYER_CHANGE [layer_num]".to_string(),
                first_layer_gcode: ";FIRST_LAYER_START (Nozzle [first_layer_temperature]C, Bed [first_layer_bed_temperature]C)"
                    .to_string(),
                pause_gcode: if flavor == GcodeFlavor::Klipper {
                    "PAUSE".to_string()
                } else {
                    "M600".to_string()
                },
                tool_change_gcode: if extruder_count > 1 {
                    "T[next_extruder]".to_string()
                } else {
                    String::new()
                },
                timelapse_gcode: String::new(),
            });
        };

        // AnkerMake
        add("AnkerMake", "M5", Kinematics::BedSlinger, false, (235.0, 235.0, 250.0), 300.0, 100.0, 500.0, 5_000.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("AnkerMake", "M5C", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 300.0, 100.0, 500.0, 5_000.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);

        // Anycubic
        add("Anycubic", "Kobra 2", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 110.0, 300.0, 2_500.0, GcodeFlavor::Marlin, 1.0, 40.0, 0.2);
        add("Anycubic", "Kobra 2 Max", Kinematics::BedSlinger, false, (420.0, 420.0, 500.0), 260.0, 90.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 1.0, 40.0, 0.3);
        add("Anycubic", "Kobra 2 Plus", Kinematics::BedSlinger, false, (320.0, 320.0, 400.0), 260.0, 90.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 1.0, 40.0, 0.3);
        add("Anycubic", "Kobra 2 Pro", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 110.0, 500.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Anycubic", "Kobra 3", Kinematics::BedSlinger, false, (250.0, 250.0, 260.0), 300.0, 110.0, 600.0, 10_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Anycubic", "Kobra 3 Max", Kinematics::BedSlinger, false, (420.0, 420.0, 500.0), 300.0, 90.0, 600.0, 10_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Anycubic", "Kobra S1", Kinematics::CoreXY, true, (250.0, 250.0, 250.0), 320.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Anycubic", "Vyper", Kinematics::BedSlinger, false, (245.0, 245.0, 260.0), 260.0, 110.0, 180.0, 1_500.0, GcodeFlavor::Marlin, 4.5, 45.0, 0.2);

        // Artillery
        add("Artillery", "Genius Pro", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 110.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 1.2, 35.0, 0.2);
        add("Artillery", "Sidewinder X2", Kinematics::BedSlinger, false, (300.0, 300.0, 400.0), 260.0, 110.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 1.2, 35.0, 0.2);
        add("Artillery", "Sidewinder X3 Pro", Kinematics::BedSlinger, false, (240.0, 245.0, 260.0), 300.0, 100.0, 300.0, 3_000.0, GcodeFlavor::Marlin, 2.2, 40.0, 0.4);
        add("Artillery", "Sidewinder X4 Plus", Kinematics::BedSlinger, false, (300.0, 300.0, 400.0), 300.0, 100.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Artillery", "Sidewinder X4 Pro", Kinematics::BedSlinger, false, (240.0, 240.0, 260.0), 300.0, 110.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);

        // Bambu Lab
        add("Bambu Lab", "A1", Kinematics::BedSlinger, false, (256.0, 256.0, 256.0), 300.0, 100.0, 500.0, 10_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "A1 Mini", Kinematics::BedSlinger, false, (180.0, 180.0, 180.0), 300.0, 80.0, 500.0, 10_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "H2D", Kinematics::CoreXY, true, (350.0, 320.0, 325.0), 350.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 35.0, 0.4);
        add("Bambu Lab", "H2S", Kinematics::CoreXY, true, (340.0, 320.0, 340.0), 350.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 35.0, 0.4);
        add("Bambu Lab", "P1P", Kinematics::CoreXY, false, (256.0, 256.0, 256.0), 300.0, 100.0, 500.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "P1S", Kinematics::CoreXY, true, (256.0, 256.0, 256.0), 300.0, 100.0, 500.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "X1", Kinematics::CoreXY, true, (256.0, 256.0, 256.0), 300.0, 110.0, 500.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "X1-Carbon", Kinematics::CoreXY, true, (256.0, 256.0, 256.0), 300.0, 110.0, 500.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);
        add("Bambu Lab", "X1E", Kinematics::CoreXY, true, (256.0, 256.0, 256.0), 320.0, 120.0, 500.0, 20_000.0, GcodeFlavor::Bambu, 0.8, 30.0, 0.4);

        // BIQU
        add("BIQU", "B1", Kinematics::BedSlinger, false, (235.0, 235.0, 270.0), 260.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);
        add("BIQU", "Hurakan", Kinematics::BedSlinger, false, (235.0, 235.0, 270.0), 260.0, 100.0, 250.0, 4_000.0, GcodeFlavor::Klipper, 4.5, 45.0, 0.2);

        // Comgrow
        add("Comgrow", "T300", Kinematics::BedSlinger, false, (300.0, 300.0, 350.0), 300.0, 100.0, 500.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Comgrow", "T500", Kinematics::BedSlinger, false, (500.0, 500.0, 500.0), 300.0, 80.0, 200.0, 2_500.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);

        // Creality
        add("Creality", "CR-10 SE", Kinematics::BedSlinger, false, (220.0, 220.0, 265.0), 300.0, 110.0, 600.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Creality", "CR-10 Smart Pro", Kinematics::BedSlinger, false, (300.0, 300.0, 400.0), 300.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "CR-M4", Kinematics::BedSlinger, false, (450.0, 450.0, 470.0), 300.0, 100.0, 160.0, 1_500.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "Ender-3 Neo", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 100.0, 120.0, 1_000.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);
        add("Creality", "Ender-3 S1", Kinematics::BedSlinger, false, (220.0, 220.0, 270.0), 260.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "Ender-3 S1 Pro", Kinematics::BedSlinger, false, (220.0, 220.0, 270.0), 300.0, 110.0, 160.0, 2_000.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "Ender-3 V2", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 100.0, 120.0, 1_000.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);
        add("Creality", "Ender-3 V3 CoreXZ", Kinematics::CoreXZ, false, (220.0, 220.0, 250.0), 300.0, 110.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "Ender-3 V3 KE", Kinematics::BedSlinger, false, (220.0, 220.0, 240.0), 300.0, 100.0, 500.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.2);
        add("Creality", "Ender-3 V3 Plus", Kinematics::CoreXZ, false, (300.0, 300.0, 330.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "Ender-3 V3 SE", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 260.0, 100.0, 250.0, 2_500.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "Ender-5 S1", Kinematics::CoreXY, false, (220.0, 220.0, 280.0), 300.0, 110.0, 250.0, 2_000.0, GcodeFlavor::Marlin, 0.8, 40.0, 0.2);
        add("Creality", "Hi Combo", Kinematics::BedSlinger, false, (260.0, 260.0, 300.0), 300.0, 100.0, 500.0, 12_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Creality", "K1", Kinematics::CoreXY, true, (220.0, 220.0, 250.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "K1 Max", Kinematics::CoreXY, true, (300.0, 300.0, 300.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "K1 SE", Kinematics::CoreXY, false, (220.0, 220.0, 250.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "K1C", Kinematics::CoreXY, true, (220.0, 220.0, 250.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "K2 Plus", Kinematics::CoreXY, true, (350.0, 350.0, 350.0), 350.0, 120.0, 600.0, 30_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Creality", "Sermoon D3 Pro", Kinematics::CoreXY, true, (290.0, 220.0, 300.0), 300.0, 120.0, 300.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);

        // Elegoo
        add("Elegoo", "Centauri", Kinematics::CoreXY, false, (256.0, 256.0, 256.0), 320.0, 110.0, 500.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Elegoo", "Centauri Carbon", Kinematics::CoreXY, true, (256.0, 256.0, 256.0), 320.0, 110.0, 500.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Elegoo", "Neptune 3 Max", Kinematics::BedSlinger, false, (420.0, 420.0, 500.0), 260.0, 100.0, 180.0, 1_500.0, GcodeFlavor::Marlin, 1.0, 40.0, 0.2);
        add("Elegoo", "Neptune 3 Plus", Kinematics::BedSlinger, false, (320.0, 320.0, 400.0), 260.0, 100.0, 180.0, 1_500.0, GcodeFlavor::Marlin, 1.0, 40.0, 0.2);
        add("Elegoo", "Neptune 3 Pro", Kinematics::BedSlinger, false, (225.0, 225.0, 280.0), 260.0, 100.0, 180.0, 1_500.0, GcodeFlavor::Marlin, 1.0, 40.0, 0.2);
        add("Elegoo", "Neptune 4", Kinematics::BedSlinger, false, (225.0, 225.0, 265.0), 300.0, 110.0, 500.0, 5_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.3);
        add("Elegoo", "Neptune 4 Max", Kinematics::BedSlinger, false, (420.0, 420.0, 480.0), 300.0, 85.0, 500.0, 3_500.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.3);
        add("Elegoo", "Neptune 4 Plus", Kinematics::BedSlinger, false, (320.0, 320.0, 385.0), 300.0, 110.0, 500.0, 4_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.3);
        add("Elegoo", "Neptune 4 Pro", Kinematics::BedSlinger, false, (225.0, 225.0, 265.0), 300.0, 110.0, 500.0, 5_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.3);
        add("Elegoo", "OrangeStorm Giga", Kinematics::CoreXY, false, (800.0, 800.0, 1000.0), 300.0, 100.0, 300.0, 5_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.4);

        // Flashforge
        add("Flashforge", "Adventurer 5M", Kinematics::CoreXY, false, (220.0, 220.0, 220.0), 280.0, 110.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Flashforge", "Adventurer 5M Pro", Kinematics::CoreXY, true, (220.0, 220.0, 220.0), 280.0, 110.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Flashforge", "AD5X", Kinematics::CoreXY, false, (220.0, 220.0, 220.0), 300.0, 110.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("Flashforge", "Creator Pro 2", Kinematics::IDEX, true, (200.0, 148.0, 150.0), 240.0, 120.0, 100.0, 1_000.0, GcodeFlavor::Marlin, 1.3, 30.0, 0.2);
        add("Flashforge", "Guider 3 Ultra", Kinematics::CoreXY, true, (330.0, 330.0, 600.0), 350.0, 120.0, 500.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.3);

        // Flsun (Delta)
        add("Flsun", "S1", Kinematics::Delta, true, (320.0, 320.0, 430.0), 350.0, 120.0, 1200.0, 40_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.4);
        add("Flsun", "Super Racer (SR)", Kinematics::Delta, false, (260.0, 260.0, 330.0), 260.0, 100.0, 200.0, 3_000.0, GcodeFlavor::Marlin, 4.5, 45.0, 0.3);
        add("Flsun", "T1 Pro", Kinematics::Delta, true, (260.0, 260.0, 330.0), 300.0, 110.0, 1000.0, 30_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.4);
        add("Flsun", "V400", Kinematics::Delta, false, (300.0, 300.0, 410.0), 300.0, 110.0, 400.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 45.0, 0.3);

        // Geeetech / Kingroon / Longer / Mingda
        add("Geeetech", "Mizar S", Kinematics::BedSlinger, false, (255.0, 255.0, 260.0), 260.0, 110.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 4.5, 40.0, 0.2);
        add("Kingroon", "KL-P1", Kinematics::CoreXY, true, (210.0, 210.0, 210.0), 300.0, 100.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.3);
        add("Kingroon", "KP3S Pro V2", Kinematics::BedSlinger, false, (200.0, 200.0, 200.0), 260.0, 100.0, 350.0, 8_000.0, GcodeFlavor::Klipper, 0.8, 40.0, 0.2);
        add("Longer", "LK5 Pro", Kinematics::BedSlinger, false, (300.0, 300.0, 400.0), 250.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);
        add("Mingda", "Magician X2", Kinematics::BedSlinger, false, (230.0, 230.0, 260.0), 260.0, 110.0, 200.0, 2_000.0, GcodeFlavor::Marlin, 1.0, 40.0, 0.2);

        // Phrozen / LulzBot
        add("LulzBot", "TAZ Workhorse", Kinematics::BedSlinger, false, (280.0, 280.0, 285.0), 290.0, 120.0, 200.0, 2_000.0, GcodeFlavor::Marlin, 1.0, 35.0, 0.2);
        add("Phrozen", "Arco", Kinematics::CoreXY, false, (300.0, 300.0, 300.0), 300.0, 100.0, 600.0, 30_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.3);

        // Prusa Research
        add("Prusa", "CORE One", Kinematics::CoreXY, true, (250.0, 220.0, 270.0), 290.0, 120.0, 500.0, 10_000.0, GcodeFlavor::Marlin, 0.7, 35.0, 0.2);
        add("Prusa", "MINI+", Kinematics::BedSlinger, false, (180.0, 180.0, 180.0), 280.0, 100.0, 250.0, 4_000.0, GcodeFlavor::Marlin, 2.5, 45.0, 0.2);
        add("Prusa", "MK3S+", Kinematics::BedSlinger, false, (250.0, 210.0, 210.0), 300.0, 120.0, 200.0, 1_500.0, GcodeFlavor::Marlin, 0.8, 35.0, 0.2);
        add("Prusa", "MK4", Kinematics::BedSlinger, false, (250.0, 210.0, 220.0), 290.0, 120.0, 350.0, 4_000.0, GcodeFlavor::Marlin, 0.7, 35.0, 0.2);
        add("Prusa", "MK4S", Kinematics::BedSlinger, false, (250.0, 210.0, 220.0), 290.0, 120.0, 400.0, 4_000.0, GcodeFlavor::Marlin, 0.7, 35.0, 0.2);
        add("Prusa", "XL", Kinematics::CoreXY, false, (360.0, 360.0, 360.0), 290.0, 120.0, 400.0, 7_000.0, GcodeFlavor::Marlin, 0.7, 35.0, 0.2);
        add("Prusa", "XL 5-Head", Kinematics::CoreXY, false, (360.0, 360.0, 360.0), 290.0, 120.0, 400.0, 7_000.0, GcodeFlavor::Marlin, 0.7, 35.0, 0.2);

        // QIDI Tech
        add("QIDI", "Plus4", Kinematics::CoreXY, true, (305.0, 305.0, 280.0), 370.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("QIDI", "Q1 Pro", Kinematics::CoreXY, true, (245.0, 245.0, 240.0), 350.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("QIDI", "X-Max 3", Kinematics::CoreXY, true, (325.0, 325.0, 315.0), 350.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("QIDI", "X-Plus 3", Kinematics::CoreXY, true, (280.0, 280.0, 270.0), 350.0, 120.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.4);
        add("QIDI", "X-Smart 3", Kinematics::CoreXY, true, (175.0, 180.0, 170.0), 280.0, 120.0, 500.0, 20_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.3);

        // Raise3D
        add("Raise3D", "E2 IDEX", Kinematics::IDEX, true, (330.0, 240.0, 240.0), 300.0, 110.0, 150.0, 2_000.0, GcodeFlavor::Marlin, 0.8, 35.0, 0.2);
        add("Raise3D", "Pro3 Plus HS", Kinematics::CoreXY, true, (300.0, 300.0, 605.0), 300.0, 120.0, 350.0, 10_000.0, GcodeFlavor::Marlin, 0.8, 35.0, 0.3);

        // RatRig
        add("RatRig", "V-Core 3.1 300", Kinematics::CoreXY, true, (300.0, 300.0, 300.0), 300.0, 120.0, 500.0, 12_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.4);
        add("RatRig", "V-Core 4 300", Kinematics::CoreXY, true, (300.0, 300.0, 300.0), 320.0, 120.0, 600.0, 18_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.4);
        add("RatRig", "V-Core 4 400", Kinematics::CoreXY, true, (400.0, 400.0, 400.0), 320.0, 120.0, 600.0, 15_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.4);
        add("RatRig", "V-Core 4 500", Kinematics::CoreXY, true, (500.0, 500.0, 500.0), 320.0, 120.0, 550.0, 12_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.4);
        add("RatRig", "V-Minion", Kinematics::BedSlinger, false, (180.0, 180.0, 180.0), 300.0, 110.0, 350.0, 8_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.3);

        // Snapmaker
        add("Snapmaker", "Artisan", Kinematics::BedSlinger, true, (400.0, 400.0, 400.0), 300.0, 110.0, 180.0, 2_000.0, GcodeFlavor::Marlin, 0.8, 35.0, 0.2);
        add("Snapmaker", "J1s IDEX", Kinematics::IDEX, true, (300.0, 200.0, 200.0), 300.0, 100.0, 350.0, 10_000.0, GcodeFlavor::Marlin, 0.8, 35.0, 0.3);

        // Sovol
        add("Sovol", "SV06", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 300.0, 100.0, 150.0, 2_000.0, GcodeFlavor::Marlin, 0.6, 40.0, 0.2);
        add("Sovol", "SV06 ACE", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 300.0, 100.0, 600.0, 20_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Sovol", "SV06 Plus", Kinematics::BedSlinger, false, (300.0, 300.0, 340.0), 300.0, 100.0, 180.0, 2_000.0, GcodeFlavor::Marlin, 0.6, 40.0, 0.2);
        add("Sovol", "SV07 Plus", Kinematics::BedSlinger, false, (300.0, 300.0, 350.0), 300.0, 100.0, 500.0, 12_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.3);
        add("Sovol", "SV08", Kinematics::CoreXY, false, (350.0, 350.0, 345.0), 300.0, 100.0, 700.0, 40_000.0, GcodeFlavor::Klipper, 0.6, 40.0, 0.4);
        add("Sovol", "Zero", Kinematics::CoreXY, true, (152.0, 152.0, 152.0), 350.0, 120.0, 1200.0, 40_000.0, GcodeFlavor::Klipper, 0.5, 40.0, 0.3);

        // Tronxy / TwoTrees / Ultimaker / Voxelab
        add("Tronxy", "X5SA Pro", Kinematics::CoreXY, false, (330.0, 330.0, 400.0), 260.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);
        add("TwoTrees", "SK1 CoreXY", Kinematics::CoreXY, false, (256.0, 256.0, 256.0), 300.0, 100.0, 500.0, 15_000.0, GcodeFlavor::Klipper, 0.8, 35.0, 0.3);
        add("TwoTrees", "SP-5 CoreXY", Kinematics::CoreXY, false, (300.0, 300.0, 330.0), 260.0, 100.0, 200.0, 3_000.0, GcodeFlavor::Marlin, 4.5, 40.0, 0.2);
        add("Ultimaker", "S5", Kinematics::CoreXY, true, (330.0, 240.0, 300.0), 280.0, 140.0, 200.0, 3_000.0, GcodeFlavor::Marlin, 6.5, 25.0, 0.2);
        add("Ultimaker", "S7", Kinematics::CoreXY, true, (330.0, 240.0, 300.0), 280.0, 140.0, 250.0, 4_000.0, GcodeFlavor::Marlin, 6.5, 25.0, 0.2);
        add("Voxelab", "Aquila X3", Kinematics::BedSlinger, false, (220.0, 220.0, 250.0), 250.0, 100.0, 150.0, 1_500.0, GcodeFlavor::Marlin, 5.0, 45.0, 0.2);

        // Voron Design
        add("Voron", "2.4 R2 250", Kinematics::CoreXY, true, (250.0, 250.0, 230.0), 300.0, 120.0, 550.0, 14_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "2.4 R2 300", Kinematics::CoreXY, true, (300.0, 300.0, 280.0), 300.0, 120.0, 500.0, 12_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "2.4 R2 350", Kinematics::CoreXY, true, (350.0, 350.0, 330.0), 300.0, 120.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "Switchwire", Kinematics::CoreXZ, true, (250.0, 210.0, 240.0), 300.0, 120.0, 400.0, 8_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.3);
        add("Voron", "Trident 250", Kinematics::CoreXY, true, (250.0, 250.0, 250.0), 300.0, 120.0, 550.0, 14_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "Trident 300", Kinematics::CoreXY, true, (300.0, 300.0, 250.0), 300.0, 120.0, 500.0, 12_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "Trident 350", Kinematics::CoreXY, true, (350.0, 350.0, 250.0), 300.0, 120.0, 500.0, 10_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.4);
        add("Voron", "V0.2", Kinematics::CoreXY, true, (120.0, 120.0, 120.0), 300.0, 110.0, 450.0, 15_000.0, GcodeFlavor::Klipper, 0.5, 35.0, 0.3);

        // Enforce strict alphabetical ordering (case-insensitive)
        list.sort_by(|a, b| {
            a.display_name()
                .to_ascii_lowercase()
                .cmp(&b.display_name().to_ascii_lowercase())
        });
        list
    }
}

/// Material and extrusion behavior of a filament spool (OrcaSlicer Material Settings parity).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilamentProfile {
    // Basic Info & Thermal
    pub vendor: String,
    pub name: String,
    pub material: String,
    pub needs_enclosure: bool,
    pub abrasive: bool,
    pub color: [u8; 3],
    pub diameter_mm: f32,
    pub density_g_cm3: f32,
    pub cost_per_kg: f32,
    pub nozzle_temp: f32,
    pub first_layer_nozzle_temp: f32,
    pub recommended_nozzle_min: f32,
    pub recommended_nozzle_max: f32,
    pub bed_temp: f32,
    pub first_layer_bed_temp: f32,
    pub chamber_temp: f32,
    pub softening_temp: f32,
    pub idle_temp: f32,
    pub flow_ratio: f32,
    pub max_volumetric_speed: f32,
    pub pressure_advance_enabled: bool,
    pub pressure_advance: f32,
    pub shrinkage_xy_pct: f32,
    pub shrinkage_z_pct: f32,
    // Cooling
    pub fan_percent: f32,
    pub min_fan_speed_pct: f32,
    pub fan_min_layer_time_s: f32,
    pub fan_max_layer_time_s: f32,
    pub no_cooling_first_layers: usize,
    pub full_fan_speed_at_layer: usize,
    pub keep_fan_always_on: bool,
    pub slow_down_for_layer_cooling: bool,
    pub slow_down_min_speed: f32,
    pub overhang_fan_speed_pct: f32,
    pub aux_part_fan_pct: f32,
    pub exhaust_fan_pct: f32,
    // Setting Overrides (per-filament retraction / Z-hop / wipe overrides)
    pub override_retraction: bool,
    pub retraction_length_override: f32,
    pub retraction_speed_override: f32,
    pub deretraction_speed_override: f32,
    pub z_hop_override: f32,
    pub wipe_distance_override: f32,
    // Multimaterial
    pub minimal_purge_on_wipe_tower: f32,
    pub cooling_moves: usize,
    pub ramming_volume_mm3: f32,
    // Filament G-code
    pub filament_start_gcode: String,
    pub filament_end_gcode: String,
}

impl FilamentProfile {
    pub fn display_name(&self) -> String {
        format!("{} {}", self.vendor, self.name)
    }

    /// Returns the factory default preset matching `vendor` and `name`.
    pub fn default_for(vendor: &str, name: &str) -> Option<Self> {
        Self::presets()
            .into_iter()
            .find(|p| p.vendor == vendor && p.name == name)
    }

    /// Returns true if any user-editable material parameter differs from `other`.
    pub fn differs_from(&self, other: &Self) -> bool {
        (self.nozzle_temp - other.nozzle_temp).abs() > 0.05
            || (self.first_layer_nozzle_temp - other.first_layer_nozzle_temp).abs() > 0.05
            || (self.bed_temp - other.bed_temp).abs() > 0.05
            || (self.first_layer_bed_temp - other.first_layer_bed_temp).abs() > 0.05
            || (self.chamber_temp - other.chamber_temp).abs() > 0.05
            || (self.softening_temp - other.softening_temp).abs() > 0.05
            || (self.idle_temp - other.idle_temp).abs() > 0.05
            || (self.flow_ratio - other.flow_ratio).abs() > 0.0005
            || (self.max_volumetric_speed - other.max_volumetric_speed).abs() > 0.05
            || (self.fan_percent - other.fan_percent).abs() > 0.05
            || (self.min_fan_speed_pct - other.min_fan_speed_pct).abs() > 0.05
            || (self.overhang_fan_speed_pct - other.overhang_fan_speed_pct).abs() > 0.05
            || (self.aux_part_fan_pct - other.aux_part_fan_pct).abs() > 0.05
            || (self.exhaust_fan_pct - other.exhaust_fan_pct).abs() > 0.05
            || self.no_cooling_first_layers != other.no_cooling_first_layers
            || self.full_fan_speed_at_layer != other.full_fan_speed_at_layer
            || self.keep_fan_always_on != other.keep_fan_always_on
            || self.slow_down_for_layer_cooling != other.slow_down_for_layer_cooling
            || self.pressure_advance_enabled != other.pressure_advance_enabled
            || (self.pressure_advance - other.pressure_advance).abs() > 0.0002
            || (self.shrinkage_xy_pct - other.shrinkage_xy_pct).abs() > 0.005
            || (self.shrinkage_z_pct - other.shrinkage_z_pct).abs() > 0.005
            || self.override_retraction != other.override_retraction
            || (self.retraction_length_override - other.retraction_length_override).abs() > 0.01
            || self.filament_start_gcode != other.filament_start_gcode
            || self.filament_end_gcode != other.filament_end_gcode
    }

    /// Comprehensive alphabetically sorted database of 155 real-world filaments across brands.
    pub fn presets() -> Vec<Self> {
        let mut list = Vec::with_capacity(160);
        let mut add = |vendor: &str,
                       name: &str,
                       material: &str,
                       enclosed: bool,
                       abrasive: bool,
                       color: [u8; 3],
                       density: f32,
                       cost: f32,
                       nozzle: f32,
                       bed: f32,
                       flow: f32,
                       vol: f32,
                       fan: f32,
                       pa: f32,
                       shrink: f32| {
            let mat = material.to_ascii_uppercase();
            let is_tpu = mat.contains("TPU") || mat.contains("TPE");
            let is_pla = mat.starts_with("PLA");
            let is_petg = mat.starts_with("PETG");
            let is_abs_asa = mat.starts_with("ABS") || mat.starts_with("ASA");
            let is_pa = mat.starts_with("PA");
            let is_pc = mat.starts_with("PC");
            let is_pps = mat.starts_with("PPS");
            let is_pet_cf = mat.starts_with("PET-CF");

            let softening_temp = if is_pps {
                180.0
            } else if is_pc {
                130.0
            } else if is_pa {
                110.0
            } else if mat.starts_with("ASA") {
                100.0
            } else if is_abs_asa {
                95.0
            } else if is_pet_cf {
                85.0
            } else if is_petg {
                75.0
            } else if is_tpu {
                45.0
            } else {
                55.0
            };

            let chamber_temp = if is_pps {
                65.0
            } else if is_pa || is_pc || is_pet_cf {
                55.0
            } else if is_abs_asa {
                50.0
            } else if is_petg {
                30.0
            } else {
                0.0
            };

            let shrinkage_z_pct = if is_abs_asa || is_pc { 99.7 } else { 100.0 };

            let (min_fan, no_cool_layers, full_fan_layer, keep_on, slow_min, overhang_fan, aux_fan, exhaust_fan) =
                if is_pla {
                    ((fan * 0.65).round(), 1, 3, true, 20.0, 100.0, 70.0, 70.0)
                } else if is_petg {
                    ((fan * 0.45).round(), 3, 5, true, 18.0, 80.0, 20.0, 50.0)
                } else if is_tpu {
                    ((fan * 0.5).round(), 2, 4, true, 12.0, 80.0, 0.0, 50.0)
                } else if is_abs_asa {
                    (10.0, 4, 6, false, 10.0, 50.0, 0.0, 20.0)
                } else if is_pa || is_pc || is_pps || is_pet_cf {
                    (0.0, 4, 6, false, 10.0, 35.0, 0.0, 15.0)
                } else {
                    ((fan * 0.6).round(), 1, 3, true, 15.0, 90.0, 40.0, 50.0)
                };

            let (fan_min_t, fan_max_t) = if is_pla {
                (10.0, 60.0)
            } else if is_petg || is_tpu {
                (15.0, 45.0)
            } else {
                (20.0, 45.0)
            };

            list.push(Self {
                vendor: vendor.to_string(),
                name: name.to_string(),
                material: material.to_string(),
                needs_enclosure: enclosed,
                abrasive,
                color,
                diameter_mm: 1.75,
                density_g_cm3: density,
                cost_per_kg: cost,
                nozzle_temp: nozzle,
                first_layer_nozzle_temp: (nozzle + 5.0).min(340.0),
                recommended_nozzle_min: (nozzle - 15.0).max(175.0),
                recommended_nozzle_max: (nozzle + 20.0).min(360.0),
                bed_temp: bed,
                first_layer_bed_temp: bed,
                chamber_temp,
                softening_temp,
                idle_temp: 0.0,
                flow_ratio: flow,
                max_volumetric_speed: vol,
                pressure_advance_enabled: pa > 0.0001,
                pressure_advance: pa,
                shrinkage_xy_pct: shrink,
                shrinkage_z_pct,
                fan_percent: fan,
                min_fan_speed_pct: min_fan,
                fan_min_layer_time_s: fan_min_t,
                fan_max_layer_time_s: fan_max_t,
                no_cooling_first_layers: no_cool_layers,
                full_fan_speed_at_layer: full_fan_layer,
                keep_fan_always_on: keep_on,
                slow_down_for_layer_cooling: true,
                slow_down_min_speed: slow_min,
                overhang_fan_speed_pct: overhang_fan,
                aux_part_fan_pct: aux_fan,
                exhaust_fan_pct: exhaust_fan,
                override_retraction: is_tpu,
                retraction_length_override: if is_tpu { 0.4 } else { 0.8 },
                retraction_speed_override: if is_tpu { 20.0 } else { 35.0 },
                deretraction_speed_override: if is_tpu { 20.0 } else { 35.0 },
                z_hop_override: if is_tpu { 0.0 } else { 0.4 },
                wipe_distance_override: if is_tpu { 0.0 } else { 2.0 },
                minimal_purge_on_wipe_tower: if abrasive || is_petg { 25.0 } else { 15.0 },
                cooling_moves: if is_petg || is_abs_asa || is_pa { 2 } else { 1 },
                ramming_volume_mm3: 10.0,
                filament_start_gcode: "; Filament start G-code".to_string(),
                filament_end_gcode: "; Filament end G-code".to_string(),
            });
        };

        // 3DJake
        add("3DJake", "ecoPLA", "PLA", false, false, [56, 189, 248], 1.24, 24.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("3DJake", "ecoPLA Matt", "PLA", false, false, [148, 163, 184], 1.31, 26.0, 215.0, 60.0, 0.98, 16.0, 100.0, 0.022, 100.0);
        add("3DJake", "PETG", "PETG", false, false, [34, 197, 94], 1.27, 26.0, 240.0, 75.0, 0.95, 13.0, 45.0, 0.034, 99.8);
        add("3DJake", "TPU A95", "TPU", false, false, [168, 85, 247], 1.21, 34.0, 225.0, 45.0, 1.00, 3.8, 60.0, 0.000, 100.0);

        // Anycubic
        add("Anycubic", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 26.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Anycubic", "High Speed PLA", "PLA", false, false, [59, 130, 246], 1.24, 19.0, 215.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("Anycubic", "PETG", "PETG", false, false, [16, 185, 129], 1.27, 19.0, 240.0, 75.0, 0.95, 14.0, 45.0, 0.032, 99.8);
        add("Anycubic", "PLA+", "PLA", false, false, [96, 165, 250], 1.24, 18.0, 215.0, 60.0, 0.98, 19.0, 100.0, 0.020, 100.0);
        add("Anycubic", "PLA Matte", "PLA", false, false, [148, 163, 184], 1.30, 20.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.022, 100.0);

        // Bambu
        add("Bambu", "ABS", "ABS", true, false, [245, 158, 11], 1.05, 25.0, 270.0, 95.0, 0.95, 16.0, 25.0, 0.024, 99.4);
        add("Bambu", "ABS-GF", "ABS-GF", true, true, [100, 116, 139], 1.15, 32.0, 265.0, 100.0, 0.95, 15.0, 25.0, 0.024, 99.6);
        add("Bambu", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 30.0, 265.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Bambu", "ASA-Aero", "ASA", true, false, [244, 114, 182], 0.95, 42.0, 255.0, 100.0, 0.72, 10.0, 15.0, 0.030, 99.6);
        add("Bambu", "PA6-CF", "PA-CF", true, true, [52, 60, 74], 1.16, 85.0, 290.0, 100.0, 0.95, 10.0, 15.0, 0.028, 99.7);
        add("Bambu", "PAHT-CF", "PA-CF", true, true, [58, 68, 82], 1.16, 95.0, 290.0, 100.0, 0.95, 11.0, 15.0, 0.028, 99.7);
        add("Bambu", "PC", "PC", true, false, [226, 232, 240], 1.20, 42.0, 275.0, 105.0, 0.94, 12.0, 15.0, 0.028, 99.4);
        add("Bambu", "PET-CF", "PET-CF", true, true, [71, 85, 105], 1.32, 80.0, 290.0, 100.0, 0.95, 11.0, 20.0, 0.028, 99.8);
        add("Bambu", "PETG Basic", "PETG", false, false, [20, 184, 166], 1.27, 24.0, 255.0, 70.0, 0.95, 13.0, 45.0, 0.032, 99.8);
        add("Bambu", "PETG-CF", "PETG-CF", false, true, [51, 65, 85], 1.29, 34.0, 255.0, 75.0, 0.95, 12.0, 35.0, 0.030, 99.9);
        add("Bambu", "PETG HF", "PETG", false, false, [16, 185, 129], 1.28, 25.0, 240.0, 70.0, 0.96, 21.0, 50.0, 0.030, 99.8);
        add("Bambu", "PETG Translucent", "PETG", false, false, [94, 234, 212], 1.27, 26.0, 255.0, 70.0, 0.96, 10.0, 35.0, 0.034, 99.8);
        add("Bambu", "PLA Aero", "PLA", false, false, [186, 230, 253], 0.85, 42.0, 245.0, 55.0, 0.65, 10.0, 80.0, 0.028, 100.0);
        add("Bambu", "PLA Basic", "PLA", false, false, [56, 189, 248], 1.24, 24.0, 220.0, 55.0, 0.98, 21.0, 100.0, 0.020, 100.0);
        add("Bambu", "PLA-CF", "PLA-CF", false, true, [71, 85, 105], 1.22, 34.0, 225.0, 55.0, 0.96, 15.0, 100.0, 0.022, 100.0);
        add("Bambu", "PLA Glow", "PLA", false, true, [163, 230, 53], 1.28, 30.0, 220.0, 55.0, 0.98, 15.0, 100.0, 0.022, 100.0);
        add("Bambu", "PLA Matte", "PLA", false, false, [148, 163, 184], 1.32, 24.0, 220.0, 55.0, 0.98, 22.0, 100.0, 0.022, 100.0);
        add("Bambu", "PLA Silk+", "PLA", false, false, [244, 114, 182], 1.25, 28.0, 230.0, 55.0, 0.98, 12.0, 100.0, 0.024, 100.0);
        add("Bambu", "PLA Tough", "PLA", false, false, [37, 99, 235], 1.23, 28.0, 220.0, 55.0, 0.98, 19.0, 100.0, 0.020, 100.0);
        add("Bambu", "PPS-CF", "PPS-CF", true, true, [45, 52, 64], 1.35, 130.0, 325.0, 115.0, 0.95, 8.0, 10.0, 0.030, 99.8);
        add("Bambu", "Support for PLA/PETG", "Support", false, false, [241, 245, 249], 1.24, 38.0, 220.0, 55.0, 0.98, 12.0, 100.0, 0.022, 100.0);
        add("Bambu", "TPU 95A HF", "TPU", false, false, [192, 132, 252], 1.21, 38.0, 230.0, 40.0, 1.00, 11.0, 60.0, 0.000, 100.0);

        // ColorFabb
        add("ColorFabb", "nGen", "PETG", false, false, [45, 212, 191], 1.20, 42.0, 235.0, 80.0, 0.96, 13.0, 40.0, 0.032, 99.8);
        add("ColorFabb", "PLA/PHA", "PLA", false, false, [96, 165, 250], 1.24, 38.0, 210.0, 60.0, 0.98, 16.0, 100.0, 0.020, 100.0);
        add("ColorFabb", "VarioShore TPU", "TPU", false, false, [192, 132, 252], 1.18, 54.0, 220.0, 45.0, 0.70, 4.0, 50.0, 0.000, 100.0);
        add("ColorFabb", "XT-CF20", "PETG-CF", false, true, [64, 72, 86], 1.35, 65.0, 255.0, 80.0, 0.95, 10.0, 30.0, 0.030, 99.9);

        // Creality
        add("Creality", "CR-ABS", "ABS", true, false, [245, 158, 11], 1.05, 21.0, 255.0, 100.0, 0.95, 16.0, 25.0, 0.025, 99.4);
        add("Creality", "CR-PETG", "PETG", false, false, [34, 197, 94], 1.27, 20.0, 240.0, 75.0, 0.95, 14.0, 45.0, 0.034, 99.8);
        add("Creality", "Hyper ABS", "ABS", true, false, [251, 191, 36], 1.05, 24.0, 260.0, 100.0, 0.95, 22.0, 25.0, 0.024, 99.4);
        add("Creality", "Hyper PETG", "PETG", false, false, [16, 185, 129], 1.27, 22.0, 245.0, 75.0, 0.96, 20.0, 50.0, 0.030, 99.8);
        add("Creality", "Hyper PLA", "PLA", false, false, [56, 189, 248], 1.25, 22.0, 220.0, 55.0, 0.98, 25.0, 100.0, 0.018, 100.0);
        add("Creality", "Hyper PLA-CF", "PLA-CF", false, true, [71, 85, 105], 1.22, 32.0, 225.0, 55.0, 0.96, 16.0, 100.0, 0.022, 100.0);

        // Elegoo
        add("Elegoo", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 24.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Elegoo", "PLA+", "PLA", false, false, [59, 130, 246], 1.24, 16.0, 215.0, 60.0, 0.98, 20.0, 100.0, 0.020, 100.0);
        add("Elegoo", "PLA Matte", "PLA", false, false, [148, 163, 184], 1.30, 17.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.022, 100.0);
        add("Elegoo", "Rapid PETG", "PETG", false, false, [16, 185, 129], 1.27, 17.0, 240.0, 75.0, 0.95, 20.0, 50.0, 0.030, 99.8);
        add("Elegoo", "Rapid PLA+", "PLA", false, false, [96, 165, 250], 1.24, 18.0, 220.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("Elegoo", "TPU 95A", "TPU", false, false, [168, 85, 247], 1.21, 25.0, 225.0, 45.0, 1.00, 4.0, 60.0, 0.000, 100.0);

        // Eryone
        add("Eryone", "ASA", "ASA", true, false, [244, 63, 94], 1.07, 25.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Eryone", "PETG Matte", "PETG", false, false, [16, 163, 127], 1.27, 21.0, 240.0, 75.0, 0.96, 14.0, 45.0, 0.034, 99.8);
        add("Eryone", "PLA+ High Speed", "PLA", false, false, [99, 102, 241], 1.24, 20.0, 215.0, 60.0, 0.98, 22.0, 100.0, 0.020, 100.0);
        add("Eryone", "PLA Silk Dual-Color", "PLA", false, false, [244, 114, 182], 1.25, 24.0, 220.0, 60.0, 0.98, 12.0, 100.0, 0.024, 100.0);

        // eSUN
        add("eSUN", "ABS+", "ABS", true, false, [245, 158, 11], 1.06, 22.0, 255.0, 100.0, 0.95, 16.0, 25.0, 0.025, 99.4);
        add("eSUN", "eASA", "ASA", true, false, [236, 72, 153], 1.07, 28.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("eSUN", "ePA-CF", "PA-CF", true, true, [64, 72, 86], 1.24, 64.0, 285.0, 90.0, 0.95, 10.0, 15.0, 0.028, 99.6);
        add("eSUN", "ePETG+ HS", "PETG", false, false, [34, 197, 94], 1.27, 20.0, 245.0, 75.0, 0.95, 17.0, 45.0, 0.032, 99.8);
        add("eSUN", "ePLA-Matte", "PLA", false, false, [148, 163, 184], 1.31, 21.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.022, 100.0);
        add("eSUN", "ePLA-Silk", "PLA", false, false, [244, 114, 182], 1.25, 24.0, 215.0, 60.0, 0.98, 12.0, 100.0, 0.024, 100.0);
        add("eSUN", "PLA+", "PLA", false, false, [96, 165, 250], 1.23, 21.0, 215.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("eSUN", "PLA+ High Speed", "PLA", false, false, [56, 189, 248], 1.23, 23.0, 220.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("eSUN", "TPU 95A", "TPU", false, false, [168, 85, 247], 1.21, 29.0, 225.0, 45.0, 1.00, 3.8, 60.0, 0.000, 100.0);

        // Fiberlogy
        add("Fiberlogy", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 36.0, 260.0, 100.0, 0.95, 15.0, 20.0, 0.026, 99.5);
        add("Fiberlogy", "Easy PET-G", "PETG", false, false, [34, 197, 94], 1.27, 29.0, 240.0, 80.0, 0.95, 14.0, 45.0, 0.032, 99.8);
        add("Fiberlogy", "Easy PLA", "PLA", false, false, [56, 189, 248], 1.24, 28.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Fiberlogy", "FiberFlex 40D", "TPU", false, false, [192, 132, 252], 1.16, 44.0, 220.0, 50.0, 1.00, 4.0, 50.0, 0.000, 100.0);
        add("Fiberlogy", "Impact PLA", "PLA", false, false, [37, 99, 235], 1.24, 34.0, 225.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Fiberlogy", "Nylon PA12+CF15", "PA-CF", true, true, [58, 68, 82], 1.18, 95.0, 275.0, 95.0, 0.95, 10.0, 15.0, 0.028, 99.7);

        // Fillamentum
        add("Fillamentum", "ASA Extrafill", "ASA", true, false, [244, 63, 94], 1.07, 38.0, 255.0, 100.0, 0.95, 15.0, 20.0, 0.026, 99.5);
        add("Fillamentum", "CPE HG100", "PETG", false, false, [20, 184, 166], 1.25, 42.0, 260.0, 80.0, 0.95, 12.0, 35.0, 0.032, 99.8);
        add("Fillamentum", "PLA Extrafill", "PLA", false, false, [99, 102, 241], 1.24, 34.0, 210.0, 60.0, 0.98, 17.0, 100.0, 0.020, 100.0);

        // Flashforge
        add("Flashforge", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 29.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Flashforge", "PETG Pro", "PETG", false, false, [16, 185, 129], 1.27, 24.0, 245.0, 75.0, 0.95, 16.0, 45.0, 0.032, 99.8);
        add("Flashforge", "PLA Pro", "PLA", false, false, [56, 189, 248], 1.24, 24.0, 215.0, 60.0, 0.98, 20.0, 100.0, 0.020, 100.0);

        // FormFutura
        add("FormFutura", "ApolloX ASA", "ASA", true, false, [244, 63, 94], 1.07, 40.0, 255.0, 95.0, 0.95, 15.0, 20.0, 0.026, 99.5);
        add("FormFutura", "HDglass PETG", "PETG", false, false, [94, 234, 212], 1.27, 36.0, 235.0, 75.0, 0.96, 12.0, 40.0, 0.034, 99.8);
        add("FormFutura", "Tough PLA", "PLA", false, false, [59, 130, 246], 1.24, 32.0, 215.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);

        // Geeetech
        add("Geeetech", "PETG", "PETG", false, false, [34, 197, 94], 1.27, 17.0, 240.0, 75.0, 0.95, 13.0, 45.0, 0.034, 99.8);
        add("Geeetech", "PLA", "PLA", false, false, [79, 156, 249], 1.24, 16.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Geeetech", "PLA Silk", "PLA", false, false, [244, 114, 182], 1.25, 20.0, 215.0, 60.0, 0.98, 12.0, 100.0, 0.024, 100.0);

        // Generic
        add("Generic", "ABS", "ABS", true, false, [245, 158, 11], 1.04, 24.0, 260.0, 100.0, 0.94, 16.0, 25.0, 0.025, 99.3);
        add("Generic", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 29.0, 265.0, 100.0, 0.95, 16.0, 20.0, 0.028, 99.5);
        add("Generic", "HIPS (Support)", "HIPS", true, false, [203, 213, 225], 1.04, 28.0, 245.0, 100.0, 0.95, 14.0, 20.0, 0.028, 99.5);
        add("Generic", "PA (Nylon)", "PA", true, false, [148, 163, 184], 1.14, 52.0, 275.0, 90.0, 0.95, 10.0, 15.0, 0.030, 99.4);
        add("Generic", "PA6-CF (Nylon CF)", "PA-CF", true, true, [64, 72, 86], 1.16, 68.0, 285.0, 95.0, 0.95, 10.0, 15.0, 0.028, 99.6);
        add("Generic", "PC (Polycarbonate)", "PC", true, false, [226, 232, 240], 1.20, 42.0, 280.0, 110.0, 0.94, 10.0, 15.0, 0.030, 99.4);
        add("Generic", "PC-CF", "PC-CF", true, true, [71, 85, 105], 1.24, 62.0, 285.0, 110.0, 0.95, 10.0, 15.0, 0.028, 99.7);
        add("Generic", "PETG", "PETG", false, false, [34, 197, 94], 1.27, 22.0, 245.0, 75.0, 0.95, 12.0, 45.0, 0.035, 99.8);
        add("Generic", "PETG-CF", "PETG-CF", false, true, [51, 65, 85], 1.29, 36.0, 255.0, 80.0, 0.95, 11.0, 35.0, 0.032, 99.9);
        add("Generic", "PLA", "PLA", false, false, [79, 156, 249], 1.24, 20.0, 215.0, 60.0, 0.98, 21.0, 100.0, 0.020, 100.0);
        add("Generic", "PLA-CF", "PLA-CF", false, true, [71, 85, 105], 1.22, 34.0, 225.0, 60.0, 0.96, 14.0, 100.0, 0.022, 100.0);
        add("Generic", "PLA High Speed", "PLA", false, false, [56, 189, 248], 1.24, 22.0, 220.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("Generic", "PLA Matte", "PLA", false, false, [148, 163, 184], 1.31, 22.0, 215.0, 60.0, 0.98, 18.0, 100.0, 0.022, 100.0);
        add("Generic", "PLA Silk", "PLA", false, false, [244, 114, 182], 1.25, 25.0, 220.0, 60.0, 0.98, 12.0, 100.0, 0.024, 100.0);
        add("Generic", "PP (Polypropylene)", "PP", true, false, [226, 232, 240], 0.90, 48.0, 235.0, 85.0, 0.96, 10.0, 30.0, 0.035, 98.8);
        add("Generic", "PVA (Water Soluble)", "PVA", false, false, [253, 224, 71], 1.23, 65.0, 210.0, 55.0, 0.98, 6.0, 80.0, 0.030, 100.0);
        add("Generic", "TPU 85A Soft", "TPU", false, false, [216, 180, 254], 1.19, 40.0, 220.0, 40.0, 1.02, 2.4, 50.0, 0.000, 100.0);
        add("Generic", "TPU 95A", "TPU", false, false, [168, 85, 247], 1.21, 32.0, 225.0, 45.0, 1.00, 3.6, 60.0, 0.000, 100.0);
        add("Generic", "TPU 98A", "TPU", false, false, [192, 132, 252], 1.22, 34.0, 230.0, 45.0, 1.00, 6.0, 60.0, 0.000, 100.0);
        add("Generic", "Wood PLA", "PLA", false, true, [180, 130, 86], 1.18, 28.0, 205.0, 55.0, 0.96, 10.0, 100.0, 0.025, 100.0);

        // Hatchbox
        add("Hatchbox", "ABS", "ABS", true, false, [245, 158, 11], 1.05, 25.0, 245.0, 100.0, 0.95, 15.0, 25.0, 0.025, 99.4);
        add("Hatchbox", "PETG", "PETG", false, false, [34, 197, 94], 1.27, 25.0, 245.0, 75.0, 0.95, 13.0, 45.0, 0.034, 99.8);
        add("Hatchbox", "PLA", "PLA", false, false, [59, 130, 246], 1.24, 24.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Hatchbox", "TPU 95A", "TPU", false, false, [168, 85, 247], 1.21, 34.0, 225.0, 45.0, 1.00, 3.8, 60.0, 0.000, 100.0);

        // MatterHackers / NinjaTek
        add("MatterHackers", "Build PLA", "PLA", false, false, [56, 189, 248], 1.24, 22.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("MatterHackers", "PRO PETG", "PETG", false, false, [16, 185, 129], 1.27, 42.0, 245.0, 75.0, 0.95, 14.0, 45.0, 0.032, 99.8);
        add("NinjaTek", "Cheetah TPU 95A", "TPU", false, false, [234, 179, 8], 1.22, 62.0, 235.0, 45.0, 1.00, 6.5, 60.0, 0.000, 100.0);
        add("NinjaTek", "NinjaFlex TPU 85A", "TPU", false, false, [216, 180, 254], 1.19, 68.0, 230.0, 45.0, 1.02, 2.5, 50.0, 0.000, 100.0);

        // Overture
        add("Overture", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 29.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Overture", "High Speed PLA", "PLA", false, false, [129, 140, 248], 1.24, 19.0, 220.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("Overture", "High Speed TPU", "TPU", false, false, [192, 132, 252], 1.21, 30.0, 225.0, 45.0, 1.00, 8.0, 60.0, 0.000, 100.0);
        add("Overture", "PETG", "PETG", false, false, [52, 211, 153], 1.27, 20.0, 240.0, 80.0, 0.95, 13.0, 45.0, 0.034, 99.8);
        add("Overture", "PLA Matte", "PLA", false, false, [148, 163, 184], 1.31, 21.0, 210.0, 60.0, 0.98, 17.0, 100.0, 0.022, 100.0);
        add("Overture", "PLA Professional", "PLA", false, false, [59, 130, 246], 1.24, 22.0, 215.0, 60.0, 0.98, 19.0, 100.0, 0.020, 100.0);

        // Polymaker / Panchroma
        add("Polymaker", "PA12-CF", "PA-CF", true, true, [78, 86, 98], 1.14, 74.0, 280.0, 90.0, 0.95, 11.0, 15.0, 0.028, 99.7);
        add("Polymaker", "PA6-CF", "PA-CF", true, true, [58, 68, 82], 1.16, 78.0, 290.0, 95.0, 0.95, 10.0, 15.0, 0.028, 99.7);
        add("Polymaker", "PolyFlex TPU95", "TPU", false, false, [168, 85, 247], 1.21, 38.0, 225.0, 45.0, 1.00, 4.0, 60.0, 0.000, 100.0);
        add("Polymaker", "PolyLite ABS", "ABS", true, false, [251, 191, 36], 1.05, 25.0, 255.0, 100.0, 0.94, 18.0, 25.0, 0.024, 99.4);
        add("Polymaker", "PolyLite ASA", "ASA", true, false, [244, 63, 94], 1.07, 32.0, 260.0, 100.0, 0.95, 17.0, 20.0, 0.026, 99.5);
        add("Polymaker", "PolyLite PC", "PC", true, false, [226, 232, 240], 1.19, 44.0, 270.0, 105.0, 0.94, 12.0, 15.0, 0.028, 99.4);
        add("Polymaker", "PolyLite PETG", "PETG", false, false, [45, 212, 191], 1.25, 23.0, 240.0, 75.0, 0.96, 14.0, 45.0, 0.032, 99.8);
        add("Polymaker", "PolyLite PLA Pro", "PLA", false, false, [56, 189, 248], 1.24, 25.0, 215.0, 60.0, 0.98, 21.0, 100.0, 0.020, 100.0);
        add("Polymaker", "PolyMax PLA", "PLA", false, false, [37, 99, 235], 1.22, 34.0, 215.0, 60.0, 0.98, 19.0, 100.0, 0.020, 100.0);
        add("Polymaker", "PolySonic PLA", "PLA", false, false, [99, 102, 241], 1.24, 26.0, 225.0, 60.0, 0.98, 28.0, 100.0, 0.016, 100.0);
        add("Polymaker", "PolyTerra PLA", "PLA", false, false, [52, 211, 153], 1.31, 22.0, 210.0, 55.0, 0.97, 16.0, 100.0, 0.022, 100.0);

        // Prusament
        add("Prusament", "ASA", "ASA", true, false, [249, 115, 22], 1.07, 35.0, 260.0, 105.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Prusament", "PC Blend", "PC", true, false, [226, 232, 240], 1.22, 50.0, 275.0, 110.0, 0.95, 12.0, 20.0, 0.028, 99.5);
        add("Prusament", "PC Blend Carbon Fiber", "PC-CF", true, true, [64, 72, 86], 1.25, 75.0, 285.0, 110.0, 0.95, 11.0, 20.0, 0.028, 99.8);
        add("Prusament", "PETG", "PETG", false, false, [234, 88, 12], 1.27, 30.0, 245.0, 80.0, 0.95, 13.0, 40.0, 0.035, 99.8);
        add("Prusament", "PETG Carbon Fiber", "PETG-CF", false, true, [51, 65, 85], 1.29, 48.0, 255.0, 80.0, 0.95, 11.0, 35.0, 0.032, 99.9);
        add("Prusament", "PLA", "PLA", false, false, [249, 115, 22], 1.24, 30.0, 215.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Prusament", "PVB", "PVB", false, false, [94, 234, 212], 1.10, 36.0, 215.0, 75.0, 0.98, 14.0, 100.0, 0.022, 100.0);

        // QIDI / Siraya Tech
        add("QIDI", "ABS Rapido", "ABS", true, false, [245, 158, 11], 1.05, 25.0, 265.0, 100.0, 0.95, 22.0, 25.0, 0.024, 99.4);
        add("QIDI", "PA12-CF", "PA-CF", true, true, [58, 68, 82], 1.15, 72.0, 290.0, 100.0, 0.95, 11.0, 15.0, 0.028, 99.7);
        add("QIDI", "PET-CF", "PET-CF", true, true, [71, 85, 105], 1.32, 68.0, 290.0, 100.0, 0.95, 11.0, 20.0, 0.028, 99.8);
        add("QIDI", "PLA Rapido", "PLA", false, false, [56, 189, 248], 1.24, 22.0, 220.0, 60.0, 0.98, 25.0, 100.0, 0.018, 100.0);
        add("Siraya Tech", "Fibreheart PAHT-CF", "PA-CF", true, true, [52, 60, 74], 1.18, 76.0, 295.0, 100.0, 0.95, 10.0, 15.0, 0.028, 99.7);
        add("Siraya Tech", "Flex TPU 85A", "TPU", false, false, [216, 180, 254], 1.19, 38.0, 220.0, 45.0, 1.02, 2.8, 50.0, 0.000, 100.0);

        // Sakata 3D / Smartfil (popular European / Spanish brands)
        add("Sakata 3D", "PLA 850", "PLA", false, false, [56, 189, 248], 1.24, 22.0, 210.0, 60.0, 0.98, 19.0, 100.0, 0.020, 100.0);
        add("Sakata 3D", "PLA 870", "PLA", false, false, [37, 99, 235], 1.24, 26.0, 215.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Sakata 3D", "PETG", "PETG", false, false, [34, 197, 94], 1.27, 23.0, 240.0, 75.0, 0.95, 14.0, 45.0, 0.032, 99.8);
        add("Smartfil", "ABS", "ABS", true, false, [245, 158, 11], 1.05, 25.0, 250.0, 100.0, 0.95, 16.0, 25.0, 0.025, 99.4);
        add("Smartfil", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 30.0, 255.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Smartfil", "EP (PETG)", "PETG", false, false, [16, 185, 129], 1.27, 25.0, 240.0, 75.0, 0.95, 14.0, 45.0, 0.032, 99.8);
        add("Smartfil", "PLA", "PLA", false, false, [59, 130, 246], 1.24, 23.0, 210.0, 60.0, 0.98, 18.0, 100.0, 0.020, 100.0);
        add("Smartfil", "Flex 93A", "TPU", false, false, [168, 85, 247], 1.20, 36.0, 225.0, 45.0, 1.00, 4.0, 60.0, 0.000, 100.0);

        // Sunlu / Tinmorry
        add("Sunlu", "ABS", "ABS", true, false, [245, 158, 11], 1.04, 18.0, 255.0, 100.0, 0.94, 16.0, 25.0, 0.025, 99.4);
        add("Sunlu", "ASA", "ASA", true, false, [236, 72, 153], 1.07, 24.0, 260.0, 100.0, 0.95, 16.0, 20.0, 0.026, 99.5);
        add("Sunlu", "High Speed PLA", "PLA", false, false, [56, 189, 248], 1.24, 18.0, 220.0, 60.0, 0.98, 24.0, 100.0, 0.018, 100.0);
        add("Sunlu", "PETG", "PETG", false, false, [74, 222, 128], 1.27, 16.0, 240.0, 75.0, 0.95, 14.0, 45.0, 0.034, 99.8);
        add("Sunlu", "PLA+ 2.0", "PLA", false, false, [59, 130, 246], 1.24, 17.0, 210.0, 60.0, 0.98, 19.0, 100.0, 0.020, 100.0);
        add("Sunlu", "PLA Meta", "PLA", false, false, [96, 165, 250], 1.24, 17.0, 195.0, 55.0, 0.98, 20.0, 100.0, 0.020, 100.0);
        add("Sunlu", "PLA Silk", "PLA", false, false, [244, 114, 182], 1.25, 20.0, 215.0, 60.0, 0.98, 12.0, 100.0, 0.024, 100.0);
        add("Sunlu", "Rapid PETG", "PETG", false, false, [45, 212, 191], 1.27, 18.0, 240.0, 75.0, 0.95, 18.0, 50.0, 0.032, 99.8);
        add("Sunlu", "TPU 95A", "TPU", false, false, [168, 85, 247], 1.21, 24.0, 225.0, 45.0, 1.00, 4.0, 60.0, 0.000, 100.0);
        add("Tinmorry", "PETG-GF", "PETG-CF", false, true, [100, 116, 139], 1.32, 26.0, 250.0, 75.0, 0.95, 13.0, 40.0, 0.030, 99.9);
        add("Tinmorry", "PETG-CF", "PETG-CF", false, true, [51, 65, 85], 1.29, 28.0, 255.0, 75.0, 0.95, 12.0, 35.0, 0.030, 99.9);

        // Enforce strict alphabetical ordering (case-insensitive)
        list.sort_by(|a, b| {
            a.display_name()
                .to_ascii_lowercase()
                .cmp(&b.display_name().to_ascii_lowercase())
        });
        list
    }
}

/// Sparse infill geometry patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InfillPattern {
    Gyroid,
    Crosshatch,
    Grid,
    Rectilinear,
    Honeycomb,
    Triangles,
    Lines,
    Cubic,
    AdaptiveCubic,
    Lightning,
    Concentric,
}

impl InfillPattern {
    pub const ALL: [Self; 11] = [
        Self::Gyroid,
        Self::Crosshatch,
        Self::Grid,
        Self::Rectilinear,
        Self::Honeycomb,
        Self::Triangles,
        Self::Lines,
        Self::Cubic,
        Self::AdaptiveCubic,
        Self::Lightning,
        Self::Concentric,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gyroid => "Gyroid",
            Self::Crosshatch => "Crosshatch",
            Self::Grid => "Grid",
            Self::Rectilinear => "Rectilinear",
            Self::Honeycomb => "Honeycomb",
            Self::Triangles => "Triangles",
            Self::Lines => "Lines",
            Self::Cubic => "Cubic",
            Self::AdaptiveCubic => "Adaptive Cubic",
            Self::Lightning => "Lightning",
            Self::Concentric => "Concentric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeamPosition {
    Aligned,
    Nearest,
    Back,
    Random,
}

impl SeamPosition {
    pub const ALL: [Self; 4] = [Self::Aligned, Self::Nearest, Self::Back, Self::Random];
    pub fn label(self) -> &'static str {
        match self {
            Self::Aligned => "Aligned",
            Self::Nearest => "Nearest",
            Self::Back => "Back",
            Self::Random => "Random",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallGenerator {
    Classic,
    Arachne,
}

impl WallGenerator {
    pub const ALL: [Self; 2] = [Self::Classic, Self::Arachne];
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Arachne => "Arachne",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallOrder {
    InnerOuter,
    OuterInner,
    InnerOuterInner,
}

impl WallOrder {
    pub const ALL: [Self; 3] = [Self::InnerOuter, Self::OuterInner, Self::InnerOuterInner];
    pub fn label(self) -> &'static str {
        match self {
            Self::InnerOuter => "Inner / Outer",
            Self::OuterInner => "Outer / Inner",
            Self::InnerOuterInner => "Inner / Outer / Inner",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfacePattern {
    Monotonic,
    MonotonicLine,
    Rectilinear,
    Concentric,
}

impl SurfacePattern {
    pub const ALL: [Self; 4] = [
        Self::Monotonic,
        Self::MonotonicLine,
        Self::Rectilinear,
        Self::Concentric,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Monotonic => "Monotonic",
            Self::MonotonicLine => "Monotonic Line",
            Self::Rectilinear => "Rectilinear",
            Self::Concentric => "Concentric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportType {
    NormalAuto,
    TreeAuto,
    TreeOrganic,
    NormalManual,
    TreeManual,
}

impl SupportType {
    pub const ALL: [Self; 5] = [
        Self::NormalAuto,
        Self::TreeAuto,
        Self::TreeOrganic,
        Self::NormalManual,
        Self::TreeManual,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::NormalAuto => "Normal (Auto)",
            Self::TreeAuto => "Tree (Auto)",
            Self::TreeOrganic => "Tree (Organic)",
            Self::NormalManual => "Normal (Manual)",
            Self::TreeManual => "Tree (Manual)",
        }
    }
    pub fn is_tree(self) -> bool {
        matches!(self, Self::TreeAuto | Self::TreeOrganic | Self::TreeManual)
    }
    pub fn is_manual(self) -> bool {
        matches!(self, Self::NormalManual | Self::TreeManual)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportStyle {
    Default,
    Grid,
    Snug,
    Organic,
    TreeSlim,
    TreeStrong,
    TreeHybrid,
}

impl SupportStyle {
    pub const ALL: [Self; 7] = [
        Self::Default,
        Self::Grid,
        Self::Snug,
        Self::Organic,
        Self::TreeSlim,
        Self::TreeStrong,
        Self::TreeHybrid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Grid => "Grid",
            Self::Snug => "Snug",
            Self::Organic => "Organic",
            Self::TreeSlim => "Tree Slim",
            Self::TreeStrong => "Tree Strong",
            Self::TreeHybrid => "Tree Hybrid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportPattern {
    Rectilinear,
    RectilinearGrid,
    Honeycomb,
    Lightning,
    Hollow,
}

impl SupportPattern {
    pub const ALL: [Self; 5] = [
        Self::Rectilinear,
        Self::RectilinearGrid,
        Self::Honeycomb,
        Self::Lightning,
        Self::Hollow,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Rectilinear => "Rectilinear",
            Self::RectilinearGrid => "Rectilinear Grid",
            Self::Honeycomb => "Honeycomb",
            Self::Lightning => "Lightning",
            Self::Hollow => "Hollow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportInterfacePattern {
    Auto,
    Rectilinear,
    Concentric,
    RectilinearInterlaced,
    Grid,
}

impl SupportInterfacePattern {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Rectilinear,
        Self::Concentric,
        Self::RectilinearInterlaced,
        Self::Grid,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Rectilinear => "Rectilinear",
            Self::Concentric => "Concentric",
            Self::RectilinearInterlaced => "Rectilinear Interlaced",
            Self::Grid => "Grid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportIroningPattern {
    Rectilinear,
    Concentric,
    RectilinearInterlaced,
}

impl SupportIroningPattern {
    pub const ALL: [Self; 3] = [
        Self::Rectilinear,
        Self::Concentric,
        Self::RectilinearInterlaced,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Rectilinear => "Rectilinear",
            Self::Concentric => "Concentric",
            Self::RectilinearInterlaced => "Rectilinear Interlaced",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScarfSeamMode {
    None,
    Contour,
    ContourAndHole,
}

impl ScarfSeamMode {
    pub const ALL: [Self; 3] = [Self::None, Self::Contour, Self::ContourAndHole];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Contour => "Contour",
            Self::ContourAndHole => "Contour & Hole",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IroningType {
    TopSurfaces,
    TopmostSurface,
    AllSolidLayers,
}

impl IroningType {
    pub const ALL: [Self; 3] = [Self::TopSurfaces, Self::TopmostSurface, Self::AllSolidLayers];
    pub fn label(self) -> &'static str {
        match self {
            Self::TopSurfaces => "Top Surfaces",
            Self::TopmostSurface => "Topmost Only",
            Self::AllSolidLayers => "All Solid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IroningPattern {
    Rectilinear,
    Concentric,
}

impl IroningPattern {
    pub const ALL: [Self; 2] = [Self::Rectilinear, Self::Concentric];
    pub fn label(self) -> &'static str {
        match self {
            Self::Rectilinear => "Rectilinear",
            Self::Concentric => "Concentric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZHopType {
    Auto,
    Normal,
    Slope,
    Spiral,
}

impl ZHopType {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Normal, Self::Slope, Self::Spiral];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Normal => "Normal",
            Self::Slope => "Slope",
            Self::Spiral => "Spiral",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrintSequence {
    ByLayer,
    ByObject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkirtType {
    Combined,
    PerObject,
}

impl SkirtType {
    pub const ALL: [Self; 2] = [Self::Combined, Self::PerObject];
    pub fn label(self) -> &'static str {
        match self {
            Self::Combined => "Combined",
            Self::PerObject => "Per Object",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrimType {
    Auto,
    OuterOnly,
    InnerOnly,
    OuterAndInner,
    NoBrim,
}

impl BrimType {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::OuterOnly,
        Self::InnerOnly,
        Self::OuterAndInner,
        Self::NoBrim,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::OuterOnly => "Outer Only",
            Self::InnerOnly => "Inner Only",
            Self::OuterAndInner => "Outer & Inner",
            Self::NoBrim => "No Brim",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlicingMode {
    Regular,
    EvenOdd,
    CloseHoles,
}

impl SlicingMode {
    pub const ALL: [Self; 3] = [Self::Regular, Self::EvenOdd, Self::CloseHoles];
    pub fn label(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::EvenOdd => "Even-Odd",
            Self::CloseHoles => "Close Holes",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelObjectsMode {
    Disabled,
    OctoPrint,
    Firmware,
}

impl LabelObjectsMode {
    pub const ALL: [Self; 3] = [Self::Disabled, Self::OctoPrint, Self::Firmware];
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::OctoPrint => "OctoPrint Comments",
            Self::Firmware => "Firmware (EXCLUDE_OBJECT)",
        }
    }
}

impl PrintSequence {
    pub const ALL: [Self; 2] = [Self::ByLayer, Self::ByObject];
    pub fn label(self) -> &'static str {
        match self {
            Self::ByLayer => "By Layer",
            Self::ByObject => "By Object",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FuzzySkinMode {
    None,
    Contour,
    AllWalls,
}

impl FuzzySkinMode {
    pub const ALL: [Self; 3] = [Self::None, Self::Contour, Self::AllWalls];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Contour => "Outer Contour",
            Self::AllWalls => "All Walls",
        }
    }
}

/// Build plate adhesion type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FuzzySkinNoise {
    Classic,
    Perlin,
    Billow,
    Ridged,
}

impl FuzzySkinNoise {
    pub const ALL: [Self; 4] = [Self::Classic, Self::Perlin, Self::Billow, Self::Ridged];

    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Perlin => "Perlin",
            Self::Billow => "Billow",
            Self::Ridged => "Ridged",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DraftShieldMode {
    Disabled,
    Limited,
    Enabled,
}

impl DraftShieldMode {
    pub const ALL: [Self; 3] = [Self::Disabled, Self::Limited, Self::Enabled];

    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::Limited => "Limited (first 10 layers)",
            Self::Enabled => "Enabled (full height)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterboreBridging {
    None,
    Bridges,
    SacrificialLayer,
}

impl CounterboreBridging {
    pub const ALL: [Self; 3] = [Self::None, Self::Bridges, Self::SacrificialLayer];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Bridges => "Bridges",
            Self::SacrificialLayer => "Sacrificial layer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdhesionType {
    None,
    Skirt,
    AutoBrim,
    Brim,
    BrimInnerOuter,
    BrimEars,
    Raft,
}

impl AdhesionType {
    pub const ALL: [Self; 7] = [
        Self::None,
        Self::Skirt,
        Self::AutoBrim,
        Self::Brim,
        Self::BrimInnerOuter,
        Self::BrimEars,
        Self::Raft,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Skirt => "Skirt",
            Self::AutoBrim => "Auto Brim",
            Self::Brim => "Outer Brim",
            Self::BrimInnerOuter => "Inner & Outer Brim",
            Self::BrimEars => "Brim Ears (Mouse ears)",
            Self::Raft => "Raft",
        }
    }
}

/// Comprehensive 3D printing process settings covering Quality, Strength, Speed,
/// Support, Cooling, and Others (OrcaSlicer-grade configuration depth with best defaults).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessProfile {
    pub name: String,

    // --- Quality ---
    pub layer_height: f32,
    pub first_layer_height: f32,
    pub line_width: f32,
    pub first_layer_line_width: f32,
    pub outer_wall_line_width: f32,
    pub inner_wall_line_width: f32,
    pub top_surface_line_width: f32,
    pub infill_line_width: f32,
    pub solid_infill_line_width: f32,
    pub support_line_width: f32,
    pub bridge_line_width: f32,
    pub seam_position: SeamPosition,
    pub staggered_inner_seams: bool,
    pub seam_gap_pct: f32,
    pub scarf_seam: ScarfSeamMode,
    pub scarf_length: f32,
    pub scarf_angle_threshold: f32,
    pub scarf_steps: usize,
    pub scarf_speed: f32,
    pub scarf_flow_ratio: f32,
    pub role_based_wipe_speed: bool,
    pub wipe_speed_pct: f32,
    pub wipe_on_loops: bool,
    pub wipe_inward: bool,
    pub wipe_before_external_loop: bool,
    pub wall_generator: WallGenerator,
    pub wall_order: WallOrder,
    pub wall_transition_length_pct: f32,
    pub wall_transition_threshold_angle: f32,
    pub min_wall_width_pct: f32,
    pub min_feature_size_pct: f32,
    pub only_one_wall_first_layer: bool,
    pub extra_perimeters_on_overhangs: bool,
    pub precise_wall: bool,
    pub precise_z_height: bool,
    pub resolution_mm: f32,
    pub slice_gap_closing_radius: f32,
    pub arc_fitting: bool,
    pub overhang_reverse: bool,
    pub overhang_reverse_threshold_pct: f32,
    pub elephant_foot_compensation: f32,
    pub elephant_foot_compensation_layers: usize,
    pub xy_first_layer_compensation: f32,
    pub xy_contour_compensation: f32,
    pub xy_hole_compensation: f32,
    pub convert_holes_to_polyholes: bool,
    pub ironing_enabled: bool,
    pub ironing_type: IroningType,
    pub ironing_pattern: IroningPattern,
    pub ironing_angle: f32,
    pub ironing_inset: f32,
    pub ironing_speed: f32,
    pub ironing_flow_pct: f32,
    pub ironing_spacing: f32,
    pub bridge_flow: f32,
    pub bridge_density_pct: f32,
    pub bridge_angle_deg: f32,
    pub thick_bridges: bool,
    pub counterbore_hole_bridging: CounterboreBridging,
    pub first_layer_flow_ratio: f32,
    pub top_solid_infill_flow_ratio: f32,
    pub bottom_solid_infill_flow_ratio: f32,
    pub avoid_crossing_wall: bool,
    pub avoid_crossing_wall_max_detour: f32,

    // --- Strength ---
    pub wall_loops: usize,
    pub alternate_extra_wall: bool,
    pub ensure_vertical_shell_thickness: bool,
    pub detect_thin_wall: bool,
    pub only_one_wall_top: bool,
    pub detect_overhang_wall: bool,
    pub top_shell_layers: usize,
    pub top_shell_thickness: f32,
    pub bottom_shell_layers: usize,
    pub bottom_shell_thickness: f32,
    pub top_surface_pattern: SurfacePattern,
    pub bottom_surface_pattern: SurfacePattern,
    pub internal_solid_infill_pattern: SurfacePattern,
    pub sparse_infill_density: f32,
    pub sparse_infill_pattern: InfillPattern,
    pub fill_multiline: usize,
    pub infill_wall_overlap_pct: f32,
    pub top_bottom_infill_wall_overlap_pct: f32,
    pub infill_direction_deg: f32,
    pub infill_rotate_angle: f32,
    pub infill_combination: usize,
    pub infill_anchor_mm: f32,
    pub infill_anchor_max_mm: f32,
    pub solid_infill_threshold_area: f32,
    pub detect_narrow_internal_solid_infill: bool,
    pub filter_out_gap_fill: f32,

    // --- Speed & Acceleration ---
    pub first_layer_speed: f32,
    pub first_layer_infill_speed: f32,
    pub slow_down_layers: usize,
    pub outer_wall_speed: f32,
    pub inner_wall_speed: f32,
    pub small_perimeter_speed_pct: f32,
    pub small_perimeter_threshold: f32,
    pub infill_speed: f32,
    pub solid_infill_speed: f32,
    pub top_surface_speed: f32,
    pub gap_infill_speed: f32,
    pub bridge_speed: f32,
    pub internal_bridge_speed: f32,
    pub enable_overhang_speed: bool,
    pub slowdown_for_curled_perimeters: bool,
    pub overhang_speed_10_25: f32,
    pub overhang_speed_25_50: f32,
    pub overhang_speed_50_75: f32,
    pub overhang_speed_75_100: f32,
    pub support_speed: f32,
    pub support_interface_speed: f32,
    pub travel_speed: f32,
    pub travel_speed_z: f32,
    pub initial_layer_travel_speed_pct: f32,
    pub normal_accel: f32,
    pub outer_wall_accel: f32,
    pub inner_wall_accel: f32,
    pub sparse_infill_accel: f32,
    pub internal_solid_infill_accel: f32,
    pub gap_infill_accel: f32,
    pub bridge_accel: f32,
    pub first_layer_accel: f32,
    pub top_surface_accel: f32,
    pub travel_accel: f32,
    pub accel_to_decel_enable: bool,
    pub accel_to_decel_factor: f32,
    pub extrusion_rate_smoothing: f32,
    pub xy_jerk: f32,
    pub first_layer_jerk: f32,
    pub outer_wall_jerk: f32,
    pub inner_wall_jerk: f32,
    pub infill_jerk: f32,
    pub top_surface_jerk: f32,
    pub travel_jerk: f32,

    // --- Support ---
    pub enable_support: bool,
    pub support_type: SupportType,
    pub support_style: SupportStyle,
    pub support_pattern: SupportPattern,
    pub support_base_pattern_spacing: f32,
    pub overhang_threshold_deg: f32,
    pub support_on_build_plate_only: bool,
    pub support_critical_regions_only: bool,
    pub support_threshold_overlap_pct: f32,
    pub remove_small_overhangs: bool,
    pub dont_support_bridges: bool,
    pub max_bridge_length: f32,
    pub support_density: f32,
    pub support_wall_loops: usize,
    pub support_expansion: f32,
    pub raft_first_layer_density: f32,
    pub raft_first_layer_expansion: f32,
    pub raft_expansion: f32,
    pub support_interface_not_for_body: bool,
    pub support_top_z_distance: f32,
    pub support_bottom_z_distance: f32,
    pub support_interface_layers: usize,
    pub support_interface_bottom_layers: usize,
    pub support_interface_pattern: SupportInterfacePattern,
    pub support_interface_loop_pattern: bool,
    pub support_interface_spacing: f32,
    pub support_bottom_interface_spacing: f32,
    pub support_xy_distance: f32,
    pub support_object_first_layer_gap: f32,
    pub independent_support_layer_height: bool,
    pub tree_branch_angle: f32,
    pub tree_branch_diameter: f32,
    pub tree_branch_diameter_angle: f32,
    pub tree_branch_distance: f32,
    pub tree_tip_diameter: f32,
    pub tree_support_top_rate: f32,
    pub tree_support_wall_count: usize,
    pub tree_support_adaptive_layer_height: bool,
    pub tree_support_auto_brim: bool,
    pub tree_support_brim_width: f32,
    pub support_ironing: bool,
    pub support_ironing_pattern: SupportIroningPattern,
    pub support_ironing_flow_pct: f32,
    pub support_ironing_spacing: f32,

    // --- Cooling ---
    pub min_fan_speed_pct: f32,
    pub max_fan_speed_pct: f32,
    pub disable_fan_first_layers: usize,
    pub full_fan_speed_at_layer: usize,
    pub overhang_fan_pct: f32,
    pub aux_part_fan_pct: f32,
    pub exhaust_fan_pct: f32,
    pub slow_down_for_cooling: bool,
    pub min_layer_time_s: f32,
    pub min_print_speed: f32,

    // --- Multimaterial ---
    pub prime_tower: bool,
    pub prime_tower_width: f32,
    pub prime_volume: f32,
    pub wipe_tower_x: f32,
    pub wipe_tower_y: f32,
    pub wipe_tower_brim_width: f32,
    pub wipe_tower_no_sparse_layers: bool,
    pub wipe_tower_rotation_angle: f32,
    pub wipe_tower_cone_angle: f32,
    pub wipe_tower_max_purge_speed: f32,
    pub support_filament: usize,
    pub support_interface_filament: usize,
    pub flush_multiplier: f32,
    pub flush_into_infill: bool,
    pub flush_into_support: bool,
    pub flush_into_objects: bool,
    pub enable_filament_ramming: bool,
    pub interlocking_beam: bool,
    pub interlocking_beam_width: f32,
    pub interlocking_beam_layer_count: usize,
    pub ooze_prevention: bool,
    pub standby_temperature_delta: f32,

    // --- Others / Adhesion / Special Modes ---
    pub adhesion: AdhesionType,
    pub skirt_type: SkirtType,
    pub skirt_loops: usize,
    pub skirt_height: usize,
    pub skirt_distance: f32,
    pub min_skirt_length: f32,
    pub skirt_start_angle_deg: f32,
    pub draft_shield: DraftShieldMode,
    pub brim_type: BrimType,
    pub brim_width: f32,
    pub brim_object_gap: f32,
    pub brim_type_outer_only: bool,
    pub brim_ears_max_angle: f32,
    pub brim_ears_detection_length: f32,
    pub raft_layers: usize,
    pub raft_contact_z: f32,
    pub print_sequence: PrintSequence,
    pub slicing_mode: SlicingMode,
    pub spiral_vase_mode: bool,
    pub fuzzy_skin: FuzzySkinMode,
    pub fuzzy_skin_first_layer: bool,
    pub fuzzy_skin_noise_type: FuzzySkinNoise,
    pub fuzzy_skin_thickness: f32,
    pub fuzzy_skin_point_dist: f32,
    pub reduce_infill_retraction: bool,
    pub exclude_objects: bool,
    pub label_objects: LabelObjectsMode,
    pub verbose_gcode: bool,
    pub gcode_add_line_number: bool,
    pub timelapse_type_smooth: bool,
    pub filename_format: String,
}

impl ProcessProfile {
    /// Best-practice balanced production defaults inspired by OrcaSlicer tuned profiles.
    fn base_template(name: &str, lh: f32, first_lh: f32, lw: f32, outer_lw: f32) -> Self {
        Self {
            name: name.to_string(),
            // Quality
            layer_height: lh,
            first_layer_height: first_lh,
            line_width: lw,
            first_layer_line_width: (lw + 0.06).min(0.60),
            outer_wall_line_width: outer_lw,
            inner_wall_line_width: (lw + 0.03).min(0.60),
            top_surface_line_width: outer_lw,
            infill_line_width: (lw + 0.03).min(0.60),
            solid_infill_line_width: lw,
            support_line_width: outer_lw,
            bridge_line_width: outer_lw,
            seam_position: SeamPosition::Aligned,
            staggered_inner_seams: false,
            seam_gap_pct: 10.0,
            scarf_seam: ScarfSeamMode::Contour,
            scarf_length: 10.0,
            scarf_angle_threshold: 155.0,
            scarf_steps: 10,
            scarf_speed: 100.0,
            scarf_flow_ratio: 1.0,
            role_based_wipe_speed: true,
            wipe_speed_pct: 80.0,
            wipe_on_loops: false,
            wipe_inward: false,
            wipe_before_external_loop: false,
            wall_generator: WallGenerator::Arachne,
            wall_order: WallOrder::InnerOuter,
            wall_transition_length_pct: 100.0,
            wall_transition_threshold_angle: 10.0,
            min_wall_width_pct: 85.0,
            min_feature_size_pct: 25.0,
            only_one_wall_first_layer: false,
            extra_perimeters_on_overhangs: false,
            precise_wall: true,
            precise_z_height: true,
            resolution_mm: 0.012,
            slice_gap_closing_radius: 0.049,
            arc_fitting: false,
            overhang_reverse: false,
            overhang_reverse_threshold_pct: 50.0,
            elephant_foot_compensation: 0.15,
            elephant_foot_compensation_layers: 1,
            xy_first_layer_compensation: 0.0,
            xy_contour_compensation: 0.0,
            xy_hole_compensation: 0.0,
            convert_holes_to_polyholes: false,
            ironing_enabled: false,
            ironing_type: IroningType::TopSurfaces,
            ironing_pattern: IroningPattern::Rectilinear,
            ironing_angle: 45.0,
            ironing_inset: 0.21,
            ironing_speed: 30.0,
            ironing_flow_pct: 10.0,
            ironing_spacing: 0.15,
            bridge_flow: 0.95,
            bridge_density_pct: 100.0,
            bridge_angle_deg: 0.0,
            thick_bridges: false,
            counterbore_hole_bridging: CounterboreBridging::None,
            first_layer_flow_ratio: 1.0,
            top_solid_infill_flow_ratio: 1.0,
            bottom_solid_infill_flow_ratio: 1.0,
            avoid_crossing_wall: false,
            avoid_crossing_wall_max_detour: 0.0,
            // Strength
            wall_loops: 3,
            alternate_extra_wall: false,
            ensure_vertical_shell_thickness: true,
            detect_thin_wall: true,
            only_one_wall_top: true,
            detect_overhang_wall: true,
            top_shell_layers: 4,
            top_shell_thickness: 0.8,
            bottom_shell_layers: 4,
            bottom_shell_thickness: 0.8,
            top_surface_pattern: SurfacePattern::MonotonicLine,
            bottom_surface_pattern: SurfacePattern::Monotonic,
            internal_solid_infill_pattern: SurfacePattern::Monotonic,
            sparse_infill_density: 15.0,
            sparse_infill_pattern: InfillPattern::Gyroid,
            fill_multiline: 1,
            infill_wall_overlap_pct: 15.0,
            top_bottom_infill_wall_overlap_pct: 25.0,
            infill_direction_deg: 45.0,
            infill_rotate_angle: 0.0,
            infill_combination: 1,
            infill_anchor_mm: 400.0,
            infill_anchor_max_mm: 20.0,
            solid_infill_threshold_area: 0.0,
            detect_narrow_internal_solid_infill: true,
            filter_out_gap_fill: 0.0,
            // Speed & Accel
            first_layer_speed: 50.0,
            first_layer_infill_speed: 105.0,
            slow_down_layers: 0,
            outer_wall_speed: 150.0,
            inner_wall_speed: 250.0,
            small_perimeter_speed_pct: 50.0,
            small_perimeter_threshold: 6.5,
            infill_speed: 270.0,
            solid_infill_speed: 220.0,
            top_surface_speed: 120.0,
            gap_infill_speed: 180.0,
            bridge_speed: 45.0,
            internal_bridge_speed: 65.0,
            enable_overhang_speed: true,
            slowdown_for_curled_perimeters: true,
            overhang_speed_10_25: 60.0,
            overhang_speed_25_50: 40.0,
            overhang_speed_50_75: 25.0,
            overhang_speed_75_100: 15.0,
            support_speed: 130.0,
            support_interface_speed: 80.0,
            travel_speed: 500.0,
            travel_speed_z: 0.0,
            initial_layer_travel_speed_pct: 100.0,
            normal_accel: 8_000.0,
            outer_wall_accel: 4_500.0,
            inner_wall_accel: 6_500.0,
            sparse_infill_accel: 8_000.0,
            internal_solid_infill_accel: 6_000.0,
            gap_infill_accel: 4_000.0,
            bridge_accel: 2_000.0,
            first_layer_accel: 500.0,
            top_surface_accel: 2_000.0,
            travel_accel: 10_000.0,
            accel_to_decel_enable: true,
            accel_to_decel_factor: 50.0,
            extrusion_rate_smoothing: 0.0,
            xy_jerk: 9.0,
            first_layer_jerk: 9.0,
            outer_wall_jerk: 7.0,
            inner_wall_jerk: 9.0,
            infill_jerk: 12.0,
            top_surface_jerk: 7.0,
            travel_jerk: 12.0,
            // Support (OrcaSlicer-matched Tree Auto defaults)
            enable_support: true,
            support_type: SupportType::TreeAuto,
            support_style: SupportStyle::Default,
            support_pattern: SupportPattern::Rectilinear,
            support_base_pattern_spacing: 2.5,
            overhang_threshold_deg: 30.0,
            support_on_build_plate_only: true,
            support_critical_regions_only: true,
            support_threshold_overlap_pct: 50.0,
            remove_small_overhangs: true,
            dont_support_bridges: true,
            max_bridge_length: 10.0,
            support_density: 15.0,
            support_wall_loops: 1,
            support_expansion: 0.0,
            raft_first_layer_density: 90.0,
            raft_first_layer_expansion: 2.0,
            raft_expansion: 1.5,
            support_interface_not_for_body: false,
            support_top_z_distance: 0.20,
            support_bottom_z_distance: 0.20,
            support_interface_layers: 3,
            support_interface_bottom_layers: 2,
            support_interface_pattern: SupportInterfacePattern::Auto,
            support_interface_loop_pattern: false,
            support_interface_spacing: 0.50,
            support_bottom_interface_spacing: 0.50,
            support_xy_distance: 0.35,
            support_object_first_layer_gap: 0.20,
            independent_support_layer_height: true,
            tree_branch_angle: 40.0,
            tree_branch_diameter: 5.0,
            tree_branch_diameter_angle: 5.0,
            tree_branch_distance: 5.0,
            tree_tip_diameter: 0.8,
            tree_support_top_rate: 30.0,
            tree_support_wall_count: 0,
            tree_support_adaptive_layer_height: true,
            tree_support_auto_brim: true,
            tree_support_brim_width: 3.0,
            support_ironing: false,
            support_ironing_pattern: SupportIroningPattern::Rectilinear,
            support_ironing_flow_pct: 10.0,
            support_ironing_spacing: 0.10,
            // Cooling
            min_fan_speed_pct: 80.0,
            max_fan_speed_pct: 100.0,
            disable_fan_first_layers: 1,
            full_fan_speed_at_layer: 4,
            overhang_fan_pct: 100.0,
            aux_part_fan_pct: 40.0,
            exhaust_fan_pct: 60.0,
            slow_down_for_cooling: true,
            min_layer_time_s: 6.0,
            min_print_speed: 15.0,
            // Multimaterial
            prime_tower: false,
            prime_tower_width: 35.0,
            prime_volume: 45.0,
            wipe_tower_x: 80.0,
            wipe_tower_y: 80.0,
            wipe_tower_brim_width: 3.0,
            wipe_tower_no_sparse_layers: false,
            wipe_tower_rotation_angle: 0.0,
            wipe_tower_cone_angle: 0.0,
            wipe_tower_max_purge_speed: 90.0,
            support_filament: 0,
            support_interface_filament: 0,
            flush_multiplier: 1.0,
            flush_into_infill: false,
            flush_into_support: true,
            flush_into_objects: false,
            enable_filament_ramming: true,
            interlocking_beam: false,
            interlocking_beam_width: 2.5,
            interlocking_beam_layer_count: 2,
            ooze_prevention: false,
            standby_temperature_delta: -5.0,
            // Others
            adhesion: AdhesionType::Skirt,
            skirt_type: SkirtType::Combined,
            skirt_loops: 2,
            skirt_height: 1,
            skirt_distance: 4.0,
            min_skirt_length: 0.0,
            skirt_start_angle_deg: -135.0,
            draft_shield: DraftShieldMode::Disabled,
            brim_type: BrimType::Auto,
            brim_width: 5.0,
            brim_object_gap: 0.15,
            brim_type_outer_only: true,
            brim_ears_max_angle: 125.0,
            brim_ears_detection_length: 1.0,
            raft_layers: 0,
            raft_contact_z: 0.15,
            print_sequence: PrintSequence::ByLayer,
            slicing_mode: SlicingMode::Regular,
            spiral_vase_mode: false,
            fuzzy_skin: FuzzySkinMode::None,
            fuzzy_skin_first_layer: false,
            fuzzy_skin_noise_type: FuzzySkinNoise::Classic,
            fuzzy_skin_thickness: 0.30,
            fuzzy_skin_point_dist: 0.80,
            reduce_infill_retraction: true,
            exclude_objects: true,
            label_objects: LabelObjectsMode::Firmware,
            verbose_gcode: false,
            gcode_add_line_number: false,
            timelapse_type_smooth: false,
            filename_format: "{plate}_{time}_{material}.gcode".to_string(),
        }
    }

    pub fn presets() -> Vec<Self> {
        let mut p08 = Self::base_template("0.08mm Extra Fine", 0.08, 0.16, 0.40, 0.38);
        p08.top_shell_layers = 7;
        p08.bottom_shell_layers = 5;
        p08.outer_wall_speed = 90.0;
        p08.inner_wall_speed = 150.0;
        p08.infill_speed = 200.0;
        p08.enable_support = false;

        let mut p12 = Self::base_template("0.12mm Fine", 0.12, 0.20, 0.42, 0.40);
        p12.top_shell_layers = 5;
        p12.outer_wall_speed = 110.0;
        p12.inner_wall_speed = 180.0;
        p12.infill_speed = 230.0;
        p12.enable_support = false;

        let p20 = Self::base_template("0.20mm Standard", 0.20, 0.20, 0.42, 0.42);

        let mut p20_str = Self::base_template("0.20mm Strength", 0.20, 0.20, 0.45, 0.42);
        p20_str.wall_loops = 6;
        p20_str.top_shell_layers = 5;
        p20_str.bottom_shell_layers = 5;
        p20_str.sparse_infill_density = 30.0;
        p20_str.sparse_infill_pattern = InfillPattern::Gyroid;

        let mut p24 = Self::base_template("0.24mm Draft", 0.24, 0.24, 0.45, 0.42);
        p24.wall_loops = 2;
        p24.top_shell_layers = 3;
        p24.bottom_shell_layers = 3;
        p24.sparse_infill_density = 12.0;
        p24.sparse_infill_pattern = InfillPattern::Grid;
        p24.outer_wall_speed = 150.0;
        p24.infill_speed = 280.0;
        p24.enable_support = false;

        let mut p28 = Self::base_template("0.28mm Extra Draft", 0.28, 0.28, 0.48, 0.45);
        p28.wall_loops = 2;
        p28.top_shell_layers = 3;
        p28.bottom_shell_layers = 3;
        p28.sparse_infill_density = 10.0;
        p28.sparse_infill_pattern = InfillPattern::Rectilinear;
        p28.outer_wall_speed = 160.0;
        p28.infill_speed = 300.0;
        p28.enable_support = false;

        vec![p08, p12, p20, p20_str, p24, p28]
    }
}

/// Optional calibration G-code override rules injected per layer band.
#[derive(Debug, Clone)]
pub enum CalibrationHook {
    None,
    TempTower {
        start_temp: f32,
        end_temp: f32,
        step_temp: f32,
        band_height_mm: f32,
    },
    PressureAdvance {
        start_pa: f32,
        end_pa: f32,
        step_pa: f32,
        band_height_mm: f32,
    },
    Retraction {
        start_mm: f32,
        end_mm: f32,
        step_mm: f32,
        band_height_mm: f32,
    },
    VolumetricSpeed {
        start_mm3_s: f32,
        end_mm3_s: f32,
        band_height_mm: f32,
    },
}

// ============================================================================
// Persistent user overrides (`~/.config/ferrislicer/{printers,filaments}_overrides.ini`)
// ============================================================================

fn escape_ini_val(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_ini_val(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn config_dir() -> Option<std::path::PathBuf> {
    if let Some(h) = std::env::var_os("HOME") {
        return Some(std::path::PathBuf::from(h).join(".config").join("ferrislicer"));
    }
    std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("ferrislicer"))
}

pub fn printers_overrides_path() -> Option<std::path::PathBuf> {
    config_dir().map(|d| d.join("printers_overrides.ini"))
}

pub fn filaments_overrides_path() -> Option<std::path::PathBuf> {
    config_dir().map(|d| d.join("filaments_overrides.ini"))
}

pub fn processes_overrides_path() -> Option<std::path::PathBuf> {
    config_dir().map(|d| d.join("processes_overrides.ini"))
}

impl PrinterProfile {
    /// Returns true if any user-editable printer setting differs from `other`.
    pub fn differs_from(&self, other: &Self) -> bool {
        (self.build_volume.x - other.build_volume.x).abs() > 0.05
            || (self.build_volume.y - other.build_volume.y).abs() > 0.05
            || (self.build_volume.z - other.build_volume.z).abs() > 0.05
            || self.kinematics != other.kinematics
            || self.gcode_flavor != other.gcode_flavor
            || self.bed_shape != other.bed_shape
            || self.extruder_type != other.extruder_type
            || self.nozzle_type != other.nozzle_type
            || self.enclosed != other.enclosed
            || (self.nozzle_diameter - other.nozzle_diameter).abs() > 0.005
            || (self.z_offset - other.z_offset).abs() > 0.001
            || (self.max_nozzle_temp - other.max_nozzle_temp).abs() > 0.05
            || (self.max_bed_temp - other.max_bed_temp).abs() > 0.05
            || (self.chamber_temp - other.chamber_temp).abs() > 0.05
            || (self.max_speed_mm_s - other.max_speed_mm_s).abs() > 0.05
            || (self.max_speed_z - other.max_speed_z).abs() > 0.05
            || (self.max_speed_e - other.max_speed_e).abs() > 0.05
            || (self.max_accel_mm_s2 - other.max_accel_mm_s2).abs() > 0.5
            || (self.max_accel_z - other.max_accel_z).abs() > 0.5
            || (self.max_accel_e - other.max_accel_e).abs() > 0.5
            || (self.max_accel_extruding - other.max_accel_extruding).abs() > 0.5
            || (self.max_accel_retracting - other.max_accel_retracting).abs() > 0.5
            || (self.max_accel_travel - other.max_accel_travel).abs() > 0.5
            || (self.max_jerk_xy - other.max_jerk_xy).abs() > 0.05
            || (self.max_jerk_z - other.max_jerk_z).abs() > 0.05
            || (self.max_jerk_e - other.max_jerk_e).abs() > 0.05
            || (self.max_junction_deviation - other.max_junction_deviation).abs() > 0.001
            || (self.min_layer_height - other.min_layer_height).abs() > 0.002
            || (self.max_layer_height - other.max_layer_height).abs() > 0.002
            || (self.retraction_length - other.retraction_length).abs() > 0.01
            || (self.retraction_speed - other.retraction_speed).abs() > 0.1
            || (self.deretraction_speed - other.deretraction_speed).abs() > 0.1
            || (self.retract_restart_extra - other.retract_restart_extra).abs() > 0.005
            || (self.retract_before_wipe_pct - other.retract_before_wipe_pct).abs() > 0.1
            || (self.retract_lift_above - other.retract_lift_above).abs() > 0.01
            || (self.retract_length_toolchange - other.retract_length_toolchange).abs() > 0.05
            || (self.z_hop - other.z_hop).abs() > 0.005
            || self.z_hop_type != other.z_hop_type
            || self.wipe_while_retracting != other.wipe_while_retracting
            || (self.wipe_distance - other.wipe_distance).abs() > 0.01
            || self.retract_on_layer_change != other.retract_on_layer_change
            || (self.min_travel_before_retract - other.min_travel_before_retract).abs() > 0.01
            || self.has_auxiliary_fan != other.has_auxiliary_fan
            || self.support_chamber_temp_control != other.support_chamber_temp_control
            || self.support_air_filtration != other.support_air_filtration
            || self.adaptive_bed_mesh != other.adaptive_bed_mesh
            || (self.extruder_clearance_radius - other.extruder_clearance_radius).abs() > 0.1
            || (self.extruder_clearance_height - other.extruder_clearance_height).abs() > 0.1
            || self.extruder_count != other.extruder_count
            || self.single_extruder_multi_material != other.single_extruder_multi_material
            || self.use_relative_e != other.use_relative_e
            || self.use_firmware_retraction != other.use_firmware_retraction
            || self.emit_machine_limits_to_gcode != other.emit_machine_limits_to_gcode
            || self.disable_m73 != other.disable_m73
            || self.emit_thumbnails != other.emit_thumbnails
            || self.thumbnail_format != other.thumbnail_format
            || self.thumbnail_sizes != other.thumbnail_sizes
            || self.machine_start_gcode != other.machine_start_gcode
            || self.machine_end_gcode != other.machine_end_gcode
            || self.first_layer_gcode != other.first_layer_gcode
            || self.before_layer_change_gcode != other.before_layer_change_gcode
            || self.layer_change_gcode != other.layer_change_gcode
            || self.tool_change_gcode != other.tool_change_gcode
            || self.timelapse_gcode != other.timelapse_gcode
            || self.pause_gcode != other.pause_gcode
    }

    /// Serialize only printers that differ from their factory defaults.
    pub fn serialize_overrides(printers: &[Self]) -> String {
        use std::fmt::Write as _;
        let defaults = Self::presets();
        let mut out = String::from("# FerriSlicer user printer overrides\n");
        for p in printers {
            let is_mod = defaults
                .iter()
                .find(|d| d.vendor == p.vendor && d.name == p.name)
                .map_or(true, |d| p.differs_from(d));
            if !is_mod {
                continue;
            }
            let _ = writeln!(out, "\n[{}|{}]", p.vendor, p.name);
            let _ = writeln!(out, "build_x={}", p.build_volume.x);
            let _ = writeln!(out, "build_y={}", p.build_volume.y);
            let _ = writeln!(out, "build_z={}", p.build_volume.z);
            let _ = writeln!(out, "kinematics={:?}", p.kinematics);
            let _ = writeln!(out, "gcode_flavor={:?}", p.gcode_flavor);
            let _ = writeln!(out, "bed_shape={:?}", p.bed_shape);
            let _ = writeln!(out, "extruder_type={:?}", p.extruder_type);
            let _ = writeln!(out, "nozzle_type={:?}", p.nozzle_type);
            let _ = writeln!(out, "enclosed={}", p.enclosed);
            let _ = writeln!(out, "nozzle_diameter={}", p.nozzle_diameter);
            let _ = writeln!(out, "z_offset={}", p.z_offset);
            let _ = writeln!(out, "max_nozzle_temp={}", p.max_nozzle_temp);
            let _ = writeln!(out, "max_bed_temp={}", p.max_bed_temp);
            let _ = writeln!(out, "chamber_temp={}", p.chamber_temp);
            let _ = writeln!(out, "max_speed_mm_s={}", p.max_speed_mm_s);
            let _ = writeln!(out, "max_speed_z={}", p.max_speed_z);
            let _ = writeln!(out, "max_speed_e={}", p.max_speed_e);
            let _ = writeln!(out, "max_accel_mm_s2={}", p.max_accel_mm_s2);
            let _ = writeln!(out, "max_accel_z={}", p.max_accel_z);
            let _ = writeln!(out, "max_accel_e={}", p.max_accel_e);
            let _ = writeln!(out, "max_accel_extruding={}", p.max_accel_extruding);
            let _ = writeln!(out, "max_accel_retracting={}", p.max_accel_retracting);
            let _ = writeln!(out, "max_accel_travel={}", p.max_accel_travel);
            let _ = writeln!(out, "max_jerk_xy={}", p.max_jerk_xy);
            let _ = writeln!(out, "max_jerk_z={}", p.max_jerk_z);
            let _ = writeln!(out, "max_jerk_e={}", p.max_jerk_e);
            let _ = writeln!(out, "max_junction_deviation={}", p.max_junction_deviation);
            let _ = writeln!(out, "min_layer_height={}", p.min_layer_height);
            let _ = writeln!(out, "max_layer_height={}", p.max_layer_height);
            let _ = writeln!(out, "retraction_length={}", p.retraction_length);
            let _ = writeln!(out, "retraction_speed={}", p.retraction_speed);
            let _ = writeln!(out, "deretraction_speed={}", p.deretraction_speed);
            let _ = writeln!(out, "retract_restart_extra={}", p.retract_restart_extra);
            let _ = writeln!(out, "retract_before_wipe_pct={}", p.retract_before_wipe_pct);
            let _ = writeln!(out, "retract_lift_above={}", p.retract_lift_above);
            let _ = writeln!(out, "retract_length_toolchange={}", p.retract_length_toolchange);
            let _ = writeln!(out, "z_hop={}", p.z_hop);
            let _ = writeln!(out, "z_hop_type={:?}", p.z_hop_type);
            let _ = writeln!(out, "wipe_while_retracting={}", p.wipe_while_retracting);
            let _ = writeln!(out, "wipe_distance={}", p.wipe_distance);
            let _ = writeln!(out, "retract_on_layer_change={}", p.retract_on_layer_change);
            let _ = writeln!(out, "min_travel_before_retract={}", p.min_travel_before_retract);
            let _ = writeln!(out, "has_auxiliary_fan={}", p.has_auxiliary_fan);
            let _ = writeln!(out, "support_chamber_temp_control={}", p.support_chamber_temp_control);
            let _ = writeln!(out, "support_air_filtration={}", p.support_air_filtration);
            let _ = writeln!(out, "adaptive_bed_mesh={}", p.adaptive_bed_mesh);
            let _ = writeln!(out, "extruder_clearance_radius={}", p.extruder_clearance_radius);
            let _ = writeln!(out, "extruder_clearance_height={}", p.extruder_clearance_height);
            let _ = writeln!(out, "extruder_count={}", p.extruder_count);
            let _ = writeln!(out, "single_extruder_multi_material={}", p.single_extruder_multi_material);
            let _ = writeln!(out, "use_relative_e={}", p.use_relative_e);
            let _ = writeln!(out, "use_firmware_retraction={}", p.use_firmware_retraction);
            let _ = writeln!(out, "emit_machine_limits_to_gcode={}", p.emit_machine_limits_to_gcode);
            let _ = writeln!(out, "disable_m73={}", p.disable_m73);
            let _ = writeln!(out, "emit_thumbnails={}", p.emit_thumbnails);
            let _ = writeln!(out, "thumbnail_format={:?}", p.thumbnail_format);
            let sizes_str: Vec<String> = p
                .thumbnail_sizes
                .iter()
                .map(|(w, h)| format!("{w}x{h}"))
                .collect();
            let _ = writeln!(out, "thumbnail_sizes={}", sizes_str.join(","));
            let _ = writeln!(out, "machine_start_gcode={}", escape_ini_val(&p.machine_start_gcode));
            let _ = writeln!(out, "machine_end_gcode={}", escape_ini_val(&p.machine_end_gcode));
            let _ = writeln!(out, "first_layer_gcode={}", escape_ini_val(&p.first_layer_gcode));
            let _ = writeln!(out, "before_layer_change_gcode={}", escape_ini_val(&p.before_layer_change_gcode));
            let _ = writeln!(out, "layer_change_gcode={}", escape_ini_val(&p.layer_change_gcode));
            let _ = writeln!(out, "tool_change_gcode={}", escape_ini_val(&p.tool_change_gcode));
            let _ = writeln!(out, "timelapse_gcode={}", escape_ini_val(&p.timelapse_gcode));
            let _ = writeln!(out, "pause_gcode={}", escape_ini_val(&p.pause_gcode));
        }
        out
    }

    /// Apply persisted INI overrides (and custom user copies) onto a Vec of printers.
    pub fn apply_overrides_str(printers: &mut Vec<Self>, text: &str) {
        let mut cur_idx: Option<usize> = None;
        let mut added_custom = false;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                cur_idx = section.split_once('|').map(|(v, n)| {
                    if let Some(idx) = printers.iter().position(|p| p.vendor == v && p.name == n) {
                        idx
                    } else {
                        let mut custom = printers
                            .first()
                            .cloned()
                            .unwrap_or_else(|| Self::presets().remove(0));
                        custom.vendor = v.to_string();
                        custom.name = n.to_string();
                        printers.push(custom);
                        added_custom = true;
                        printers.len() - 1
                    }
                });
                continue;
            }
            let Some(idx) = cur_idx else { continue };
            let Some((k, v)) = line.split_once('=') else { continue };
            let p = &mut printers[idx];
            match k {
                "build_x" => { if let Ok(x) = v.parse() { p.build_volume.x = x; } }
                "build_y" => { if let Ok(y) = v.parse() { p.build_volume.y = y; } }
                "build_z" => { if let Ok(z) = v.parse() { p.build_volume.z = z; } }
                "kinematics" => p.kinematics = match v {
                    "CoreXY" => Kinematics::CoreXY,
                    "BedSlinger" => Kinematics::BedSlinger,
                    "CoreXZ" => Kinematics::CoreXZ,
                    "IDEX" => Kinematics::IDEX,
                    "Delta" => Kinematics::Delta,
                    _ => p.kinematics,
                },
                "gcode_flavor" => p.gcode_flavor = match v {
                    "Klipper" => GcodeFlavor::Klipper,
                    "Marlin" => GcodeFlavor::Marlin,
                    "Bambu" => GcodeFlavor::Bambu,
                    _ => p.gcode_flavor,
                },
                "bed_shape" => p.bed_shape = match v {
                    "Circular" => BedShape::Circular,
                    "Rectangular" => BedShape::Rectangular,
                    _ => p.bed_shape,
                },
                "extruder_type" => p.extruder_type = match v {
                    "DirectDrive" => ExtruderType::DirectDrive,
                    "Bowden" => ExtruderType::Bowden,
                    _ => p.extruder_type,
                },
                "nozzle_type" => p.nozzle_type = match v {
                    "Brass" => NozzleType::Brass,
                    "StainlessSteel" => NozzleType::StainlessSteel,
                    "HardenedSteel" => NozzleType::HardenedSteel,
                    "TungstenCarbide" => NozzleType::TungstenCarbide,
                    _ => p.nozzle_type,
                },
                "enclosed" => { if let Ok(b) = v.parse() { p.enclosed = b; } }
                "nozzle_diameter" => { if let Ok(x) = v.parse() { p.nozzle_diameter = x; } }
                "z_offset" => { if let Ok(x) = v.parse() { p.z_offset = x; } }
                "max_nozzle_temp" => { if let Ok(x) = v.parse() { p.max_nozzle_temp = x; } }
                "max_bed_temp" => { if let Ok(x) = v.parse() { p.max_bed_temp = x; } }
                "chamber_temp" => { if let Ok(x) = v.parse() { p.chamber_temp = x; } }
                "max_speed_mm_s" => { if let Ok(x) = v.parse() { p.max_speed_mm_s = x; } }
                "max_speed_z" => { if let Ok(x) = v.parse() { p.max_speed_z = x; } }
                "max_speed_e" => { if let Ok(x) = v.parse() { p.max_speed_e = x; } }
                "max_accel_mm_s2" => { if let Ok(x) = v.parse() { p.max_accel_mm_s2 = x; } }
                "max_accel_z" => { if let Ok(x) = v.parse() { p.max_accel_z = x; } }
                "max_accel_e" => { if let Ok(x) = v.parse() { p.max_accel_e = x; } }
                "max_accel_extruding" => { if let Ok(x) = v.parse() { p.max_accel_extruding = x; } }
                "max_accel_retracting" => { if let Ok(x) = v.parse() { p.max_accel_retracting = x; } }
                "max_accel_travel" => { if let Ok(x) = v.parse() { p.max_accel_travel = x; } }
                "max_jerk_xy" => { if let Ok(x) = v.parse() { p.max_jerk_xy = x; } }
                "max_jerk_z" => { if let Ok(x) = v.parse() { p.max_jerk_z = x; } }
                "max_jerk_e" => { if let Ok(x) = v.parse() { p.max_jerk_e = x; } }
                "max_junction_deviation" => { if let Ok(x) = v.parse() { p.max_junction_deviation = x; } }
                "min_layer_height" => { if let Ok(x) = v.parse() { p.min_layer_height = x; } }
                "max_layer_height" => { if let Ok(x) = v.parse() { p.max_layer_height = x; } }
                "retraction_length" => { if let Ok(x) = v.parse() { p.retraction_length = x; } }
                "retraction_speed" => { if let Ok(x) = v.parse() { p.retraction_speed = x; } }
                "deretraction_speed" => { if let Ok(x) = v.parse() { p.deretraction_speed = x; } }
                "retract_restart_extra" => { if let Ok(x) = v.parse() { p.retract_restart_extra = x; } }
                "retract_before_wipe_pct" => { if let Ok(x) = v.parse() { p.retract_before_wipe_pct = x; } }
                "retract_lift_above" => { if let Ok(x) = v.parse() { p.retract_lift_above = x; } }
                "retract_length_toolchange" => { if let Ok(x) = v.parse() { p.retract_length_toolchange = x; } }
                "z_hop" => { if let Ok(x) = v.parse() { p.z_hop = x; } }
                "z_hop_type" => p.z_hop_type = match v {
                    "Auto" => ZHopType::Auto,
                    "Normal" => ZHopType::Normal,
                    "Slope" => ZHopType::Slope,
                    "Spiral" => ZHopType::Spiral,
                    _ => p.z_hop_type,
                },
                "wipe_while_retracting" => { if let Ok(b) = v.parse() { p.wipe_while_retracting = b; } }
                "wipe_distance" => { if let Ok(x) = v.parse() { p.wipe_distance = x; } }
                "retract_on_layer_change" => { if let Ok(b) = v.parse() { p.retract_on_layer_change = b; } }
                "min_travel_before_retract" => { if let Ok(x) = v.parse() { p.min_travel_before_retract = x; } }
                "has_auxiliary_fan" => { if let Ok(b) = v.parse() { p.has_auxiliary_fan = b; } }
                "support_chamber_temp_control" => { if let Ok(b) = v.parse() { p.support_chamber_temp_control = b; } }
                "support_air_filtration" => { if let Ok(b) = v.parse() { p.support_air_filtration = b; } }
                "adaptive_bed_mesh" => { if let Ok(b) = v.parse() { p.adaptive_bed_mesh = b; } }
                "extruder_clearance_radius" => { if let Ok(x) = v.parse() { p.extruder_clearance_radius = x; } }
                "extruder_clearance_height" => { if let Ok(x) = v.parse() { p.extruder_clearance_height = x; } }
                "extruder_count" => { if let Ok(x) = v.parse() { p.extruder_count = x; } }
                "single_extruder_multi_material" => { if let Ok(b) = v.parse() { p.single_extruder_multi_material = b; } }
                "use_relative_e" => { if let Ok(b) = v.parse() { p.use_relative_e = b; } }
                "use_firmware_retraction" => { if let Ok(b) = v.parse() { p.use_firmware_retraction = b; } }
                "emit_machine_limits_to_gcode" => { if let Ok(b) = v.parse() { p.emit_machine_limits_to_gcode = b; } }
                "disable_m73" => { if let Ok(b) = v.parse() { p.disable_m73 = b; } }
                "emit_thumbnails" => { if let Ok(b) = v.parse() { p.emit_thumbnails = b; } }
                "thumbnail_format" => p.thumbnail_format = match v {
                    "Png" => ThumbnailFormat::Png,
                    "ColPic" => ThumbnailFormat::ColPic,
                    "ColPicAndPng" => ThumbnailFormat::ColPicAndPng,
                    _ => p.thumbnail_format,
                },
                "thumbnail_sizes" => {
                    let parsed: Vec<(u32, u32)> = v
                        .split(',')
                        .filter_map(|tok| {
                            let (w, h) = tok.trim().split_once('x')?;
                            Some((w.parse().ok()?, h.parse().ok()?))
                        })
                        .collect();
                    if !parsed.is_empty() {
                        p.thumbnail_sizes = parsed;
                    }
                }
                "machine_start_gcode" => p.machine_start_gcode = unescape_ini_val(v),
                "machine_end_gcode" => p.machine_end_gcode = unescape_ini_val(v),
                "first_layer_gcode" => p.first_layer_gcode = unescape_ini_val(v),
                "before_layer_change_gcode" => p.before_layer_change_gcode = unescape_ini_val(v),
                "layer_change_gcode" => p.layer_change_gcode = unescape_ini_val(v),
                "tool_change_gcode" => p.tool_change_gcode = unescape_ini_val(v),
                "timelapse_gcode" => p.timelapse_gcode = unescape_ini_val(v),
                "pause_gcode" => p.pause_gcode = unescape_ini_val(v),
                _ => {}
            }
        }
        if added_custom {
            printers.sort_by(|a, b| {
                a.display_name()
                    .to_ascii_lowercase()
                    .cmp(&b.display_name().to_ascii_lowercase())
            });
        }
    }

    pub fn load_overrides_into(printers: &mut Vec<Self>) {
        if let Some(path) = printers_overrides_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                Self::apply_overrides_str(printers, &text);
            }
        }
    }

    pub fn save_overrides(printers: &[Self]) {
        if let Some(path) = printers_overrides_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, Self::serialize_overrides(printers));
        }
    }
}

impl FilamentProfile {
    /// Serialize only filaments that differ from their factory defaults.
    pub fn serialize_overrides(filaments: &[Self]) -> String {
        use std::fmt::Write as _;
        let defaults = Self::presets();
        let mut out = String::from("# FerriSlicer user filament overrides\n");
        for f in filaments {
            let is_mod = defaults
                .iter()
                .find(|d| d.vendor == f.vendor && d.name == f.name)
                .map_or(true, |d| f.differs_from(d));
            if !is_mod {
                continue;
            }
            let _ = writeln!(out, "\n[{}|{}]", f.vendor, f.name);
            let _ = writeln!(out, "material={}", escape_ini_val(&f.material));
            let _ = writeln!(out, "color={},{},{}", f.color[0], f.color[1], f.color[2]);
            let _ = writeln!(out, "needs_enclosure={}", f.needs_enclosure);
            let _ = writeln!(out, "abrasive={}", f.abrasive);
            let _ = writeln!(out, "diameter_mm={}", f.diameter_mm);
            let _ = writeln!(out, "density_g_cm3={}", f.density_g_cm3);
            let _ = writeln!(out, "cost_per_kg={}", f.cost_per_kg);
            let _ = writeln!(out, "nozzle_temp={}", f.nozzle_temp);
            let _ = writeln!(out, "first_layer_nozzle_temp={}", f.first_layer_nozzle_temp);
            let _ = writeln!(out, "recommended_nozzle_min={}", f.recommended_nozzle_min);
            let _ = writeln!(out, "recommended_nozzle_max={}", f.recommended_nozzle_max);
            let _ = writeln!(out, "bed_temp={}", f.bed_temp);
            let _ = writeln!(out, "first_layer_bed_temp={}", f.first_layer_bed_temp);
            let _ = writeln!(out, "chamber_temp={}", f.chamber_temp);
            let _ = writeln!(out, "softening_temp={}", f.softening_temp);
            let _ = writeln!(out, "idle_temp={}", f.idle_temp);
            let _ = writeln!(out, "flow_ratio={}", f.flow_ratio);
            let _ = writeln!(out, "max_volumetric_speed={}", f.max_volumetric_speed);
            let _ = writeln!(out, "pressure_advance_enabled={}", f.pressure_advance_enabled);
            let _ = writeln!(out, "pressure_advance={}", f.pressure_advance);
            let _ = writeln!(out, "shrinkage_xy_pct={}", f.shrinkage_xy_pct);
            let _ = writeln!(out, "shrinkage_z_pct={}", f.shrinkage_z_pct);
            let _ = writeln!(out, "fan_percent={}", f.fan_percent);
            let _ = writeln!(out, "min_fan_speed_pct={}", f.min_fan_speed_pct);
            let _ = writeln!(out, "fan_min_layer_time_s={}", f.fan_min_layer_time_s);
            let _ = writeln!(out, "fan_max_layer_time_s={}", f.fan_max_layer_time_s);
            let _ = writeln!(out, "no_cooling_first_layers={}", f.no_cooling_first_layers);
            let _ = writeln!(out, "full_fan_speed_at_layer={}", f.full_fan_speed_at_layer);
            let _ = writeln!(out, "keep_fan_always_on={}", f.keep_fan_always_on);
            let _ = writeln!(out, "slow_down_for_layer_cooling={}", f.slow_down_for_layer_cooling);
            let _ = writeln!(out, "slow_down_min_speed={}", f.slow_down_min_speed);
            let _ = writeln!(out, "overhang_fan_speed_pct={}", f.overhang_fan_speed_pct);
            let _ = writeln!(out, "aux_part_fan_pct={}", f.aux_part_fan_pct);
            let _ = writeln!(out, "exhaust_fan_pct={}", f.exhaust_fan_pct);
            let _ = writeln!(out, "override_retraction={}", f.override_retraction);
            let _ = writeln!(out, "retraction_length_override={}", f.retraction_length_override);
            let _ = writeln!(out, "retraction_speed_override={}", f.retraction_speed_override);
            let _ = writeln!(out, "deretraction_speed_override={}", f.deretraction_speed_override);
            let _ = writeln!(out, "z_hop_override={}", f.z_hop_override);
            let _ = writeln!(out, "wipe_distance_override={}", f.wipe_distance_override);
            let _ = writeln!(out, "minimal_purge_on_wipe_tower={}", f.minimal_purge_on_wipe_tower);
            let _ = writeln!(out, "cooling_moves={}", f.cooling_moves);
            let _ = writeln!(out, "ramming_volume_mm3={}", f.ramming_volume_mm3);
            let _ = writeln!(out, "filament_start_gcode={}", escape_ini_val(&f.filament_start_gcode));
            let _ = writeln!(out, "filament_end_gcode={}", escape_ini_val(&f.filament_end_gcode));
        }
        out
    }

    /// Apply persisted INI overrides (and custom user copies) onto a Vec of filaments.
    pub fn apply_overrides_str(filaments: &mut Vec<Self>, text: &str) {
        let mut cur_idx: Option<usize> = None;
        let mut added_custom = false;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                cur_idx = section.split_once('|').map(|(v, n)| {
                    if let Some(idx) = filaments.iter().position(|f| f.vendor == v && f.name == n) {
                        idx
                    } else {
                        let mut custom = filaments
                            .first()
                            .cloned()
                            .unwrap_or_else(|| Self::presets().remove(0));
                        custom.vendor = v.to_string();
                        custom.name = n.to_string();
                        filaments.push(custom);
                        added_custom = true;
                        filaments.len() - 1
                    }
                });
                continue;
            }
            let Some(idx) = cur_idx else { continue };
            let Some((k, v)) = line.split_once('=') else { continue };
            let f = &mut filaments[idx];
            match k {
                "material" => f.material = unescape_ini_val(v),
                "color" => {
                    let parts: Vec<u8> = v
                        .split(',')
                        .filter_map(|c| c.trim().parse::<u8>().ok())
                        .collect();
                    if parts.len() == 3 {
                        f.color = [parts[0], parts[1], parts[2]];
                    }
                }
                "needs_enclosure" => { if let Ok(b) = v.parse() { f.needs_enclosure = b; } }
                "abrasive" => { if let Ok(b) = v.parse() { f.abrasive = b; } }
                "diameter_mm" => { if let Ok(x) = v.parse() { f.diameter_mm = x; } }
                "density_g_cm3" => { if let Ok(x) = v.parse() { f.density_g_cm3 = x; } }
                "cost_per_kg" => { if let Ok(x) = v.parse() { f.cost_per_kg = x; } }
                "nozzle_temp" => { if let Ok(x) = v.parse() { f.nozzle_temp = x; } }
                "first_layer_nozzle_temp" => { if let Ok(x) = v.parse() { f.first_layer_nozzle_temp = x; } }
                "recommended_nozzle_min" => { if let Ok(x) = v.parse() { f.recommended_nozzle_min = x; } }
                "recommended_nozzle_max" => { if let Ok(x) = v.parse() { f.recommended_nozzle_max = x; } }
                "bed_temp" => { if let Ok(x) = v.parse() { f.bed_temp = x; } }
                "first_layer_bed_temp" => { if let Ok(x) = v.parse() { f.first_layer_bed_temp = x; } }
                "chamber_temp" => { if let Ok(x) = v.parse() { f.chamber_temp = x; } }
                "softening_temp" => { if let Ok(x) = v.parse() { f.softening_temp = x; } }
                "idle_temp" => { if let Ok(x) = v.parse() { f.idle_temp = x; } }
                "flow_ratio" => { if let Ok(x) = v.parse() { f.flow_ratio = x; } }
                "max_volumetric_speed" => { if let Ok(x) = v.parse() { f.max_volumetric_speed = x; } }
                "pressure_advance_enabled" => { if let Ok(b) = v.parse() { f.pressure_advance_enabled = b; } }
                "pressure_advance" => { if let Ok(x) = v.parse() { f.pressure_advance = x; } }
                "shrinkage_xy_pct" => { if let Ok(x) = v.parse() { f.shrinkage_xy_pct = x; } }
                "shrinkage_z_pct" => { if let Ok(x) = v.parse() { f.shrinkage_z_pct = x; } }
                "fan_percent" => { if let Ok(x) = v.parse() { f.fan_percent = x; } }
                "min_fan_speed_pct" => { if let Ok(x) = v.parse() { f.min_fan_speed_pct = x; } }
                "fan_min_layer_time_s" => { if let Ok(x) = v.parse() { f.fan_min_layer_time_s = x; } }
                "fan_max_layer_time_s" => { if let Ok(x) = v.parse() { f.fan_max_layer_time_s = x; } }
                "no_cooling_first_layers" => { if let Ok(x) = v.parse() { f.no_cooling_first_layers = x; } }
                "full_fan_speed_at_layer" => { if let Ok(x) = v.parse() { f.full_fan_speed_at_layer = x; } }
                "keep_fan_always_on" => { if let Ok(b) = v.parse() { f.keep_fan_always_on = b; } }
                "slow_down_for_layer_cooling" => { if let Ok(b) = v.parse() { f.slow_down_for_layer_cooling = b; } }
                "slow_down_min_speed" => { if let Ok(x) = v.parse() { f.slow_down_min_speed = x; } }
                "overhang_fan_speed_pct" => { if let Ok(x) = v.parse() { f.overhang_fan_speed_pct = x; } }
                "aux_part_fan_pct" => { if let Ok(x) = v.parse() { f.aux_part_fan_pct = x; } }
                "exhaust_fan_pct" => { if let Ok(x) = v.parse() { f.exhaust_fan_pct = x; } }
                "override_retraction" => { if let Ok(b) = v.parse() { f.override_retraction = b; } }
                "retraction_length_override" => { if let Ok(x) = v.parse() { f.retraction_length_override = x; } }
                "retraction_speed_override" => { if let Ok(x) = v.parse() { f.retraction_speed_override = x; } }
                "deretraction_speed_override" => { if let Ok(x) = v.parse() { f.deretraction_speed_override = x; } }
                "z_hop_override" => { if let Ok(x) = v.parse() { f.z_hop_override = x; } }
                "wipe_distance_override" => { if let Ok(x) = v.parse() { f.wipe_distance_override = x; } }
                "minimal_purge_on_wipe_tower" => { if let Ok(x) = v.parse() { f.minimal_purge_on_wipe_tower = x; } }
                "cooling_moves" => { if let Ok(x) = v.parse() { f.cooling_moves = x; } }
                "ramming_volume_mm3" => { if let Ok(x) = v.parse() { f.ramming_volume_mm3 = x; } }
                "filament_start_gcode" => f.filament_start_gcode = unescape_ini_val(v),
                "filament_end_gcode" => f.filament_end_gcode = unescape_ini_val(v),
                _ => {}
            }
        }
        if added_custom {
            filaments.sort_by(|a, b| {
                a.display_name()
                    .to_ascii_lowercase()
                    .cmp(&b.display_name().to_ascii_lowercase())
            });
        }
    }

    pub fn load_overrides_into(filaments: &mut Vec<Self>) {
        if let Some(path) = filaments_overrides_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                Self::apply_overrides_str(filaments, &text);
            }
        }
    }

    pub fn save_overrides(filaments: &[Self]) {
        if let Some(path) = filaments_overrides_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, Self::serialize_overrides(filaments));
        }
    }
}

impl ProcessProfile {
    /// Returns the factory default process preset matching `name`, if any.
    pub fn default_for(name: &str) -> Option<Self> {
        Self::presets().into_iter().find(|p| p.name == name)
    }

    /// Serialize all fields of this process profile as `key=value\n` lines.
    pub fn serialize_fields(&self, out: &mut String) {
        use std::fmt::Write as _;
        let _ = writeln!(out, "layer_height={}", self.layer_height);
        let _ = writeln!(out, "first_layer_height={}", self.first_layer_height);
        let _ = writeln!(out, "line_width={}", self.line_width);
        let _ = writeln!(out, "first_layer_line_width={}", self.first_layer_line_width);
        let _ = writeln!(out, "outer_wall_line_width={}", self.outer_wall_line_width);
        let _ = writeln!(out, "inner_wall_line_width={}", self.inner_wall_line_width);
        let _ = writeln!(out, "top_surface_line_width={}", self.top_surface_line_width);
        let _ = writeln!(out, "infill_line_width={}", self.infill_line_width);
        let _ = writeln!(out, "solid_infill_line_width={}", self.solid_infill_line_width);
        let _ = writeln!(out, "support_line_width={}", self.support_line_width);
        let _ = writeln!(out, "bridge_line_width={}", self.bridge_line_width);
        let _ = writeln!(out, "seam_position={:?}", self.seam_position);
        let _ = writeln!(out, "staggered_inner_seams={}", self.staggered_inner_seams);
        let _ = writeln!(out, "seam_gap_pct={}", self.seam_gap_pct);
        let _ = writeln!(out, "scarf_seam={:?}", self.scarf_seam);
        let _ = writeln!(out, "scarf_length={}", self.scarf_length);
        let _ = writeln!(out, "scarf_angle_threshold={}", self.scarf_angle_threshold);
        let _ = writeln!(out, "scarf_steps={}", self.scarf_steps);
        let _ = writeln!(out, "scarf_speed={}", self.scarf_speed);
        let _ = writeln!(out, "scarf_flow_ratio={}", self.scarf_flow_ratio);
        let _ = writeln!(out, "role_based_wipe_speed={}", self.role_based_wipe_speed);
        let _ = writeln!(out, "wipe_speed_pct={}", self.wipe_speed_pct);
        let _ = writeln!(out, "wipe_on_loops={}", self.wipe_on_loops);
        let _ = writeln!(out, "wipe_inward={}", self.wipe_inward);
        let _ = writeln!(out, "wipe_before_external_loop={}", self.wipe_before_external_loop);
        let _ = writeln!(out, "wall_generator={:?}", self.wall_generator);
        let _ = writeln!(out, "wall_order={:?}", self.wall_order);
        let _ = writeln!(out, "wall_transition_length_pct={}", self.wall_transition_length_pct);
        let _ = writeln!(out, "wall_transition_threshold_angle={}", self.wall_transition_threshold_angle);
        let _ = writeln!(out, "min_wall_width_pct={}", self.min_wall_width_pct);
        let _ = writeln!(out, "min_feature_size_pct={}", self.min_feature_size_pct);
        let _ = writeln!(out, "only_one_wall_first_layer={}", self.only_one_wall_first_layer);
        let _ = writeln!(out, "extra_perimeters_on_overhangs={}", self.extra_perimeters_on_overhangs);
        let _ = writeln!(out, "precise_wall={}", self.precise_wall);
        let _ = writeln!(out, "precise_z_height={}", self.precise_z_height);
        let _ = writeln!(out, "resolution_mm={}", self.resolution_mm);
        let _ = writeln!(out, "slice_gap_closing_radius={}", self.slice_gap_closing_radius);
        let _ = writeln!(out, "arc_fitting={}", self.arc_fitting);
        let _ = writeln!(out, "overhang_reverse={}", self.overhang_reverse);
        let _ = writeln!(out, "overhang_reverse_threshold_pct={}", self.overhang_reverse_threshold_pct);
        let _ = writeln!(out, "elephant_foot_compensation={}", self.elephant_foot_compensation);
        let _ = writeln!(out, "elephant_foot_compensation_layers={}", self.elephant_foot_compensation_layers);
        let _ = writeln!(out, "xy_first_layer_compensation={}", self.xy_first_layer_compensation);
        let _ = writeln!(out, "xy_contour_compensation={}", self.xy_contour_compensation);
        let _ = writeln!(out, "xy_hole_compensation={}", self.xy_hole_compensation);
        let _ = writeln!(out, "convert_holes_to_polyholes={}", self.convert_holes_to_polyholes);
        let _ = writeln!(out, "ironing_enabled={}", self.ironing_enabled);
        let _ = writeln!(out, "ironing_type={:?}", self.ironing_type);
        let _ = writeln!(out, "ironing_pattern={:?}", self.ironing_pattern);
        let _ = writeln!(out, "ironing_angle={}", self.ironing_angle);
        let _ = writeln!(out, "ironing_inset={}", self.ironing_inset);
        let _ = writeln!(out, "ironing_speed={}", self.ironing_speed);
        let _ = writeln!(out, "ironing_flow_pct={}", self.ironing_flow_pct);
        let _ = writeln!(out, "ironing_spacing={}", self.ironing_spacing);
        let _ = writeln!(out, "bridge_flow={}", self.bridge_flow);
        let _ = writeln!(out, "bridge_density_pct={}", self.bridge_density_pct);
        let _ = writeln!(out, "bridge_angle_deg={}", self.bridge_angle_deg);
        let _ = writeln!(out, "thick_bridges={}", self.thick_bridges);
        let _ = writeln!(out, "counterbore_hole_bridging={:?}", self.counterbore_hole_bridging);
        let _ = writeln!(out, "first_layer_flow_ratio={}", self.first_layer_flow_ratio);
        let _ = writeln!(out, "top_solid_infill_flow_ratio={}", self.top_solid_infill_flow_ratio);
        let _ = writeln!(out, "bottom_solid_infill_flow_ratio={}", self.bottom_solid_infill_flow_ratio);
        let _ = writeln!(out, "avoid_crossing_wall={}", self.avoid_crossing_wall);
        let _ = writeln!(out, "avoid_crossing_wall_max_detour={}", self.avoid_crossing_wall_max_detour);
        let _ = writeln!(out, "wall_loops={}", self.wall_loops);
        let _ = writeln!(out, "alternate_extra_wall={}", self.alternate_extra_wall);
        let _ = writeln!(out, "ensure_vertical_shell_thickness={}", self.ensure_vertical_shell_thickness);
        let _ = writeln!(out, "detect_thin_wall={}", self.detect_thin_wall);
        let _ = writeln!(out, "only_one_wall_top={}", self.only_one_wall_top);
        let _ = writeln!(out, "detect_overhang_wall={}", self.detect_overhang_wall);
        let _ = writeln!(out, "top_shell_layers={}", self.top_shell_layers);
        let _ = writeln!(out, "top_shell_thickness={}", self.top_shell_thickness);
        let _ = writeln!(out, "bottom_shell_layers={}", self.bottom_shell_layers);
        let _ = writeln!(out, "bottom_shell_thickness={}", self.bottom_shell_thickness);
        let _ = writeln!(out, "top_surface_pattern={:?}", self.top_surface_pattern);
        let _ = writeln!(out, "bottom_surface_pattern={:?}", self.bottom_surface_pattern);
        let _ = writeln!(out, "sparse_infill_density={}", self.sparse_infill_density);
        let _ = writeln!(out, "sparse_infill_pattern={:?}", self.sparse_infill_pattern);
        let _ = writeln!(out, "fill_multiline={}", self.fill_multiline);
        let _ = writeln!(out, "infill_wall_overlap_pct={}", self.infill_wall_overlap_pct);
        let _ = writeln!(out, "top_bottom_infill_wall_overlap_pct={}", self.top_bottom_infill_wall_overlap_pct);
        let _ = writeln!(out, "infill_direction_deg={}", self.infill_direction_deg);
        let _ = writeln!(out, "infill_rotate_angle={}", self.infill_rotate_angle);
        let _ = writeln!(out, "infill_combination={}", self.infill_combination);
        let _ = writeln!(out, "solid_infill_threshold_area={}", self.solid_infill_threshold_area);
        let _ = writeln!(out, "detect_narrow_internal_solid_infill={}", self.detect_narrow_internal_solid_infill);
        let _ = writeln!(out, "filter_out_gap_fill={}", self.filter_out_gap_fill);
        let _ = writeln!(out, "first_layer_speed={}", self.first_layer_speed);
        let _ = writeln!(out, "first_layer_infill_speed={}", self.first_layer_infill_speed);
        let _ = writeln!(out, "slow_down_layers={}", self.slow_down_layers);
        let _ = writeln!(out, "outer_wall_speed={}", self.outer_wall_speed);
        let _ = writeln!(out, "inner_wall_speed={}", self.inner_wall_speed);
        let _ = writeln!(out, "small_perimeter_speed_pct={}", self.small_perimeter_speed_pct);
        let _ = writeln!(out, "small_perimeter_threshold={}", self.small_perimeter_threshold);
        let _ = writeln!(out, "infill_speed={}", self.infill_speed);
        let _ = writeln!(out, "solid_infill_speed={}", self.solid_infill_speed);
        let _ = writeln!(out, "top_surface_speed={}", self.top_surface_speed);
        let _ = writeln!(out, "gap_infill_speed={}", self.gap_infill_speed);
        let _ = writeln!(out, "bridge_speed={}", self.bridge_speed);
        let _ = writeln!(out, "internal_bridge_speed={}", self.internal_bridge_speed);
        let _ = writeln!(out, "enable_overhang_speed={}", self.enable_overhang_speed);
        let _ = writeln!(out, "overhang_speed_10_25={}", self.overhang_speed_10_25);
        let _ = writeln!(out, "overhang_speed_25_50={}", self.overhang_speed_25_50);
        let _ = writeln!(out, "overhang_speed_50_75={}", self.overhang_speed_50_75);
        let _ = writeln!(out, "overhang_speed_75_100={}", self.overhang_speed_75_100);
        let _ = writeln!(out, "support_speed={}", self.support_speed);
        let _ = writeln!(out, "support_interface_speed={}", self.support_interface_speed);
        let _ = writeln!(out, "travel_speed={}", self.travel_speed);
        let _ = writeln!(out, "travel_speed_z={}", self.travel_speed_z);
        let _ = writeln!(out, "normal_accel={}", self.normal_accel);
        let _ = writeln!(out, "outer_wall_accel={}", self.outer_wall_accel);
        let _ = writeln!(out, "inner_wall_accel={}", self.inner_wall_accel);
        let _ = writeln!(out, "sparse_infill_accel={}", self.sparse_infill_accel);
        let _ = writeln!(out, "internal_solid_infill_accel={}", self.internal_solid_infill_accel);
        let _ = writeln!(out, "bridge_accel={}", self.bridge_accel);
        let _ = writeln!(out, "first_layer_accel={}", self.first_layer_accel);
        let _ = writeln!(out, "top_surface_accel={}", self.top_surface_accel);
        let _ = writeln!(out, "travel_accel={}", self.travel_accel);
        let _ = writeln!(out, "accel_to_decel_enable={}", self.accel_to_decel_enable);
        let _ = writeln!(out, "accel_to_decel_factor={}", self.accel_to_decel_factor);
        let _ = writeln!(out, "extrusion_rate_smoothing={}", self.extrusion_rate_smoothing);
        let _ = writeln!(out, "xy_jerk={}", self.xy_jerk);
        let _ = writeln!(out, "first_layer_jerk={}", self.first_layer_jerk);
        let _ = writeln!(out, "outer_wall_jerk={}", self.outer_wall_jerk);
        let _ = writeln!(out, "inner_wall_jerk={}", self.inner_wall_jerk);
        let _ = writeln!(out, "infill_jerk={}", self.infill_jerk);
        let _ = writeln!(out, "top_surface_jerk={}", self.top_surface_jerk);
        let _ = writeln!(out, "travel_jerk={}", self.travel_jerk);
        let _ = writeln!(out, "enable_support={}", self.enable_support);
        let _ = writeln!(out, "support_type={:?}", self.support_type);
        let _ = writeln!(out, "support_style={:?}", self.support_style);
        let _ = writeln!(out, "support_pattern={:?}", self.support_pattern);
        let _ = writeln!(out, "support_base_pattern_spacing={}", self.support_base_pattern_spacing);
        let _ = writeln!(out, "overhang_threshold_deg={}", self.overhang_threshold_deg);
        let _ = writeln!(out, "support_on_build_plate_only={}", self.support_on_build_plate_only);
        let _ = writeln!(out, "support_critical_regions_only={}", self.support_critical_regions_only);
        let _ = writeln!(out, "support_threshold_overlap_pct={}", self.support_threshold_overlap_pct);
        let _ = writeln!(out, "remove_small_overhangs={}", self.remove_small_overhangs);
        let _ = writeln!(out, "dont_support_bridges={}", self.dont_support_bridges);
        let _ = writeln!(out, "max_bridge_length={}", self.max_bridge_length);
        let _ = writeln!(out, "support_density={}", self.support_density);
        let _ = writeln!(out, "support_wall_loops={}", self.support_wall_loops);
        let _ = writeln!(out, "support_expansion={}", self.support_expansion);
        let _ = writeln!(out, "raft_first_layer_density={}", self.raft_first_layer_density);
        let _ = writeln!(out, "raft_first_layer_expansion={}", self.raft_first_layer_expansion);
        let _ = writeln!(out, "raft_expansion={}", self.raft_expansion);
        let _ = writeln!(out, "support_interface_not_for_body={}", self.support_interface_not_for_body);
        let _ = writeln!(out, "support_top_z_distance={}", self.support_top_z_distance);
        let _ = writeln!(out, "support_bottom_z_distance={}", self.support_bottom_z_distance);
        let _ = writeln!(out, "support_interface_layers={}", self.support_interface_layers);
        let _ = writeln!(out, "support_interface_bottom_layers={}", self.support_interface_bottom_layers);
        let _ = writeln!(out, "support_interface_pattern={:?}", self.support_interface_pattern);
        let _ = writeln!(out, "support_interface_loop_pattern={}", self.support_interface_loop_pattern);
        let _ = writeln!(out, "support_interface_spacing={}", self.support_interface_spacing);
        let _ = writeln!(out, "support_bottom_interface_spacing={}", self.support_bottom_interface_spacing);
        let _ = writeln!(out, "support_xy_distance={}", self.support_xy_distance);
        let _ = writeln!(out, "support_object_first_layer_gap={}", self.support_object_first_layer_gap);
        let _ = writeln!(out, "independent_support_layer_height={}", self.independent_support_layer_height);
        let _ = writeln!(out, "tree_branch_angle={}", self.tree_branch_angle);
        let _ = writeln!(out, "tree_branch_diameter={}", self.tree_branch_diameter);
        let _ = writeln!(out, "tree_branch_diameter_angle={}", self.tree_branch_diameter_angle);
        let _ = writeln!(out, "tree_branch_distance={}", self.tree_branch_distance);
        let _ = writeln!(out, "tree_tip_diameter={}", self.tree_tip_diameter);
        let _ = writeln!(out, "tree_support_top_rate={}", self.tree_support_top_rate);
        let _ = writeln!(out, "tree_support_wall_count={}", self.tree_support_wall_count);
        let _ = writeln!(out, "tree_support_adaptive_layer_height={}", self.tree_support_adaptive_layer_height);
        let _ = writeln!(out, "tree_support_auto_brim={}", self.tree_support_auto_brim);
        let _ = writeln!(out, "tree_support_brim_width={}", self.tree_support_brim_width);
        let _ = writeln!(out, "support_ironing={}", self.support_ironing);
        let _ = writeln!(out, "support_ironing_pattern={:?}", self.support_ironing_pattern);
        let _ = writeln!(out, "support_ironing_flow_pct={}", self.support_ironing_flow_pct);
        let _ = writeln!(out, "support_ironing_spacing={}", self.support_ironing_spacing);
        let _ = writeln!(out, "min_fan_speed_pct={}", self.min_fan_speed_pct);
        let _ = writeln!(out, "max_fan_speed_pct={}", self.max_fan_speed_pct);
        let _ = writeln!(out, "disable_fan_first_layers={}", self.disable_fan_first_layers);
        let _ = writeln!(out, "full_fan_speed_at_layer={}", self.full_fan_speed_at_layer);
        let _ = writeln!(out, "overhang_fan_pct={}", self.overhang_fan_pct);
        let _ = writeln!(out, "aux_part_fan_pct={}", self.aux_part_fan_pct);
        let _ = writeln!(out, "exhaust_fan_pct={}", self.exhaust_fan_pct);
        let _ = writeln!(out, "slow_down_for_cooling={}", self.slow_down_for_cooling);
        let _ = writeln!(out, "min_layer_time_s={}", self.min_layer_time_s);
        let _ = writeln!(out, "min_print_speed={}", self.min_print_speed);
        let _ = writeln!(out, "prime_tower={}", self.prime_tower);
        let _ = writeln!(out, "prime_tower_width={}", self.prime_tower_width);
        let _ = writeln!(out, "prime_volume={}", self.prime_volume);
        let _ = writeln!(out, "wipe_tower_x={}", self.wipe_tower_x);
        let _ = writeln!(out, "wipe_tower_y={}", self.wipe_tower_y);
        let _ = writeln!(out, "wipe_tower_brim_width={}", self.wipe_tower_brim_width);
        let _ = writeln!(out, "wipe_tower_no_sparse_layers={}", self.wipe_tower_no_sparse_layers);
        let _ = writeln!(out, "wipe_tower_rotation_angle={}", self.wipe_tower_rotation_angle);
        let _ = writeln!(out, "wipe_tower_cone_angle={}", self.wipe_tower_cone_angle);
        let _ = writeln!(out, "wipe_tower_max_purge_speed={}", self.wipe_tower_max_purge_speed);
        let _ = writeln!(out, "support_filament={}", self.support_filament);
        let _ = writeln!(out, "support_interface_filament={}", self.support_interface_filament);
        let _ = writeln!(out, "flush_multiplier={}", self.flush_multiplier);
        let _ = writeln!(out, "flush_into_infill={}", self.flush_into_infill);
        let _ = writeln!(out, "flush_into_support={}", self.flush_into_support);
        let _ = writeln!(out, "flush_into_objects={}", self.flush_into_objects);
        let _ = writeln!(out, "enable_filament_ramming={}", self.enable_filament_ramming);
        let _ = writeln!(out, "interlocking_beam={}", self.interlocking_beam);
        let _ = writeln!(out, "interlocking_beam_width={}", self.interlocking_beam_width);
        let _ = writeln!(out, "interlocking_beam_layer_count={}", self.interlocking_beam_layer_count);
        let _ = writeln!(out, "ooze_prevention={}", self.ooze_prevention);
        let _ = writeln!(out, "standby_temperature_delta={}", self.standby_temperature_delta);
        let _ = writeln!(out, "adhesion={:?}", self.adhesion);
        let _ = writeln!(out, "skirt_type={:?}", self.skirt_type);
        let _ = writeln!(out, "skirt_loops={}", self.skirt_loops);
        let _ = writeln!(out, "skirt_height={}", self.skirt_height);
        let _ = writeln!(out, "skirt_distance={}", self.skirt_distance);
        let _ = writeln!(out, "min_skirt_length={}", self.min_skirt_length);
        let _ = writeln!(out, "draft_shield={:?}", self.draft_shield);
        let _ = writeln!(out, "brim_type={:?}", self.brim_type);
        let _ = writeln!(out, "brim_width={}", self.brim_width);
        let _ = writeln!(out, "brim_object_gap={}", self.brim_object_gap);
        let _ = writeln!(out, "brim_ears_max_angle={}", self.brim_ears_max_angle);
        let _ = writeln!(out, "brim_ears_detection_length={}", self.brim_ears_detection_length);
        let _ = writeln!(out, "raft_layers={}", self.raft_layers);
        let _ = writeln!(out, "raft_contact_z={}", self.raft_contact_z);
        let _ = writeln!(out, "print_sequence={:?}", self.print_sequence);
        let _ = writeln!(out, "spiral_vase_mode={}", self.spiral_vase_mode);
        let _ = writeln!(out, "fuzzy_skin={:?}", self.fuzzy_skin);
        let _ = writeln!(out, "fuzzy_skin_first_layer={}", self.fuzzy_skin_first_layer);
        let _ = writeln!(out, "fuzzy_skin_noise_type={:?}", self.fuzzy_skin_noise_type);
        let _ = writeln!(out, "fuzzy_skin_thickness={}", self.fuzzy_skin_thickness);
        let _ = writeln!(out, "fuzzy_skin_point_dist={}", self.fuzzy_skin_point_dist);
        let _ = writeln!(out, "reduce_infill_retraction={}", self.reduce_infill_retraction);
        let _ = writeln!(out, "exclude_objects={}", self.exclude_objects);
        let _ = writeln!(out, "slicing_mode={:?}", self.slicing_mode);
        let _ = writeln!(out, "label_objects={:?}", self.label_objects);
        let _ = writeln!(out, "verbose_gcode={}", self.verbose_gcode);
        let _ = writeln!(out, "gcode_add_line_number={}", self.gcode_add_line_number);
        let _ = writeln!(out, "internal_solid_infill_pattern={:?}", self.internal_solid_infill_pattern);
        let _ = writeln!(out, "infill_anchor_mm={}", self.infill_anchor_mm);
        let _ = writeln!(out, "infill_anchor_max_mm={}", self.infill_anchor_max_mm);
        let _ = writeln!(out, "slowdown_for_curled_perimeters={}", self.slowdown_for_curled_perimeters);
        let _ = writeln!(out, "initial_layer_travel_speed_pct={}", self.initial_layer_travel_speed_pct);
        let _ = writeln!(out, "gap_infill_accel={}", self.gap_infill_accel);
        let _ = writeln!(out, "skirt_start_angle_deg={}", self.skirt_start_angle_deg);
        let _ = writeln!(out, "brim_type_outer_only={}", self.brim_type_outer_only);
        let _ = writeln!(out, "timelapse_type_smooth={}", self.timelapse_type_smooth);
        let _ = writeln!(out, "filename_format={}", escape_ini_val(&self.filename_format));
    }

    /// Apply a single `key=value` pair onto this process profile (forward-compatible).
    pub fn apply_field(&mut self, k: &str, v: &str) {
        match k {
            "layer_height" => { if let Ok(x) = v.parse() { self.layer_height = x; } }
            "first_layer_height" => { if let Ok(x) = v.parse() { self.first_layer_height = x; } }
            "line_width" => { if let Ok(x) = v.parse() { self.line_width = x; } }
            "first_layer_line_width" => { if let Ok(x) = v.parse() { self.first_layer_line_width = x; } }
            "outer_wall_line_width" => { if let Ok(x) = v.parse() { self.outer_wall_line_width = x; } }
            "inner_wall_line_width" => { if let Ok(x) = v.parse() { self.inner_wall_line_width = x; } }
            "top_surface_line_width" => { if let Ok(x) = v.parse() { self.top_surface_line_width = x; } }
            "infill_line_width" => { if let Ok(x) = v.parse() { self.infill_line_width = x; } }
            "solid_infill_line_width" => { if let Ok(x) = v.parse() { self.solid_infill_line_width = x; } }
            "support_line_width" => { if let Ok(x) = v.parse() { self.support_line_width = x; } }
            "bridge_line_width" => { if let Ok(x) = v.parse() { self.bridge_line_width = x; } }
            "seam_position" => self.seam_position = match v {
                "Aligned" => SeamPosition::Aligned,
                "Nearest" => SeamPosition::Nearest,
                "Back" => SeamPosition::Back,
                "Random" => SeamPosition::Random,
                _ => self.seam_position,
            },
            "staggered_inner_seams" => { if let Ok(b) = v.parse() { self.staggered_inner_seams = b; } }
            "seam_gap_pct" => { if let Ok(x) = v.parse() { self.seam_gap_pct = x; } }
            "scarf_seam" => self.scarf_seam = match v {
                "None" => ScarfSeamMode::None,
                "Contour" => ScarfSeamMode::Contour,
                "ContourAndHole" => ScarfSeamMode::ContourAndHole,
                _ => self.scarf_seam,
            },
            "scarf_length" => { if let Ok(x) = v.parse() { self.scarf_length = x; } }
            "wall_generator" => self.wall_generator = match v {
                "Classic" => WallGenerator::Classic,
                "Arachne" => WallGenerator::Arachne,
                _ => self.wall_generator,
            },
            "wall_order" => self.wall_order = match v {
                "InnerOuter" => WallOrder::InnerOuter,
                "OuterInner" => WallOrder::OuterInner,
                "InnerOuterInner" => WallOrder::InnerOuterInner,
                _ => self.wall_order,
            },
            "precise_wall" => { if let Ok(b) = v.parse() { self.precise_wall = b; } }
            "precise_z_height" => { if let Ok(b) = v.parse() { self.precise_z_height = b; } }
            "resolution_mm" => { if let Ok(x) = v.parse() { self.resolution_mm = x; } }
            "arc_fitting" => { if let Ok(b) = v.parse() { self.arc_fitting = b; } }
            "elephant_foot_compensation" => { if let Ok(x) = v.parse() { self.elephant_foot_compensation = x; } }
            "xy_contour_compensation" => { if let Ok(x) = v.parse() { self.xy_contour_compensation = x; } }
            "xy_hole_compensation" => { if let Ok(x) = v.parse() { self.xy_hole_compensation = x; } }
            "ironing_enabled" => { if let Ok(b) = v.parse() { self.ironing_enabled = b; } }
            "ironing_type" => self.ironing_type = match v {
                "TopSurfaces" => IroningType::TopSurfaces,
                "TopmostSurface" => IroningType::TopmostSurface,
                "AllSolidLayers" => IroningType::AllSolidLayers,
                _ => self.ironing_type,
            },
            "ironing_speed" => { if let Ok(x) = v.parse() { self.ironing_speed = x; } }
            "ironing_flow_pct" => { if let Ok(x) = v.parse() { self.ironing_flow_pct = x; } }
            "ironing_spacing" => { if let Ok(x) = v.parse() { self.ironing_spacing = x; } }
            "bridge_flow" => { if let Ok(x) = v.parse() { self.bridge_flow = x; } }
            "bridge_density_pct" => { if let Ok(x) = v.parse() { self.bridge_density_pct = x; } }
            "bridge_angle_deg" => { if let Ok(x) = v.parse() { self.bridge_angle_deg = x; } }
            "thick_bridges" => { if let Ok(b) = v.parse() { self.thick_bridges = b; } }
            "counterbore_hole_bridging" => self.counterbore_hole_bridging = match v {
                "None" => CounterboreBridging::None,
                "Bridges" => CounterboreBridging::Bridges,
                "SacrificialLayer" => CounterboreBridging::SacrificialLayer,
                _ => self.counterbore_hole_bridging,
            },
            "first_layer_flow_ratio" => { if let Ok(x) = v.parse() { self.first_layer_flow_ratio = x; } }
            "top_solid_infill_flow_ratio" => { if let Ok(x) = v.parse() { self.top_solid_infill_flow_ratio = x; } }
            "bottom_solid_infill_flow_ratio" => { if let Ok(x) = v.parse() { self.bottom_solid_infill_flow_ratio = x; } }
            "avoid_crossing_wall" => { if let Ok(b) = v.parse() { self.avoid_crossing_wall = b; } }
            "avoid_crossing_wall_max_detour" => { if let Ok(x) = v.parse() { self.avoid_crossing_wall_max_detour = x; } }
            "wall_loops" => { if let Ok(x) = v.parse() { self.wall_loops = x; } }
            "alternate_extra_wall" => { if let Ok(b) = v.parse() { self.alternate_extra_wall = b; } }
            "ensure_vertical_shell_thickness" => { if let Ok(b) = v.parse() { self.ensure_vertical_shell_thickness = b; } }
            "detect_thin_wall" => { if let Ok(b) = v.parse() { self.detect_thin_wall = b; } }
            "only_one_wall_top" => { if let Ok(b) = v.parse() { self.only_one_wall_top = b; } }
            "detect_overhang_wall" => { if let Ok(b) = v.parse() { self.detect_overhang_wall = b; } }
            "top_shell_layers" => { if let Ok(x) = v.parse() { self.top_shell_layers = x; } }
            "top_shell_thickness" => { if let Ok(x) = v.parse() { self.top_shell_thickness = x; } }
            "bottom_shell_layers" => { if let Ok(x) = v.parse() { self.bottom_shell_layers = x; } }
            "bottom_shell_thickness" => { if let Ok(x) = v.parse() { self.bottom_shell_thickness = x; } }
            "top_surface_pattern" => self.top_surface_pattern = match v {
                "Monotonic" => SurfacePattern::Monotonic,
                "MonotonicLine" => SurfacePattern::MonotonicLine,
                "Rectilinear" => SurfacePattern::Rectilinear,
                "Concentric" => SurfacePattern::Concentric,
                _ => self.top_surface_pattern,
            },
            "bottom_surface_pattern" => self.bottom_surface_pattern = match v {
                "Monotonic" => SurfacePattern::Monotonic,
                "MonotonicLine" => SurfacePattern::MonotonicLine,
                "Rectilinear" => SurfacePattern::Rectilinear,
                "Concentric" => SurfacePattern::Concentric,
                _ => self.bottom_surface_pattern,
            },
            "sparse_infill_density" => { if let Ok(x) = v.parse() { self.sparse_infill_density = x; } }
            "sparse_infill_pattern" => self.sparse_infill_pattern = match v {
                "Gyroid" => InfillPattern::Gyroid,
                "Crosshatch" => InfillPattern::Crosshatch,
                "Grid" => InfillPattern::Grid,
                "Rectilinear" => InfillPattern::Rectilinear,
                "Honeycomb" => InfillPattern::Honeycomb,
                "Triangles" => InfillPattern::Triangles,
                "Lines" => InfillPattern::Lines,
                "Cubic" => InfillPattern::Cubic,
                "AdaptiveCubic" => InfillPattern::AdaptiveCubic,
                "Lightning" => InfillPattern::Lightning,
                "Concentric" => InfillPattern::Concentric,
                _ => self.sparse_infill_pattern,
            },
            "infill_wall_overlap_pct" => { if let Ok(x) = v.parse() { self.infill_wall_overlap_pct = x; } }
            "infill_direction_deg" => { if let Ok(x) = v.parse() { self.infill_direction_deg = x; } }
            "infill_combination" => { if let Ok(x) = v.parse() { self.infill_combination = x; } }
            "solid_infill_threshold_area" => { if let Ok(x) = v.parse() { self.solid_infill_threshold_area = x; } }
            "first_layer_speed" => { if let Ok(x) = v.parse() { self.first_layer_speed = x; } }
            "first_layer_infill_speed" => { if let Ok(x) = v.parse() { self.first_layer_infill_speed = x; } }
            "outer_wall_speed" => { if let Ok(x) = v.parse() { self.outer_wall_speed = x; } }
            "inner_wall_speed" => { if let Ok(x) = v.parse() { self.inner_wall_speed = x; } }
            "small_perimeter_speed_pct" => { if let Ok(x) = v.parse() { self.small_perimeter_speed_pct = x; } }
            "small_perimeter_threshold" => { if let Ok(x) = v.parse() { self.small_perimeter_threshold = x; } }
            "infill_speed" => { if let Ok(x) = v.parse() { self.infill_speed = x; } }
            "solid_infill_speed" => { if let Ok(x) = v.parse() { self.solid_infill_speed = x; } }
            "top_surface_speed" => { if let Ok(x) = v.parse() { self.top_surface_speed = x; } }
            "gap_infill_speed" => { if let Ok(x) = v.parse() { self.gap_infill_speed = x; } }
            "bridge_speed" => { if let Ok(x) = v.parse() { self.bridge_speed = x; } }
            "internal_bridge_speed" => { if let Ok(x) = v.parse() { self.internal_bridge_speed = x; } }
            "enable_overhang_speed" => { if let Ok(b) = v.parse() { self.enable_overhang_speed = b; } }
            "overhang_speed_10_25" => { if let Ok(x) = v.parse() { self.overhang_speed_10_25 = x; } }
            "overhang_speed_25_50" => { if let Ok(x) = v.parse() { self.overhang_speed_25_50 = x; } }
            "overhang_speed_50_75" => { if let Ok(x) = v.parse() { self.overhang_speed_50_75 = x; } }
            "overhang_speed_75_100" => { if let Ok(x) = v.parse() { self.overhang_speed_75_100 = x; } }
            "support_speed" => { if let Ok(x) = v.parse() { self.support_speed = x; } }
            "support_interface_speed" => { if let Ok(x) = v.parse() { self.support_interface_speed = x; } }
            "travel_speed" => { if let Ok(x) = v.parse() { self.travel_speed = x; } }
            "normal_accel" => { if let Ok(x) = v.parse() { self.normal_accel = x; } }
            "outer_wall_accel" => { if let Ok(x) = v.parse() { self.outer_wall_accel = x; } }
            "inner_wall_accel" => { if let Ok(x) = v.parse() { self.inner_wall_accel = x; } }
            "sparse_infill_accel" => { if let Ok(x) = v.parse() { self.sparse_infill_accel = x; } }
            "bridge_accel" => { if let Ok(x) = v.parse() { self.bridge_accel = x; } }
            "first_layer_accel" => { if let Ok(x) = v.parse() { self.first_layer_accel = x; } }
            "top_surface_accel" => { if let Ok(x) = v.parse() { self.top_surface_accel = x; } }
            "travel_accel" => { if let Ok(x) = v.parse() { self.travel_accel = x; } }
            "accel_to_decel_enable" => { if let Ok(b) = v.parse() { self.accel_to_decel_enable = b; } }
            "accel_to_decel_factor" => { if let Ok(x) = v.parse() { self.accel_to_decel_factor = x; } }
            "extrusion_rate_smoothing" => { if let Ok(x) = v.parse() { self.extrusion_rate_smoothing = x; } }
            "xy_jerk" => { if let Ok(x) = v.parse() { self.xy_jerk = x; } }
            "outer_wall_jerk" => { if let Ok(x) = v.parse() { self.outer_wall_jerk = x; } }
            "inner_wall_jerk" => { if let Ok(x) = v.parse() { self.inner_wall_jerk = x; } }
            "infill_jerk" => { if let Ok(x) = v.parse() { self.infill_jerk = x; } }
            "top_surface_jerk" => { if let Ok(x) = v.parse() { self.top_surface_jerk = x; } }
            "travel_jerk" => { if let Ok(x) = v.parse() { self.travel_jerk = x; } }
            "enable_support" => { if let Ok(b) = v.parse() { self.enable_support = b; } }
            "support_type" => self.support_type = match v {
                "NormalAuto" => SupportType::NormalAuto,
                "TreeAuto" => SupportType::TreeAuto,
                "TreeOrganic" => SupportType::TreeOrganic,
                "NormalManual" => SupportType::NormalManual,
                "TreeManual" => SupportType::TreeManual,
                _ => self.support_type,
            },
            "support_style" => self.support_style = match v {
                "Default" => SupportStyle::Default,
                "Grid" => SupportStyle::Grid,
                "Snug" => SupportStyle::Snug,
                "Organic" | "TreeOrganic" => SupportStyle::Organic,
                "TreeSlim" => SupportStyle::TreeSlim,
                "TreeStrong" => SupportStyle::TreeStrong,
                "TreeHybrid" => SupportStyle::TreeHybrid,
                _ => self.support_style,
            },
            "support_pattern" => self.support_pattern = match v {
                "Rectilinear" => SupportPattern::Rectilinear,
                "RectilinearGrid" => SupportPattern::RectilinearGrid,
                "Honeycomb" => SupportPattern::Honeycomb,
                "Lightning" => SupportPattern::Lightning,
                "Hollow" => SupportPattern::Hollow,
                _ => self.support_pattern,
            },
            "support_base_pattern_spacing" => { if let Ok(x) = v.parse() { self.support_base_pattern_spacing = x; } }
            "overhang_threshold_deg" => { if let Ok(x) = v.parse() { self.overhang_threshold_deg = x; } }
            "support_on_build_plate_only" => { if let Ok(b) = v.parse() { self.support_on_build_plate_only = b; } }
            "support_critical_regions_only" => { if let Ok(b) = v.parse() { self.support_critical_regions_only = b; } }
            "support_threshold_overlap_pct" => { if let Ok(x) = v.parse() { self.support_threshold_overlap_pct = x; } }
            "remove_small_overhangs" => { if let Ok(b) = v.parse() { self.remove_small_overhangs = b; } }
            "dont_support_bridges" => { if let Ok(b) = v.parse() { self.dont_support_bridges = b; } }
            "max_bridge_length" => { if let Ok(x) = v.parse() { self.max_bridge_length = x; } }
            "support_density" => { if let Ok(x) = v.parse() { self.support_density = x; } }
            "support_wall_loops" => { if let Ok(x) = v.parse() { self.support_wall_loops = x; } }
            "support_top_z_distance" => { if let Ok(x) = v.parse() { self.support_top_z_distance = x; } }
            "support_bottom_z_distance" => { if let Ok(x) = v.parse() { self.support_bottom_z_distance = x; } }
            "support_interface_layers" => { if let Ok(x) = v.parse() { self.support_interface_layers = x; } }
            "support_interface_bottom_layers" => { if let Ok(x) = v.parse() { self.support_interface_bottom_layers = x; } }
            "support_interface_spacing" => { if let Ok(x) = v.parse() { self.support_interface_spacing = x; } }
            "support_xy_distance" => { if let Ok(x) = v.parse() { self.support_xy_distance = x; } }
            "tree_branch_angle" => { if let Ok(x) = v.parse() { self.tree_branch_angle = x; } }
            "tree_branch_diameter" => { if let Ok(x) = v.parse() { self.tree_branch_diameter = x; } }
            "tree_branch_diameter_angle" => { if let Ok(x) = v.parse() { self.tree_branch_diameter_angle = x; } }
            "tree_branch_distance" => { if let Ok(x) = v.parse() { self.tree_branch_distance = x; } }
            "tree_tip_diameter" => { if let Ok(x) = v.parse() { self.tree_tip_diameter = x; } }
            "tree_support_auto_brim" => { if let Ok(b) = v.parse() { self.tree_support_auto_brim = b; } }
            "tree_support_brim_width" => { if let Ok(x) = v.parse() { self.tree_support_brim_width = x; } }
            "min_fan_speed_pct" => { if let Ok(x) = v.parse() { self.min_fan_speed_pct = x; } }
            "max_fan_speed_pct" => { if let Ok(x) = v.parse() { self.max_fan_speed_pct = x; } }
            "disable_fan_first_layers" => { if let Ok(x) = v.parse() { self.disable_fan_first_layers = x; } }
            "full_fan_speed_at_layer" => { if let Ok(x) = v.parse() { self.full_fan_speed_at_layer = x; } }
            "overhang_fan_pct" => { if let Ok(x) = v.parse() { self.overhang_fan_pct = x; } }
            "aux_part_fan_pct" => { if let Ok(x) = v.parse() { self.aux_part_fan_pct = x; } }
            "exhaust_fan_pct" => { if let Ok(x) = v.parse() { self.exhaust_fan_pct = x; } }
            "slow_down_for_cooling" => { if let Ok(b) = v.parse() { self.slow_down_for_cooling = b; } }
            "min_layer_time_s" => { if let Ok(x) = v.parse() { self.min_layer_time_s = x; } }
            "min_print_speed" => { if let Ok(x) = v.parse() { self.min_print_speed = x; } }
            "prime_tower" => { if let Ok(b) = v.parse() { self.prime_tower = b; } }
            "prime_tower_width" => { if let Ok(x) = v.parse() { self.prime_tower_width = x; } }
            "prime_volume" => { if let Ok(x) = v.parse() { self.prime_volume = x; } }
            "wipe_tower_x" => { if let Ok(x) = v.parse() { self.wipe_tower_x = x; } }
            "wipe_tower_y" => { if let Ok(x) = v.parse() { self.wipe_tower_y = x; } }
            "wipe_tower_brim_width" => { if let Ok(x) = v.parse() { self.wipe_tower_brim_width = x; } }
            "wipe_tower_no_sparse_layers" => { if let Ok(b) = v.parse() { self.wipe_tower_no_sparse_layers = b; } }
            "support_filament" => { if let Ok(x) = v.parse() { self.support_filament = x; } }
            "support_interface_filament" => { if let Ok(x) = v.parse() { self.support_interface_filament = x; } }
            "flush_into_infill" => { if let Ok(b) = v.parse() { self.flush_into_infill = b; } }
            "flush_into_support" => { if let Ok(b) = v.parse() { self.flush_into_support = b; } }
            "ooze_prevention" => { if let Ok(b) = v.parse() { self.ooze_prevention = b; } }
            "standby_temperature_delta" => { if let Ok(x) = v.parse() { self.standby_temperature_delta = x; } }
            "adhesion" => self.adhesion = match v {
                "None" => AdhesionType::None,
                "Skirt" => AdhesionType::Skirt,
                "Brim" => AdhesionType::Brim,
                "BrimEars" => AdhesionType::BrimEars,
                "Raft" => AdhesionType::Raft,
                _ => self.adhesion,
            },
            "skirt_loops" => { if let Ok(x) = v.parse() { self.skirt_loops = x; } }
            "skirt_height" => { if let Ok(x) = v.parse() { self.skirt_height = x; } }
            "skirt_distance" => { if let Ok(x) = v.parse() { self.skirt_distance = x; } }
            "draft_shield" => self.draft_shield = match v {
                "Disabled" => DraftShieldMode::Disabled,
                "Limited" => DraftShieldMode::Limited,
                "Enabled" => DraftShieldMode::Enabled,
                _ => self.draft_shield,
            },
            "brim_width" => { if let Ok(x) = v.parse() { self.brim_width = x; } }
            "brim_object_gap" => { if let Ok(x) = v.parse() { self.brim_object_gap = x; } }
            "brim_ears_max_angle" => { if let Ok(x) = v.parse() { self.brim_ears_max_angle = x; } }
            "brim_ears_detection_length" => { if let Ok(x) = v.parse() { self.brim_ears_detection_length = x; } }
            "raft_layers" => { if let Ok(x) = v.parse() { self.raft_layers = x; } }
            "raft_contact_z" => { if let Ok(x) = v.parse() { self.raft_contact_z = x; } }
            "print_sequence" => self.print_sequence = match v {
                "ByLayer" => PrintSequence::ByLayer,
                "ByObject" => PrintSequence::ByObject,
                _ => self.print_sequence,
            },
            "spiral_vase_mode" => { if let Ok(b) = v.parse() { self.spiral_vase_mode = b; } }
            "fuzzy_skin" => self.fuzzy_skin = match v {
                "None" => FuzzySkinMode::None,
                "Contour" => FuzzySkinMode::Contour,
                "AllWalls" => FuzzySkinMode::AllWalls,
                _ => self.fuzzy_skin,
            },
            "fuzzy_skin_first_layer" => { if let Ok(b) = v.parse() { self.fuzzy_skin_first_layer = b; } }
            "fuzzy_skin_noise_type" => self.fuzzy_skin_noise_type = match v {
                "Classic" => FuzzySkinNoise::Classic,
                "Perlin" => FuzzySkinNoise::Perlin,
                "Billow" => FuzzySkinNoise::Billow,
                "Ridged" => FuzzySkinNoise::Ridged,
                _ => self.fuzzy_skin_noise_type,
            },
            "fuzzy_skin_thickness" => { if let Ok(x) = v.parse() { self.fuzzy_skin_thickness = x; } }
            "fuzzy_skin_point_dist" => { if let Ok(x) = v.parse() { self.fuzzy_skin_point_dist = x; } }
            "reduce_infill_retraction" => { if let Ok(b) = v.parse() { self.reduce_infill_retraction = b; } }
            "exclude_objects" => { if let Ok(b) = v.parse() { self.exclude_objects = b; } }
            "role_based_wipe_speed" => { if let Ok(b) = v.parse() { self.role_based_wipe_speed = b; } }
            "wipe_speed_pct" => { if let Ok(x) = v.parse() { self.wipe_speed_pct = x; } }
            "wipe_on_loops" => { if let Ok(b) = v.parse() { self.wipe_on_loops = b; } }
            "wipe_inward" => { if let Ok(b) = v.parse() { self.wipe_inward = b; } }
            "wipe_before_external_loop" => { if let Ok(b) = v.parse() { self.wipe_before_external_loop = b; } }
            "wall_transition_length_pct" => { if let Ok(x) = v.parse() { self.wall_transition_length_pct = x; } }
            "min_wall_width_pct" => { if let Ok(x) = v.parse() { self.min_wall_width_pct = x; } }
            "slice_gap_closing_radius" => { if let Ok(x) = v.parse() { self.slice_gap_closing_radius = x; } }
            "overhang_reverse" => { if let Ok(b) = v.parse() { self.overhang_reverse = b; } }
            "overhang_reverse_threshold_pct" => { if let Ok(x) = v.parse() { self.overhang_reverse_threshold_pct = x; } }
            "internal_solid_infill_pattern" => self.internal_solid_infill_pattern = match v {
                "Monotonic" => SurfacePattern::Monotonic,
                "MonotonicLine" => SurfacePattern::MonotonicLine,
                "Rectilinear" => SurfacePattern::Rectilinear,
                "Concentric" => SurfacePattern::Concentric,
                _ => self.internal_solid_infill_pattern,
            },
            "infill_anchor_mm" => { if let Ok(x) = v.parse() { self.infill_anchor_mm = x; } }
            "infill_anchor_max_mm" => { if let Ok(x) = v.parse() { self.infill_anchor_max_mm = x; } }
            "slowdown_for_curled_perimeters" => { if let Ok(b) = v.parse() { self.slowdown_for_curled_perimeters = b; } }
            "initial_layer_travel_speed_pct" => { if let Ok(x) = v.parse() { self.initial_layer_travel_speed_pct = x; } }
            "gap_infill_accel" => { if let Ok(x) = v.parse() { self.gap_infill_accel = x; } }
            "support_interface_pattern" => self.support_interface_pattern = match v {
                "Auto" | "Hollow" => SupportInterfacePattern::Auto,
                "Rectilinear" => SupportInterfacePattern::Rectilinear,
                "Concentric" => SupportInterfacePattern::Concentric,
                "RectilinearInterlaced" => SupportInterfacePattern::RectilinearInterlaced,
                "Grid" | "RectilinearGrid" => SupportInterfacePattern::Grid,
                _ => self.support_interface_pattern,
            },
            "support_interface_loop_pattern" => { if let Ok(b) = v.parse() { self.support_interface_loop_pattern = b; } }
            "support_bottom_interface_spacing" => { if let Ok(x) = v.parse() { self.support_bottom_interface_spacing = x; } }
            "support_object_first_layer_gap" => { if let Ok(x) = v.parse() { self.support_object_first_layer_gap = x; } }
            "independent_support_layer_height" => { if let Ok(b) = v.parse() { self.independent_support_layer_height = b; } }
            "support_expansion" => { if let Ok(x) = v.parse() { self.support_expansion = x; } }
            "raft_first_layer_density" => { if let Ok(x) = v.parse() { self.raft_first_layer_density = x; } }
            "raft_first_layer_expansion" => { if let Ok(x) = v.parse() { self.raft_first_layer_expansion = x; } }
            "raft_expansion" => { if let Ok(x) = v.parse() { self.raft_expansion = x; } }
            "support_interface_not_for_body" => { if let Ok(b) = v.parse() { self.support_interface_not_for_body = b; } }
            "tree_support_top_rate" => { if let Ok(x) = v.parse() { self.tree_support_top_rate = x; } }
            "tree_support_wall_count" => { if let Ok(x) = v.parse() { self.tree_support_wall_count = x; } }
            "tree_support_adaptive_layer_height" => { if let Ok(b) = v.parse() { self.tree_support_adaptive_layer_height = b; } }
            "support_ironing" => { if let Ok(b) = v.parse() { self.support_ironing = b; } }
            "support_ironing_pattern" => self.support_ironing_pattern = match v {
                "Rectilinear" => SupportIroningPattern::Rectilinear,
                "Concentric" => SupportIroningPattern::Concentric,
                "RectilinearInterlaced" => SupportIroningPattern::RectilinearInterlaced,
                _ => self.support_ironing_pattern,
            },
            "support_ironing_flow_pct" => { if let Ok(x) = v.parse() { self.support_ironing_flow_pct = x; } }
            "support_ironing_spacing" => { if let Ok(x) = v.parse() { self.support_ironing_spacing = x; } }
            "skirt_start_angle_deg" => { if let Ok(x) = v.parse() { self.skirt_start_angle_deg = x; } }
            "brim_type_outer_only" => { if let Ok(b) = v.parse() { self.brim_type_outer_only = b; } }
            "timelapse_type_smooth" => { if let Ok(b) = v.parse() { self.timelapse_type_smooth = b; } }
            "filename_format" => self.filename_format = unescape_ini_val(v),
            "scarf_angle_threshold" => { if let Ok(x) = v.parse() { self.scarf_angle_threshold = x; } }
            "scarf_steps" => { if let Ok(x) = v.parse() { self.scarf_steps = x; } }
            "scarf_speed" => { if let Ok(x) = v.parse() { self.scarf_speed = x; } }
            "scarf_flow_ratio" => { if let Ok(x) = v.parse() { self.scarf_flow_ratio = x; } }
            "wall_transition_threshold_angle" => { if let Ok(x) = v.parse() { self.wall_transition_threshold_angle = x; } }
            "min_feature_size_pct" => { if let Ok(x) = v.parse() { self.min_feature_size_pct = x; } }
            "only_one_wall_first_layer" => { if let Ok(b) = v.parse() { self.only_one_wall_first_layer = b; } }
            "extra_perimeters_on_overhangs" => { if let Ok(b) = v.parse() { self.extra_perimeters_on_overhangs = b; } }
            "elephant_foot_compensation_layers" => { if let Ok(x) = v.parse() { self.elephant_foot_compensation_layers = x; } }
            "xy_first_layer_compensation" => { if let Ok(x) = v.parse() { self.xy_first_layer_compensation = x; } }
            "convert_holes_to_polyholes" => { if let Ok(b) = v.parse() { self.convert_holes_to_polyholes = b; } }
            "ironing_pattern" => self.ironing_pattern = match v {
                "Rectilinear" => IroningPattern::Rectilinear,
                "Concentric" => IroningPattern::Concentric,
                _ => self.ironing_pattern,
            },
            "ironing_angle" => { if let Ok(x) = v.parse() { self.ironing_angle = x; } }
            "ironing_inset" => { if let Ok(x) = v.parse() { self.ironing_inset = x; } }
            "fill_multiline" => { if let Ok(x) = v.parse() { self.fill_multiline = x; } }
            "top_bottom_infill_wall_overlap_pct" => { if let Ok(x) = v.parse() { self.top_bottom_infill_wall_overlap_pct = x; } }
            "infill_rotate_angle" => { if let Ok(x) = v.parse() { self.infill_rotate_angle = x; } }
            "detect_narrow_internal_solid_infill" => { if let Ok(b) = v.parse() { self.detect_narrow_internal_solid_infill = b; } }
            "filter_out_gap_fill" => { if let Ok(x) = v.parse() { self.filter_out_gap_fill = x; } }
            "slow_down_layers" => { if let Ok(x) = v.parse() { self.slow_down_layers = x; } }
            "travel_speed_z" => { if let Ok(x) = v.parse() { self.travel_speed_z = x; } }
            "internal_solid_infill_accel" => { if let Ok(x) = v.parse() { self.internal_solid_infill_accel = x; } }
            "first_layer_jerk" => { if let Ok(x) = v.parse() { self.first_layer_jerk = x; } }
            "wipe_tower_rotation_angle" => { if let Ok(x) = v.parse() { self.wipe_tower_rotation_angle = x; } }
            "wipe_tower_cone_angle" => { if let Ok(x) = v.parse() { self.wipe_tower_cone_angle = x; } }
            "wipe_tower_max_purge_speed" => { if let Ok(x) = v.parse() { self.wipe_tower_max_purge_speed = x; } }
            "flush_multiplier" => { if let Ok(x) = v.parse() { self.flush_multiplier = x; } }
            "flush_into_objects" => { if let Ok(b) = v.parse() { self.flush_into_objects = b; } }
            "enable_filament_ramming" => { if let Ok(b) = v.parse() { self.enable_filament_ramming = b; } }
            "interlocking_beam" => { if let Ok(b) = v.parse() { self.interlocking_beam = b; } }
            "interlocking_beam_width" => { if let Ok(x) = v.parse() { self.interlocking_beam_width = x; } }
            "interlocking_beam_layer_count" => { if let Ok(x) = v.parse() { self.interlocking_beam_layer_count = x; } }
            "skirt_type" => self.skirt_type = match v {
                "Combined" => SkirtType::Combined,
                "PerObject" => SkirtType::PerObject,
                _ => self.skirt_type,
            },
            "min_skirt_length" => { if let Ok(x) = v.parse() { self.min_skirt_length = x; } }
            "brim_type" => self.brim_type = match v {
                "Auto" => BrimType::Auto,
                "OuterOnly" => BrimType::OuterOnly,
                "InnerOnly" => BrimType::InnerOnly,
                "OuterAndInner" => BrimType::OuterAndInner,
                "NoBrim" => BrimType::NoBrim,
                _ => self.brim_type,
            },
            "slicing_mode" => self.slicing_mode = match v {
                "Regular" => SlicingMode::Regular,
                "EvenOdd" => SlicingMode::EvenOdd,
                "CloseHoles" => SlicingMode::CloseHoles,
                _ => self.slicing_mode,
            },
            "label_objects" => self.label_objects = match v {
                "Disabled" => LabelObjectsMode::Disabled,
                "OctoPrint" => LabelObjectsMode::OctoPrint,
                "Firmware" => LabelObjectsMode::Firmware,
                _ => self.label_objects,
            },
            "verbose_gcode" => { if let Ok(b) = v.parse() { self.verbose_gcode = b; } }
            "gcode_add_line_number" => { if let Ok(b) = v.parse() { self.gcode_add_line_number = b; } }
            _ => {}
        }
    }

    pub fn differs_from(&self, other: &Self) -> bool {
        let mut a = String::new();
        let mut b = String::new();
        self.serialize_fields(&mut a);
        other.serialize_fields(&mut b);
        a != b
    }

    pub fn serialize_overrides(processes: &[Self]) -> String {
        use std::fmt::Write as _;
        let defaults = Self::presets();
        let mut out = String::from("# FerriSlicer global process overrides\n");
        for p in processes {
            let is_mod = defaults
                .iter()
                .find(|d| d.name == p.name)
                .map_or(true, |d| p.differs_from(d));
            if !is_mod {
                continue;
            }
            let _ = writeln!(out, "\n[{}]", p.name);
            p.serialize_fields(&mut out);
        }
        out
    }

    pub fn apply_overrides_str(processes: &mut Vec<Self>, text: &str) {
        let mut cur_idx: Option<usize> = None;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                cur_idx = Some(
                    if let Some(idx) = processes.iter().position(|p| p.name == name) {
                        idx
                    } else {
                        let mut custom = Self::presets().remove(2);
                        custom.name = name.to_string();
                        processes.push(custom);
                        processes.len() - 1
                    },
                );
                continue;
            }
            let Some(idx) = cur_idx else { continue };
            let Some((k, v)) = line.split_once('=') else { continue };
            processes[idx].apply_field(k, v);
        }
    }

    pub fn load_overrides_into(processes: &mut Vec<Self>) {
        if let Some(path) = processes_overrides_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                Self::apply_overrides_str(processes, &text);
            }
        }
    }

    pub fn save_overrides(processes: &[Self]) {
        if let Some(path) = processes_overrides_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, Self::serialize_overrides(processes));
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct OrcaImportSummary {
    pub printers_imported: usize,
    pub filaments_imported: usize,
    pub processes_imported: usize,
    pub last_printer_idx: Option<usize>,
    pub last_filament_idx: Option<usize>,
    pub last_process_idx: Option<usize>,
}

/// External slicer origin detected from a config bundle or preset file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlicerSource {
    OrcaSlicer,
    BambuStudio,
    PrusaSlicer,
    SuperSlicer,
    External,
}

impl SlicerSource {
    pub fn label(self) -> &'static str {
        match self {
            SlicerSource::OrcaSlicer => "OrcaSlicer",
            SlicerSource::BambuStudio => "Bambu Studio",
            SlicerSource::PrusaSlicer => "PrusaSlicer",
            SlicerSource::SuperSlicer => "SuperSlicer",
            SlicerSource::External => "External Slicer",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            SlicerSource::OrcaSlicer => "[Orca]",
            SlicerSource::BambuStudio => "[Bambu]",
            SlicerSource::PrusaSlicer => "[Prusa]",
            SlicerSource::SuperSlicer => "[SuperSlicer]",
            SlicerSource::External => "[Imported]",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    Printer,
    Filament,
    Process,
}

impl ImportKind {
    pub fn label(self) -> &'static str {
        match self {
            ImportKind::Printer => "Printer",
            ImportKind::Filament => "Filament",
            ImportKind::Process => "Process",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTargetMode {
    CreateNew,
    OverwriteExisting,
}

/// Single parameter difference between an existing profile and an imported preset.
#[derive(Debug, Clone)]
pub struct ImportParamDiff {
    pub key: String,
    pub category: &'static str,
    pub label: &'static str,
    pub old_value: String,
    pub new_value: String,
    pub is_multiline: bool,
    pub selected: bool,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum StagedProfile {
    Printer(PrinterProfile),
    Filament(FilamentProfile),
    Process(ProcessProfile),
}

/// A parsed external preset awaiting user review before being added or merged.
#[derive(Debug, Clone)]
pub struct StagedImportItem {
    pub id: usize,
    pub kind: ImportKind,
    pub source: SlicerSource,
    pub include: bool,
    pub raw_name: String,
    pub suggested_new_name: String,
    pub mode: ImportTargetMode,
    pub target_idx: usize,
    pub matched_existing: bool,
    pub staged: StagedProfile,
    pub explicit_keys: std::collections::HashSet<String>,
    pub diffs: Vec<ImportParamDiff>,
}

type OrcaJsonMap = std::collections::HashMap<String, Vec<String>>;

/// Minimal zero-dependency parser for OrcaSlicer / Bambu Studio flat preset JSON objects
/// (handles strings with escapes, numbers, booleans, and string/number arrays).
fn parse_orca_json_map(text: &str) -> Result<OrcaJsonMap, String> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    let skip_ws = |idx: &mut usize| {
        while *idx < len && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
    };
    let parse_str = |idx: &mut usize| -> Result<String, String> {
        if *idx >= len || bytes[*idx] != b'"' {
            return Err("Expected '\"'".to_string());
        }
        *idx += 1;
        let mut s = String::new();
        while *idx < len {
            let b = bytes[*idx];
            *idx += 1;
            if b == b'"' {
                return Ok(s);
            }
            if b == b'\\' && *idx < len {
                let esc = bytes[*idx];
                *idx += 1;
                match esc {
                    b'n' => s.push('\n'),
                    b'r' => s.push('\r'),
                    b't' => s.push('\t'),
                    b'"' => s.push('"'),
                    b'\\' => s.push('\\'),
                    b'/' => s.push('/'),
                    other => s.push(other as char),
                }
            } else {
                // Handle UTF-8 bytes cleanly
                let start = *idx - 1;
                while *idx < len && bytes[*idx] != b'"' && bytes[*idx] != b'\\' {
                    *idx += 1;
                }
                if let Ok(chunk) = std::str::from_utf8(&bytes[start..*idx]) {
                    s.push_str(chunk);
                }
            }
        }
        Err("Unterminated JSON string".to_string())
    };
    let parse_atom = |idx: &mut usize| -> String {
        let start = *idx;
        while *idx < len
            && !matches!(bytes[*idx], b',' | b']' | b'}' | b' ' | b'\n' | b'\r' | b'\t')
        {
            *idx += 1;
        }
        String::from_utf8_lossy(&bytes[start..*idx]).to_string()
    };

    skip_ws(&mut i);
    if i >= len || bytes[i] != b'{' {
        return Err("Expected JSON object '{'".to_string());
    }
    i += 1;
    let mut map = OrcaJsonMap::new();
    loop {
        skip_ws(&mut i);
        if i >= len || bytes[i] == b'}' {
            break;
        }
        let key = parse_str(&mut i)?;
        skip_ws(&mut i);
        if i >= len || bytes[i] != b':' {
            return Err(format!("Expected ':' after key '{key}'"));
        }
        i += 1;
        skip_ws(&mut i);
        if i >= len {
            break;
        }
        let vals = if bytes[i] == b'"' {
            vec![parse_str(&mut i)?]
        } else if bytes[i] == b'[' {
            i += 1;
            let mut arr = Vec::new();
            loop {
                skip_ws(&mut i);
                if i >= len || bytes[i] == b']' {
                    if i < len {
                        i += 1;
                    }
                    break;
                }
                if bytes[i] == b'"' {
                    arr.push(parse_str(&mut i)?);
                } else if bytes[i] == b'{' || bytes[i] == b'[' {
                    // Skip nested object/array gracefully
                    let mut depth = 1usize;
                    i += 1;
                    while i < len && depth > 0 {
                        if bytes[i] == b'"' {
                            let _ = parse_str(&mut i);
                            continue;
                        }
                        if bytes[i] == b'{' || bytes[i] == b'[' {
                            depth += 1;
                        } else if bytes[i] == b'}' || bytes[i] == b']' {
                            depth -= 1;
                        }
                        i += 1;
                    }
                } else {
                    arr.push(parse_atom(&mut i));
                }
                skip_ws(&mut i);
                if i < len && bytes[i] == b',' {
                    i += 1;
                }
            }
            arr
        } else if bytes[i] == b'{' {
            let mut depth = 1usize;
            i += 1;
            while i < len && depth > 0 {
                if bytes[i] == b'"' {
                    let _ = parse_str(&mut i);
                    continue;
                }
                if bytes[i] == b'{' {
                    depth += 1;
                } else if bytes[i] == b'}' {
                    depth -= 1;
                }
                i += 1;
            }
            Vec::new()
        } else {
            vec![parse_atom(&mut i)]
        };
        map.insert(key, vals);
        skip_ws(&mut i);
        if i < len && bytes[i] == b',' {
            i += 1;
        }
    }
    Ok(map)
}

/// Parse a PrusaSlicer / SuperSlicer `.ini` config or config bundle into `(ImportKind, OrcaJsonMap)` sections.
fn parse_slicer_ini_sections(text: &str) -> (SlicerSource, Vec<(ImportKind, OrcaJsonMap)>) {
    let mut source = SlicerSource::PrusaSlicer;
    let lower_head: String = text.chars().take(400).collect::<String>().to_ascii_lowercase();
    if lower_head.contains("superslicer") {
        source = SlicerSource::SuperSlicer;
    } else if lower_head.contains("orcaslicer") {
        source = SlicerSource::OrcaSlicer;
    } else if lower_head.contains("bambu") {
        source = SlicerSource::BambuStudio;
    } else if !lower_head.contains("prusaslicer") {
        source = SlicerSource::External;
    }

    let mut sections: Vec<(Option<ImportKind>, Option<String>, OrcaJsonMap)> = Vec::new();
    let mut cur_kind: Option<ImportKind> = None;
    let mut cur_name: Option<String> = None;
    let mut cur_map = OrcaJsonMap::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if !cur_map.is_empty() {
                sections.push((cur_kind, cur_name.take(), std::mem::take(&mut cur_map)));
            }
            let header = &line[1..line.len() - 1];
            if let Some((sec_type, sec_name)) = header.split_once(':') {
                cur_kind = match sec_type.trim().to_ascii_lowercase().as_str() {
                    "printer" => Some(ImportKind::Printer),
                    "filament" => Some(ImportKind::Filament),
                    "print" | "process" => Some(ImportKind::Process),
                    _ => None,
                };
                cur_name = Some(sec_name.trim().to_string());
            } else {
                cur_kind = None;
                cur_name = None;
            }
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let val = unescape_ini_val(v.trim());
            if key == "bed_shape" {
                let pts: Vec<String> = val
                    .split(',')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect();
                cur_map.insert("printable_area".to_string(), pts);
            } else {
                cur_map.insert(key, vec![val]);
            }
        }
    }
    if !cur_map.is_empty() {
        sections.push((cur_kind, cur_name, cur_map));
    }

    let mut out = Vec::new();
    for (kind_opt, name_opt, mut map) in sections {
        if let Some(n) = name_opt {
            map.entry("name".to_string()).or_insert_with(|| vec![n]);
        }
        if let Some(k) = kind_opt {
            out.push((k, map));
        } else {
            // Flat INI file (PrusaSlicer "Export Config") may contain printer + filament + print keys together
            if map.contains_key("start_gcode")
                || map.contains_key("machine_start_gcode")
                || map.contains_key("printable_area")
                || map.contains_key("nozzle_diameter")
            {
                out.push((ImportKind::Printer, map.clone()));
            }
            if map.contains_key("filament_type")
                || map.contains_key("temperature")
                || map.contains_key("nozzle_temperature")
                || map.contains_key("extrusion_multiplier")
            {
                out.push((ImportKind::Filament, map.clone()));
            }
            if map.contains_key("layer_height")
                || map.contains_key("perimeters")
                || map.contains_key("wall_loops")
                || map.contains_key("fill_density")
            {
                out.push((ImportKind::Process, map));
            }
        }
    }
    (source, out)
}

fn orca_str(v: &OrcaJsonMap, key: &str) -> Option<String> {
    v.get(key).and_then(|arr| arr.first()).cloned()
}

fn orca_str_any(v: &OrcaJsonMap, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = orca_str(v, k) {
            return Some(s);
        }
    }
    None
}

fn orca_f32(v: &OrcaJsonMap, key: &str) -> Option<f32> {
    let s = orca_str(v, key)?;
    s.trim().trim_end_matches('%').parse::<f32>().ok()
}

fn orca_f32_any(v: &OrcaJsonMap, keys: &[&str]) -> Option<f32> {
    for k in keys {
        if let Some(x) = orca_f32(v, k) {
            return Some(x);
        }
    }
    None
}

fn orca_usize(v: &OrcaJsonMap, key: &str) -> Option<usize> {
    orca_f32(v, key).map(|x| x.max(0.0).round() as usize)
}

fn orca_usize_any(v: &OrcaJsonMap, keys: &[&str]) -> Option<usize> {
    for k in keys {
        if let Some(x) = orca_usize(v, k) {
            return Some(x);
        }
    }
    None
}

fn orca_bool(v: &OrcaJsonMap, key: &str) -> Option<bool> {
    let s = orca_str(v, key)?;
    match s.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn orca_bool_any(v: &OrcaJsonMap, keys: &[&str]) -> Option<bool> {
    for k in keys {
        if let Some(b) = orca_bool(v, k) {
            return Some(b);
        }
    }
    None
}

fn with_source_prefix(source: SlicerSource, raw_name: &str) -> String {
    let prefix = source.prefix();
    let trimmed = raw_name.trim();
    if trimmed.starts_with(prefix) {
        trimmed.to_string()
    } else {
        format!("{prefix} {trimmed}")
    }
}

fn parse_printer_into_staged(
    v: &OrcaJsonMap,
    source: SlicerSource,
    printers: &[PrinterProfile],
    active_printer: usize,
    id: usize,
) -> StagedImportItem {
    let raw_name = orca_str_any(v, &["name", "printer_settings_id", "printer_model"])
        .unwrap_or_else(|| format!("{} Printer", source.label()));
    let model = orca_str(v, "printer_model").unwrap_or_else(|| raw_name.clone());
    let inherits = orca_str(v, "inherits").unwrap_or_default();

    // Find best matching preset in FerriSlicer's database
    let matched_idx = printers.iter().position(|p| {
        let full = format!("{} {}", p.vendor, p.name);
        full.eq_ignore_ascii_case(&model)
            || full.eq_ignore_ascii_case(&raw_name)
            || (!inherits.is_empty()
                && inherits.to_ascii_lowercase().contains(&p.name.to_ascii_lowercase()))
            || raw_name.to_ascii_lowercase().contains(&p.name.to_ascii_lowercase())
    });

    let base_idx = matched_idx.unwrap_or_else(|| active_printer.min(printers.len().saturating_sub(1)));
    let mut p = printers[base_idx].clone();

    let (vendor, short_name) = if let Some((v_part, n_part)) = raw_name.split_once(' ') {
        if printers.iter().any(|x| x.vendor.eq_ignore_ascii_case(v_part)) {
            (v_part.to_string(), n_part.to_string())
        } else {
            (p.vendor.clone(), raw_name.clone())
        }
    } else {
        (p.vendor.clone(), raw_name.clone())
    };
    p.vendor = vendor;
    p.name = short_name.clone();

    let mut keys = std::collections::HashSet::new();

    if let Some(arr) = v.get("printable_area") {
        let mut max_x = 0.0_f32;
        let mut max_y = 0.0_f32;
        for s in arr {
            if let Some((xs, ys)) = s.split_once('x') {
                if let (Ok(x), Ok(y)) = (xs.parse::<f32>(), ys.parse::<f32>()) {
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if max_x >= 50.0 && max_y >= 50.0 {
            p.build_volume.x = max_x;
            p.build_volume.y = max_y;
            keys.insert("build_volume_x".into());
            keys.insert("build_volume_y".into());
        }
    }
    if let Some(z) = orca_f32_any(v, &["printable_height", "max_print_height"]) {
        if z >= 50.0 {
            p.build_volume.z = z;
            keys.insert("build_volume_z".into());
        }
    }
    if let Some(nd) = orca_f32(v, "nozzle_diameter") {
        if (0.15..=1.2).contains(&nd) {
            p.nozzle_diameter = nd;
            keys.insert("nozzle_diameter".into());
        }
    }
    if let Some(nt) = orca_str(v, "nozzle_type") {
        p.nozzle_type = match nt.to_ascii_lowercase().as_str() {
            s if s.contains("hardened") => NozzleType::HardenedSteel,
            s if s.contains("stainless") => NozzleType::StainlessSteel,
            s if s.contains("ruby") || s.contains("diamond") => NozzleType::TungstenCarbide,
            _ => NozzleType::Brass,
        };
        keys.insert("nozzle_type".into());
    }
    if let Some(et) = orca_str(v, "extruder_type") {
        p.extruder_type = if et.to_ascii_lowercase().contains("bowden") {
            ExtruderType::Bowden
        } else {
            ExtruderType::DirectDrive
        };
        keys.insert("extruder_type".into());
    }
    if let Some(fl) = orca_str(v, "gcode_flavor") {
        p.gcode_flavor = match fl.to_ascii_lowercase().as_str() {
            s if s.contains("klipper") => GcodeFlavor::Klipper,
            s if s.contains("bambu") => GcodeFlavor::Bambu,
            _ => GcodeFlavor::Marlin,
        };
        keys.insert("gcode_flavor".into());
    }
    if let Some(x) = orca_f32_any(v, &["machine_max_speed_x", "machine_max_feedrate_x"]) {
        if x > 10.0 { p.max_speed_mm_s = x; keys.insert("max_speed_mm_s".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["machine_max_speed_z", "machine_max_feedrate_z"]) {
        if x > 1.0 { p.max_speed_z = x; keys.insert("max_speed_z".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["machine_max_speed_e", "machine_max_feedrate_e"]) {
        if x > 5.0 { p.max_speed_e = x; keys.insert("max_speed_e".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_acceleration_x") {
        if x >= 200.0 { p.max_accel_mm_s2 = x; keys.insert("max_accel_mm_s2".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_acceleration_z") {
        if x >= 50.0 { p.max_accel_z = x; keys.insert("max_accel_z".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_acceleration_e") {
        if x >= 200.0 { p.max_accel_e = x; keys.insert("max_accel_e".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_jerk_x") {
        if x > 0.0 { p.max_jerk_xy = x; keys.insert("max_jerk_xy".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_jerk_z") {
        if x > 0.0 { p.max_jerk_z = x; keys.insert("max_jerk_z".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_jerk_e") {
        if x > 0.0 { p.max_jerk_e = x; keys.insert("max_jerk_e".into()); }
    }
    if let Some(x) = orca_f32(v, "machine_max_junction_deviation") {
        if x > 0.0 { p.max_junction_deviation = x; keys.insert("max_junction_deviation".into()); }
    }
    if let Some(x) = orca_f32(v, "min_layer_height") {
        if x >= 0.04 { p.min_layer_height = x; keys.insert("min_layer_height".into()); }
    }
    if let Some(x) = orca_f32(v, "max_layer_height") {
        if x >= 0.10 { p.max_layer_height = x; keys.insert("max_layer_height".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["retraction_length", "retract_length"]) {
        p.retraction_length = x;
        keys.insert("retraction_length".into());
    }
    if let Some(x) = orca_f32_any(v, &["retraction_speed", "retract_speed"]) {
        if x > 1.0 { p.retraction_speed = x; keys.insert("retraction_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["deretraction_speed", "deretract_speed"]) {
        p.deretraction_speed = if x > 1.0 { x } else { p.retraction_speed };
        keys.insert("deretraction_speed".into());
    }
    if let Some(x) = orca_f32_any(v, &["retraction_minimum_travel", "retract_before_travel"]) {
        p.min_travel_before_retract = x;
        keys.insert("min_travel_before_retract".into());
    }
    if let Some(b) = orca_bool_any(v, &["retract_when_changing_layer", "retract_layer_change"]) {
        p.retract_on_layer_change = b;
        keys.insert("retract_on_layer_change".into());
    }
    if let Some(x) = orca_f32(v, "retract_restart_extra") {
        p.retract_restart_extra = x;
        keys.insert("retract_restart_extra".into());
    }
    if let Some(x) = orca_f32_any(v, &["z_hop", "retract_lift"]) {
        p.z_hop = x;
        keys.insert("z_hop".into());
    }
    if let Some(zt) = orca_str(v, "z_hop_types") {
        p.z_hop_type = match zt.to_ascii_lowercase().as_str() {
            s if s.contains("slope") => ZHopType::Slope,
            s if s.contains("spiral") => ZHopType::Spiral,
            s if s.contains("normal") => ZHopType::Normal,
            _ => ZHopType::Auto,
        };
        keys.insert("z_hop_type".into());
    }
    if let Some(b) = orca_bool(v, "wipe") {
        p.wipe_while_retracting = b;
        keys.insert("wipe_while_retracting".into());
    }
    if let Some(x) = orca_f32(v, "wipe_distance") {
        p.wipe_distance = x;
        keys.insert("wipe_distance".into());
    }
    if let Some(x) = orca_f32(v, "z_offset") {
        p.z_offset = x;
        keys.insert("z_offset".into());
    }
    if let Some(b) = orca_bool(v, "use_relative_e_distances") {
        p.use_relative_e = b;
        keys.insert("use_relative_e".into());
    }
    if let Some(b) = orca_bool(v, "use_firmware_retraction") {
        p.use_firmware_retraction = b;
        keys.insert("use_firmware_retraction".into());
    }
    if let Some(b) = orca_bool(v, "emit_machine_limits_to_gcode") {
        p.emit_machine_limits_to_gcode = b;
        keys.insert("emit_machine_limits_to_gcode".into());
    }
    if let Some(b) = orca_bool(v, "disable_m73") {
        p.disable_m73 = b;
        keys.insert("disable_m73".into());
    }
    if let Some(b) = orca_bool(v, "auxiliary_fan") {
        p.has_auxiliary_fan = b;
        keys.insert("has_auxiliary_fan".into());
    }
    if let Some(b) = orca_bool(v, "support_air_filtration") {
        p.support_air_filtration = b;
        keys.insert("support_air_filtration".into());
    }
    if let Some(b) = orca_bool(v, "support_chamber_temp_control") {
        p.support_chamber_temp_control = b;
        keys.insert("support_chamber_temp_control".into());
    }
    if let Some(s) = orca_str_any(v, &["machine_start_gcode", "start_gcode"]) {
        if !s.is_empty() {
            p.machine_start_gcode = s;
            keys.insert("machine_start_gcode".into());
        }
    }
    if let Some(s) = orca_str_any(v, &["machine_end_gcode", "end_gcode"]) {
        if !s.is_empty() {
            p.machine_end_gcode = s;
            keys.insert("machine_end_gcode".into());
        }
    }
    if let Some(s) = orca_str_any(v, &["before_layer_change_gcode", "before_layer_gcode"]) {
        p.before_layer_change_gcode = s;
        keys.insert("before_layer_change_gcode".into());
    }
    if let Some(s) = orca_str_any(v, &["layer_change_gcode", "layer_gcode"]) {
        p.layer_change_gcode = s;
        keys.insert("layer_change_gcode".into());
    }
    if let Some(s) = orca_str_any(v, &["machine_pause_gcode", "pause_print_gcode"]) {
        p.pause_gcode = s;
        keys.insert("pause_gcode".into());
    }
    if let Some(s) = orca_str_any(v, &["change_filament_gcode", "toolchange_gcode"]) {
        p.tool_change_gcode = s;
        keys.insert("tool_change_gcode".into());
    }
    if let Some(s) = orca_str(v, "time_lapse_gcode") {
        p.timelapse_gcode = s;
        keys.insert("timelapse_gcode".into());
    }

    let suggested_new_name = with_source_prefix(source, &short_name);
    StagedImportItem {
        id,
        kind: ImportKind::Printer,
        source,
        include: true,
        raw_name,
        suggested_new_name,
        mode: ImportTargetMode::CreateNew,
        target_idx: base_idx,
        matched_existing: matched_idx.is_some(),
        staged: StagedProfile::Printer(p),
        explicit_keys: keys,
        diffs: Vec::new(),
    }
}

fn parse_filament_into_staged(
    v: &OrcaJsonMap,
    source: SlicerSource,
    filaments: &[FilamentProfile],
    active_filament: usize,
    id: usize,
) -> StagedImportItem {
    let raw_name = orca_str_any(v, &["name", "filament_settings_id"])
        .unwrap_or_else(|| format!("{} Filament", source.label()));
    let inherits = orca_str(v, "inherits").unwrap_or_default();

    let matched_idx = filaments.iter().position(|f| {
        let full = format!("{} {}", f.vendor, f.name);
        full.eq_ignore_ascii_case(&raw_name)
            || (!inherits.is_empty()
                && (inherits.to_ascii_lowercase().contains(&full.to_ascii_lowercase())
                    || inherits.to_ascii_lowercase().contains(&f.name.to_ascii_lowercase())))
            || raw_name.to_ascii_lowercase().contains(&full.to_ascii_lowercase())
    });

    let base_idx = matched_idx.unwrap_or_else(|| active_filament.min(filaments.len().saturating_sub(1)));
    let mut f = filaments[base_idx].clone();
    let mut keys = std::collections::HashSet::new();

    if let Some(vend) = orca_str(v, "filament_vendor") {
        if !vend.is_empty() {
            f.vendor = vend;
            keys.insert("vendor".into());
        }
    }
    f.name = raw_name.clone();
    if let Some(mat) = orca_str(v, "filament_type") {
        if !mat.is_empty() { f.material = mat; keys.insert("material".into()); }
    }
    if let Some(x) = orca_f32(v, "filament_diameter") {
        if x > 1.0 { f.diameter_mm = x; keys.insert("diameter_mm".into()); }
    }
    if let Some(x) = orca_f32(v, "filament_density") {
        if x > 0.5 { f.density_g_cm3 = x; keys.insert("density_g_cm3".into()); }
    }
    if let Some(x) = orca_f32(v, "filament_cost") {
        if x >= 0.0 { f.cost_per_kg = x; keys.insert("cost_per_kg".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["nozzle_temperature", "temperature"]) {
        if x >= 150.0 { f.nozzle_temp = x; keys.insert("nozzle_temp".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["nozzle_temperature_initial_layer", "first_layer_temperature"]) {
        if x >= 150.0 { f.first_layer_nozzle_temp = x; keys.insert("first_layer_nozzle_temp".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["hot_plate_temp", "bed_temperature"]) {
        f.bed_temp = x;
        keys.insert("bed_temp".into());
    }
    if let Some(x) = orca_f32_any(v, &["hot_plate_temp_initial_layer", "first_layer_bed_temperature"]) {
        f.first_layer_bed_temp = x;
        keys.insert("first_layer_bed_temp".into());
    }
    if let Some(x) = orca_f32(v, "chamber_temperature") {
        f.chamber_temp = x;
        keys.insert("chamber_temp".into());
    }
    if let Some(x) = orca_f32(v, "temperature_vitrification") {
        if x > 20.0 { f.softening_temp = x; keys.insert("softening_temp".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["filament_flow_ratio", "extrusion_multiplier"]) {
        if x > 0.5 { f.flow_ratio = x; keys.insert("flow_ratio".into()); }
    }
    if let Some(x) = orca_f32(v, "filament_max_volumetric_speed") {
        if x > 1.0 { f.max_volumetric_speed = x; keys.insert("max_volumetric_speed".into()); }
    }
    if let Some(b) = orca_bool(v, "enable_pressure_advance") {
        f.pressure_advance_enabled = b;
        keys.insert("pressure_advance_enabled".into());
    }
    if let Some(x) = orca_f32(v, "pressure_advance") {
        f.pressure_advance = x;
        keys.insert("pressure_advance".into());
    }
    if let Some(x) = orca_f32(v, "filament_shrink") {
        if x > 80.0 { f.shrinkage_xy_pct = x; keys.insert("shrinkage_xy_pct".into()); }
    }
    if let Some(x) = orca_f32(v, "filament_shrinkage_compensation_z") {
        if x > 80.0 { f.shrinkage_z_pct = x; keys.insert("shrinkage_z_pct".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["fan_min_speed", "min_fan_speed"]) {
        f.min_fan_speed_pct = x;
        keys.insert("min_fan_speed_pct".into());
    }
    if let Some(x) = orca_f32_any(v, &["fan_max_speed", "max_fan_speed"]) {
        f.fan_percent = x;
        keys.insert("fan_percent".into());
    }
    if let Some(x) = orca_usize_any(v, &["close_fan_the_first_x_layers", "disable_fan_first_layers"]) {
        f.no_cooling_first_layers = x;
        keys.insert("no_cooling_first_layers".into());
    }
    if let Some(x) = orca_usize(v, "full_fan_speed_layer") {
        f.full_fan_speed_at_layer = x;
        keys.insert("full_fan_speed_at_layer".into());
    }
    if let Some(x) = orca_f32_any(v, &["overhang_fan_speed", "bridge_fan_speed"]) {
        f.overhang_fan_speed_pct = x;
        keys.insert("overhang_fan_speed_pct".into());
    }
    if let Some(x) = orca_f32(v, "additional_cooling_fan_speed") {
        f.aux_part_fan_pct = x;
        keys.insert("aux_part_fan_pct".into());
    }
    if let Some(x) = orca_f32(v, "during_print_exhaust_fan_speed") {
        f.exhaust_fan_pct = x;
        keys.insert("exhaust_fan_pct".into());
    }
    if let Some(b) = orca_bool_any(v, &["slow_down_for_layer_cooling", "cooling"]) {
        f.slow_down_for_layer_cooling = b;
        keys.insert("slow_down_for_layer_cooling".into());
    }
    if let Some(x) = orca_f32_any(v, &["slow_down_layer_time", "slowdown_below_layer_time"]) {
        f.fan_min_layer_time_s = x;
        keys.insert("fan_min_layer_time_s".into());
    }
    if let Some(x) = orca_f32_any(v, &["slow_down_min_speed", "min_print_speed"]) {
        f.slow_down_min_speed = x;
        keys.insert("slow_down_min_speed".into());
    }
    if let Some(x) = orca_f32_any(v, &["filament_retraction_length", "filament_retract_length"]) {
        if x >= 0.0 {
            f.override_retraction = true;
            f.retraction_length_override = x;
            keys.insert("retraction_length_override".into());
        }
    }
    if let Some(x) = orca_f32_any(v, &["filament_retraction_speed", "filament_retract_speed"]) {
        if x > 1.0 {
            f.retraction_speed_override = x;
            keys.insert("retraction_speed_override".into());
        }
    }
    if let Some(x) = orca_f32_any(v, &["filament_z_hop", "filament_retract_lift"]) {
        if x >= 0.0 {
            f.z_hop_override = x;
            keys.insert("z_hop_override".into());
        }
    }
    if let Some(s) = orca_str_any(v, &["filament_start_gcode", "start_filament_gcode"]) {
        f.filament_start_gcode = s;
        keys.insert("filament_start_gcode".into());
    }
    if let Some(s) = orca_str_any(v, &["filament_end_gcode", "end_filament_gcode"]) {
        f.filament_end_gcode = s;
        keys.insert("filament_end_gcode".into());
    }

    let suggested_new_name = with_source_prefix(source, &raw_name);
    StagedImportItem {
        id,
        kind: ImportKind::Filament,
        source,
        include: true,
        raw_name,
        suggested_new_name,
        mode: ImportTargetMode::CreateNew,
        target_idx: base_idx,
        matched_existing: matched_idx.is_some(),
        staged: StagedProfile::Filament(f),
        explicit_keys: keys,
        diffs: Vec::new(),
    }
}

fn parse_process_into_staged(
    v: &OrcaJsonMap,
    source: SlicerSource,
    processes: &[ProcessProfile],
    active_process: usize,
    id: usize,
) -> StagedImportItem {
    let raw_name = orca_str_any(v, &["name", "print_settings_id"])
        .unwrap_or_else(|| format!("{} Process", source.label()));
    let inherits = orca_str(v, "inherits").unwrap_or_default();

    let matched_idx = processes.iter().position(|p| {
        p.name.eq_ignore_ascii_case(&raw_name)
            || (!inherits.is_empty()
                && inherits.to_ascii_lowercase().contains(&p.name.to_ascii_lowercase()))
            || raw_name.to_ascii_lowercase().contains(&p.name.to_ascii_lowercase())
    });

    let base_idx = matched_idx.unwrap_or_else(|| active_process.min(processes.len().saturating_sub(1)));
    let mut p = processes[base_idx].clone();
    p.name = raw_name.clone();
    let mut keys = std::collections::HashSet::new();

    if let Some(x) = orca_f32(v, "layer_height") {
        if x >= 0.04 { p.layer_height = x; keys.insert("layer_height".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["initial_layer_print_height", "first_layer_height"]) {
        if x >= 0.05 { p.first_layer_height = x; keys.insert("first_layer_height".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["line_width", "extrusion_width"]) {
        if x >= 0.2 { p.line_width = x; keys.insert("line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["initial_layer_line_width", "first_layer_extrusion_width"]) {
        if x >= 0.2 { p.first_layer_line_width = x; keys.insert("first_layer_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["outer_wall_line_width", "external_perimeter_extrusion_width"]) {
        if x >= 0.2 { p.outer_wall_line_width = x; keys.insert("outer_wall_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["inner_wall_line_width", "perimeter_extrusion_width"]) {
        if x >= 0.2 { p.inner_wall_line_width = x; keys.insert("inner_wall_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["top_surface_line_width", "top_infill_extrusion_width"]) {
        if x >= 0.2 { p.top_surface_line_width = x; keys.insert("top_surface_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["sparse_infill_line_width", "infill_extrusion_width"]) {
        if x >= 0.2 { p.infill_line_width = x; keys.insert("infill_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["internal_solid_infill_line_width", "solid_infill_extrusion_width"]) {
        if x >= 0.2 { p.solid_infill_line_width = x; keys.insert("solid_infill_line_width".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["support_line_width", "support_material_extrusion_width"]) {
        if x >= 0.2 { p.support_line_width = x; keys.insert("support_line_width".into()); }
    }
    if let Some(x) = orca_usize_any(v, &["wall_loops", "perimeters"]) {
        p.wall_loops = x.clamp(1, 12);
        keys.insert("wall_loops".into());
    }
    if let Some(x) = orca_usize_any(v, &["top_shell_layers", "top_solid_layers"]) {
        p.top_shell_layers = x;
        keys.insert("top_shell_layers".into());
    }
    if let Some(x) = orca_usize_any(v, &["bottom_shell_layers", "bottom_solid_layers"]) {
        p.bottom_shell_layers = x;
        keys.insert("bottom_shell_layers".into());
    }
    if let Some(x) = orca_f32_any(v, &["sparse_infill_density", "fill_density"]) {
        p.sparse_infill_density = x;
        keys.insert("sparse_infill_density".into());
    }
    if let Some(pat) = orca_str_any(v, &["sparse_infill_pattern", "fill_pattern"]) {
        p.sparse_infill_pattern = match pat.to_ascii_lowercase().as_str() {
            "gyroid" => InfillPattern::Gyroid,
            "crosshatch" => InfillPattern::Crosshatch,
            "grid" => InfillPattern::Grid,
            "rectilinear" => InfillPattern::Rectilinear,
            "honeycomb" => InfillPattern::Honeycomb,
            "triangles" => InfillPattern::Triangles,
            "line" | "lines" => InfillPattern::Lines,
            "cubic" => InfillPattern::Cubic,
            "adaptivecubic" => InfillPattern::AdaptiveCubic,
            "lightning" => InfillPattern::Lightning,
            "concentric" => InfillPattern::Concentric,
            _ => p.sparse_infill_pattern,
        };
        keys.insert("sparse_infill_pattern".into());
    }
    if let Some(x) = orca_f32_any(v, &["initial_layer_speed", "first_layer_speed"]) {
        if x > 5.0 { p.first_layer_speed = x; keys.insert("first_layer_speed".into()); }
    }
    if let Some(x) = orca_f32(v, "initial_layer_infill_speed") {
        if x > 5.0 { p.first_layer_infill_speed = x; keys.insert("first_layer_infill_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["outer_wall_speed", "external_perimeter_speed"]) {
        if x > 5.0 { p.outer_wall_speed = x; keys.insert("outer_wall_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["inner_wall_speed", "perimeter_speed"]) {
        if x > 5.0 { p.inner_wall_speed = x; keys.insert("inner_wall_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["sparse_infill_speed", "infill_speed"]) {
        if x > 5.0 { p.infill_speed = x; keys.insert("infill_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["internal_solid_infill_speed", "solid_infill_speed"]) {
        if x > 5.0 { p.solid_infill_speed = x; keys.insert("solid_infill_speed".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["top_surface_speed", "top_solid_infill_speed"]) {
        if x > 5.0 { p.top_surface_speed = x; keys.insert("top_surface_speed".into()); }
    }
    if let Some(x) = orca_f32(v, "bridge_speed") {
        if x > 5.0 { p.bridge_speed = x; keys.insert("bridge_speed".into()); }
    }
    if let Some(x) = orca_f32(v, "travel_speed") {
        if x > 10.0 { p.travel_speed = x; keys.insert("travel_speed".into()); }
    }
    if let Some(x) = orca_f32(v, "default_acceleration") {
        if x >= 200.0 { p.normal_accel = x; keys.insert("normal_accel".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["outer_wall_acceleration", "external_perimeter_acceleration"]) {
        if x >= 200.0 { p.outer_wall_accel = x; keys.insert("outer_wall_accel".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["inner_wall_acceleration", "perimeter_acceleration"]) {
        if x >= 200.0 { p.inner_wall_accel = x; keys.insert("inner_wall_accel".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["initial_layer_acceleration", "first_layer_acceleration"]) {
        if x >= 200.0 { p.first_layer_accel = x; keys.insert("first_layer_accel".into()); }
    }
    if let Some(x) = orca_f32_any(v, &["top_surface_acceleration", "top_solid_infill_acceleration"]) {
        if x >= 200.0 { p.top_surface_accel = x; keys.insert("top_surface_accel".into()); }
    }
    if let Some(x) = orca_f32(v, "travel_acceleration") {
        if x >= 200.0 { p.travel_accel = x; keys.insert("travel_accel".into()); }
    }
    if let Some(b) = orca_bool_any(v, &["enable_support", "support_material"]) {
        p.enable_support = b;
        keys.insert("enable_support".into());
    }
    if let Some(st) = orca_str(v, "support_type") {
        p.support_type = match st.to_ascii_lowercase().as_str() {
            "normal(auto)" => SupportType::NormalAuto,
            "tree(auto)" => SupportType::TreeAuto,
            "normal(manual)" => SupportType::NormalManual,
            "tree(manual)" => SupportType::TreeManual,
            _ => p.support_type,
        };
        keys.insert("support_type".into());
    }
    if let Some(ss) = orca_str_any(v, &["support_style", "support_material_style"]) {
        p.support_style = match ss.to_ascii_lowercase().as_str() {
            "grid" => SupportStyle::Grid,
            "snug" => SupportStyle::Snug,
            "organic" => SupportStyle::Organic,
            "tree_slim" => SupportStyle::TreeSlim,
            "tree_strong" => SupportStyle::TreeStrong,
            "tree_hybrid" => SupportStyle::TreeHybrid,
            _ => SupportStyle::Default,
        };
        keys.insert("support_style".into());
    }
    if let Some(x) = orca_f32_any(v, &["support_threshold_angle", "support_material_threshold"]) {
        p.overhang_threshold_deg = x;
        keys.insert("overhang_threshold_deg".into());
    }
    if let Some(b) = orca_bool_any(v, &["support_on_build_plate_only", "support_material_buildplate_only"]) {
        p.support_on_build_plate_only = b;
        keys.insert("support_on_build_plate_only".into());
    }
    if let Some(b) = orca_bool(v, "support_critical_regions_only") {
        p.support_critical_regions_only = b;
        keys.insert("support_critical_regions_only".into());
    }
    if let Some(b) = orca_bool(v, "support_remove_small_overhang") {
        p.remove_small_overhangs = b;
        keys.insert("remove_small_overhangs".into());
    }
    if let Some(b) = orca_bool_any(v, &["bridge_no_support", "dont_support_bridges"]) {
        p.dont_support_bridges = b;
        keys.insert("dont_support_bridges".into());
    }
    if let Some(x) = orca_f32_any(v, &["support_top_z_distance", "support_material_contact_distance"]) {
        p.support_top_z_distance = x;
        keys.insert("support_top_z_distance".into());
    }
    if let Some(x) = orca_f32(v, "support_bottom_z_distance") {
        p.support_bottom_z_distance = x;
        keys.insert("support_bottom_z_distance".into());
    }
    if let Some(x) = orca_usize_any(v, &["support_interface_top_layers", "support_material_interface_layers"]) {
        p.support_interface_layers = x;
        keys.insert("support_interface_layers".into());
    }
    if let Some(x) = orca_usize(v, "support_interface_bottom_layers") {
        p.support_interface_bottom_layers = x;
        keys.insert("support_interface_bottom_layers".into());
    }
    if let Some(x) = orca_f32_any(v, &["support_interface_spacing", "support_material_interface_spacing"]) {
        p.support_interface_spacing = x;
        keys.insert("support_interface_spacing".into());
    }
    if let Some(x) = orca_f32_any(v, &["support_object_xy_distance", "support_material_xy_spacing"]) {
        p.support_xy_distance = x;
        keys.insert("support_xy_distance".into());
    }
    if let Some(x) = orca_usize(v, "raft_layers") {
        p.raft_layers = x;
        keys.insert("raft_layers".into());
    }
    if let Some(x) = orca_f32(v, "raft_contact_distance") {
        p.raft_contact_z = x;
        keys.insert("raft_contact_z".into());
    }
    if let Some(x) = orca_f32(v, "raft_expansion") {
        p.raft_expansion = x;
        keys.insert("raft_expansion".into());
    }
    if let Some(bt) = orca_str(v, "brim_type") {
        match bt.to_ascii_lowercase().as_str() {
            "brim_ears" => {
                p.adhesion = AdhesionType::BrimEars;
            }
            "outer_only" => {
                p.adhesion = AdhesionType::Brim;
                p.brim_type = BrimType::OuterOnly;
            }
            "inner_only" => {
                p.adhesion = AdhesionType::Brim;
                p.brim_type = BrimType::InnerOnly;
            }
            "outer_and_inner" => {
                p.adhesion = AdhesionType::BrimInnerOuter;
                p.brim_type = BrimType::OuterAndInner;
            }
            "no_brim" => {
                p.brim_type = BrimType::NoBrim;
            }
            _ => {
                p.brim_type = BrimType::Auto;
            }
        }
        keys.insert("brim_type".into());
    }
    if let Some(x) = orca_f32(v, "brim_width") {
        p.brim_width = x;
        keys.insert("brim_width".into());
    }
    if let Some(x) = orca_usize_any(v, &["skirt_loops", "skirts"]) {
        p.skirt_loops = x;
        keys.insert("skirt_loops".into());
    }
    if let Some(x) = orca_f32(v, "skirt_distance") {
        p.skirt_distance = x;
        keys.insert("skirt_distance".into());
    }
    if let Some(b) = orca_bool_any(v, &["spiral_mode", "spiral_vase"]) {
        p.spiral_vase_mode = b;
        keys.insert("spiral_vase_mode".into());
    }

    let suggested_new_name = with_source_prefix(source, &raw_name);
    StagedImportItem {
        id,
        kind: ImportKind::Process,
        source,
        include: true,
        raw_name,
        suggested_new_name,
        mode: ImportTargetMode::CreateNew,
        target_idx: base_idx,
        matched_existing: matched_idx.is_some(),
        staged: StagedProfile::Process(p),
        explicit_keys: keys,
        diffs: Vec::new(),
    }
}

fn push_diff_f32(
    diffs: &mut Vec<ImportParamDiff>,
    explicit: &std::collections::HashSet<String>,
    key: &str,
    category: &'static str,
    label: &'static str,
    old_v: f32,
    new_v: f32,
    unit: &str,
    prec: usize,
) {
    if explicit.contains(key) && (old_v - new_v).abs() > 1e-4 {
        diffs.push(ImportParamDiff {
            key: key.to_string(),
            category,
            label,
            old_value: format!("{old_v:.prec$}{unit}"),
            new_value: format!("{new_v:.prec$}{unit}"),
            is_multiline: false,
            selected: true,
        });
    }
}

fn push_diff_usize(
    diffs: &mut Vec<ImportParamDiff>,
    explicit: &std::collections::HashSet<String>,
    key: &str,
    category: &'static str,
    label: &'static str,
    old_v: usize,
    new_v: usize,
) {
    if explicit.contains(key) && old_v != new_v {
        diffs.push(ImportParamDiff {
            key: key.to_string(),
            category,
            label,
            old_value: old_v.to_string(),
            new_value: new_v.to_string(),
            is_multiline: false,
            selected: true,
        });
    }
}

fn push_diff_bool(
    diffs: &mut Vec<ImportParamDiff>,
    explicit: &std::collections::HashSet<String>,
    key: &str,
    category: &'static str,
    label: &'static str,
    old_v: bool,
    new_v: bool,
) {
    if explicit.contains(key) && old_v != new_v {
        diffs.push(ImportParamDiff {
            key: key.to_string(),
            category,
            label,
            old_value: if old_v { "Enabled" } else { "Disabled" }.to_string(),
            new_value: if new_v { "Enabled" } else { "Disabled" }.to_string(),
            is_multiline: false,
            selected: true,
        });
    }
}

fn push_diff_str(
    diffs: &mut Vec<ImportParamDiff>,
    explicit: &std::collections::HashSet<String>,
    key: &str,
    category: &'static str,
    label: &'static str,
    old_v: &str,
    new_v: &str,
    is_multiline: bool,
) {
    if explicit.contains(key) && old_v.trim() != new_v.trim() {
        diffs.push(ImportParamDiff {
            key: key.to_string(),
            category,
            label,
            old_value: old_v.to_string(),
            new_value: new_v.to_string(),
            is_multiline,
            selected: true,
        });
    }
}

/// Recompute the parameter-level diff list for a staged import item against its selected `target_idx`.
pub fn recompute_staged_diffs(
    item: &mut StagedImportItem,
    printers: &[PrinterProfile],
    filaments: &[FilamentProfile],
    processes: &[ProcessProfile],
) {
    let mut diffs = Vec::new();
    let ek = &item.explicit_keys;
    match &item.staged {
        StagedProfile::Printer(new_p) => {
            let Some(old_p) = printers.get(item.target_idx) else {
                item.diffs = diffs;
                return;
            };
            push_diff_f32(&mut diffs, ek, "build_volume_x", "Machine", "Build Volume X", old_p.build_volume.x, new_p.build_volume.x, " mm", 1);
            push_diff_f32(&mut diffs, ek, "build_volume_y", "Machine", "Build Volume Y", old_p.build_volume.y, new_p.build_volume.y, " mm", 1);
            push_diff_f32(&mut diffs, ek, "build_volume_z", "Machine", "Build Volume Z", old_p.build_volume.z, new_p.build_volume.z, " mm", 1);
            push_diff_f32(&mut diffs, ek, "nozzle_diameter", "Extruder", "Nozzle Diameter", old_p.nozzle_diameter, new_p.nozzle_diameter, " mm", 2);
            push_diff_str(&mut diffs, ek, "nozzle_type", "Extruder", "Nozzle Type", old_p.nozzle_type.label(), new_p.nozzle_type.label(), false);
            push_diff_str(&mut diffs, ek, "extruder_type", "Extruder", "Extruder Drive", old_p.extruder_type.label(), new_p.extruder_type.label(), false);
            push_diff_str(&mut diffs, ek, "gcode_flavor", "Machine", "G-code Flavor", old_p.gcode_flavor.label(), new_p.gcode_flavor.label(), false);
            push_diff_f32(&mut diffs, ek, "max_speed_mm_s", "Motion", "Max Speed X/Y", old_p.max_speed_mm_s, new_p.max_speed_mm_s, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "max_speed_z", "Motion", "Max Speed Z", old_p.max_speed_z, new_p.max_speed_z, " mm/s", 1);
            push_diff_f32(&mut diffs, ek, "max_speed_e", "Motion", "Max Speed E", old_p.max_speed_e, new_p.max_speed_e, " mm/s", 1);
            push_diff_f32(&mut diffs, ek, "max_accel_mm_s2", "Motion", "Max Accel X/Y", old_p.max_accel_mm_s2, new_p.max_accel_mm_s2, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "max_accel_z", "Motion", "Max Accel Z", old_p.max_accel_z, new_p.max_accel_z, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "max_accel_e", "Motion", "Max Accel E", old_p.max_accel_e, new_p.max_accel_e, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "max_jerk_xy", "Motion", "Max Jerk X/Y", old_p.max_jerk_xy, new_p.max_jerk_xy, " mm/s", 1);
            push_diff_f32(&mut diffs, ek, "max_jerk_z", "Motion", "Max Jerk Z", old_p.max_jerk_z, new_p.max_jerk_z, " mm/s", 2);
            push_diff_f32(&mut diffs, ek, "max_jerk_e", "Motion", "Max Jerk E", old_p.max_jerk_e, new_p.max_jerk_e, " mm/s", 1);
            push_diff_f32(&mut diffs, ek, "max_junction_deviation", "Motion", "Junction Deviation", old_p.max_junction_deviation, new_p.max_junction_deviation, " mm", 3);
            push_diff_f32(&mut diffs, ek, "min_layer_height", "Extruder", "Min Layer Height", old_p.min_layer_height, new_p.min_layer_height, " mm", 2);
            push_diff_f32(&mut diffs, ek, "max_layer_height", "Extruder", "Max Layer Height", old_p.max_layer_height, new_p.max_layer_height, " mm", 2);
            push_diff_f32(&mut diffs, ek, "retraction_length", "Retraction", "Retraction Length", old_p.retraction_length, new_p.retraction_length, " mm", 2);
            push_diff_f32(&mut diffs, ek, "retraction_speed", "Retraction", "Retraction Speed", old_p.retraction_speed, new_p.retraction_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "deretraction_speed", "Retraction", "Deretraction Speed", old_p.deretraction_speed, new_p.deretraction_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "min_travel_before_retract", "Retraction", "Min Travel Before Retract", old_p.min_travel_before_retract, new_p.min_travel_before_retract, " mm", 2);
            push_diff_bool(&mut diffs, ek, "retract_on_layer_change", "Retraction", "Retract on Layer Change", old_p.retract_on_layer_change, new_p.retract_on_layer_change);
            push_diff_f32(&mut diffs, ek, "retract_restart_extra", "Retraction", "Extra Length on Restart", old_p.retract_restart_extra, new_p.retract_restart_extra, " mm", 2);
            push_diff_f32(&mut diffs, ek, "z_hop", "Retraction", "Z-Hop Height", old_p.z_hop, new_p.z_hop, " mm", 2);
            push_diff_str(&mut diffs, ek, "z_hop_type", "Retraction", "Z-Hop Type", old_p.z_hop_type.label(), new_p.z_hop_type.label(), false);
            push_diff_bool(&mut diffs, ek, "wipe_while_retracting", "Retraction", "Wipe While Retracting", old_p.wipe_while_retracting, new_p.wipe_while_retracting);
            push_diff_f32(&mut diffs, ek, "wipe_distance", "Retraction", "Wipe Distance", old_p.wipe_distance, new_p.wipe_distance, " mm", 2);
            push_diff_f32(&mut diffs, ek, "z_offset", "Machine", "Z Offset", old_p.z_offset, new_p.z_offset, " mm", 3);
            push_diff_bool(&mut diffs, ek, "use_relative_e", "Firmware", "Relative E Distances", old_p.use_relative_e, new_p.use_relative_e);
            push_diff_bool(&mut diffs, ek, "use_firmware_retraction", "Firmware", "Firmware Retraction", old_p.use_firmware_retraction, new_p.use_firmware_retraction);
            push_diff_bool(&mut diffs, ek, "emit_machine_limits_to_gcode", "Firmware", "Emit Machine Limits (M201-M205)", old_p.emit_machine_limits_to_gcode, new_p.emit_machine_limits_to_gcode);
            push_diff_bool(&mut diffs, ek, "disable_m73", "Firmware", "Disable M73 Progress", old_p.disable_m73, new_p.disable_m73);
            push_diff_bool(&mut diffs, ek, "has_auxiliary_fan", "Hardware", "Auxiliary Part Fan", old_p.has_auxiliary_fan, new_p.has_auxiliary_fan);
            push_diff_bool(&mut diffs, ek, "support_air_filtration", "Hardware", "Air Filtration Fan", old_p.support_air_filtration, new_p.support_air_filtration);
            push_diff_bool(&mut diffs, ek, "support_chamber_temp_control", "Hardware", "Chamber Temp Control", old_p.support_chamber_temp_control, new_p.support_chamber_temp_control);
            push_diff_str(&mut diffs, ek, "machine_start_gcode", "G-code", "Machine Start G-code", &old_p.machine_start_gcode, &new_p.machine_start_gcode, true);
            push_diff_str(&mut diffs, ek, "machine_end_gcode", "G-code", "Machine End G-code", &old_p.machine_end_gcode, &new_p.machine_end_gcode, true);
            push_diff_str(&mut diffs, ek, "before_layer_change_gcode", "G-code", "Before Layer Change G-code", &old_p.before_layer_change_gcode, &new_p.before_layer_change_gcode, true);
            push_diff_str(&mut diffs, ek, "layer_change_gcode", "G-code", "After Layer Change G-code", &old_p.layer_change_gcode, &new_p.layer_change_gcode, true);
            push_diff_str(&mut diffs, ek, "pause_gcode", "G-code", "Pause Print G-code", &old_p.pause_gcode, &new_p.pause_gcode, true);
            push_diff_str(&mut diffs, ek, "tool_change_gcode", "G-code", "Tool Change G-code", &old_p.tool_change_gcode, &new_p.tool_change_gcode, true);
            push_diff_str(&mut diffs, ek, "timelapse_gcode", "G-code", "Timelapse G-code", &old_p.timelapse_gcode, &new_p.timelapse_gcode, true);
        }
        StagedProfile::Filament(new_f) => {
            let Some(old_f) = filaments.get(item.target_idx) else {
                item.diffs = diffs;
                return;
            };
            push_diff_str(&mut diffs, ek, "vendor", "Material", "Vendor", &old_f.vendor, &new_f.vendor, false);
            push_diff_str(&mut diffs, ek, "material", "Material", "Material Type", &old_f.material, &new_f.material, false);
            push_diff_f32(&mut diffs, ek, "diameter_mm", "Material", "Filament Diameter", old_f.diameter_mm, new_f.diameter_mm, " mm", 2);
            push_diff_f32(&mut diffs, ek, "density_g_cm3", "Material", "Density", old_f.density_g_cm3, new_f.density_g_cm3, " g/cm³", 2);
            push_diff_f32(&mut diffs, ek, "cost_per_kg", "Material", "Cost per kg", old_f.cost_per_kg, new_f.cost_per_kg, " $/kg", 2);
            push_diff_f32(&mut diffs, ek, "nozzle_temp", "Thermal", "Nozzle Temp", old_f.nozzle_temp, new_f.nozzle_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "first_layer_nozzle_temp", "Thermal", "First Layer Nozzle Temp", old_f.first_layer_nozzle_temp, new_f.first_layer_nozzle_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "bed_temp", "Thermal", "Bed Temp", old_f.bed_temp, new_f.bed_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "first_layer_bed_temp", "Thermal", "First Layer Bed Temp", old_f.first_layer_bed_temp, new_f.first_layer_bed_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "chamber_temp", "Thermal", "Chamber Temp", old_f.chamber_temp, new_f.chamber_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "softening_temp", "Thermal", "Vitrification / Softening Temp", old_f.softening_temp, new_f.softening_temp, " °C", 0);
            push_diff_f32(&mut diffs, ek, "flow_ratio", "Flow", "Flow Ratio", old_f.flow_ratio, new_f.flow_ratio, "", 3);
            push_diff_f32(&mut diffs, ek, "max_volumetric_speed", "Flow", "Max Volumetric Speed", old_f.max_volumetric_speed, new_f.max_volumetric_speed, " mm³/s", 1);
            push_diff_bool(&mut diffs, ek, "pressure_advance_enabled", "Flow", "Enable Pressure Advance", old_f.pressure_advance_enabled, new_f.pressure_advance_enabled);
            push_diff_f32(&mut diffs, ek, "pressure_advance", "Flow", "Pressure Advance", old_f.pressure_advance, new_f.pressure_advance, "", 3);
            push_diff_f32(&mut diffs, ek, "shrinkage_xy_pct", "Flow", "Shrinkage XY", old_f.shrinkage_xy_pct, new_f.shrinkage_xy_pct, "%", 2);
            push_diff_f32(&mut diffs, ek, "shrinkage_z_pct", "Flow", "Shrinkage Z", old_f.shrinkage_z_pct, new_f.shrinkage_z_pct, "%", 2);
            push_diff_f32(&mut diffs, ek, "min_fan_speed_pct", "Cooling", "Min Fan Speed", old_f.min_fan_speed_pct, new_f.min_fan_speed_pct, "%", 0);
            push_diff_f32(&mut diffs, ek, "fan_percent", "Cooling", "Max Fan Speed", old_f.fan_percent, new_f.fan_percent, "%", 0);
            push_diff_usize(&mut diffs, ek, "no_cooling_first_layers", "Cooling", "No Cooling First Layers", old_f.no_cooling_first_layers, new_f.no_cooling_first_layers);
            push_diff_usize(&mut diffs, ek, "full_fan_speed_at_layer", "Cooling", "Full Fan Speed at Layer", old_f.full_fan_speed_at_layer, new_f.full_fan_speed_at_layer);
            push_diff_f32(&mut diffs, ek, "overhang_fan_speed_pct", "Cooling", "Overhang Fan Speed", old_f.overhang_fan_speed_pct, new_f.overhang_fan_speed_pct, "%", 0);
            push_diff_f32(&mut diffs, ek, "aux_part_fan_pct", "Cooling", "Auxiliary Fan Speed", old_f.aux_part_fan_pct, new_f.aux_part_fan_pct, "%", 0);
            push_diff_f32(&mut diffs, ek, "exhaust_fan_pct", "Cooling", "Exhaust Fan Speed", old_f.exhaust_fan_pct, new_f.exhaust_fan_pct, "%", 0);
            push_diff_bool(&mut diffs, ek, "slow_down_for_layer_cooling", "Cooling", "Slow Down for Cooling", old_f.slow_down_for_layer_cooling, new_f.slow_down_for_layer_cooling);
            push_diff_f32(&mut diffs, ek, "fan_min_layer_time_s", "Cooling", "Min Layer Time", old_f.fan_min_layer_time_s, new_f.fan_min_layer_time_s, " s", 1);
            push_diff_f32(&mut diffs, ek, "slow_down_min_speed", "Cooling", "Min Print Speed", old_f.slow_down_min_speed, new_f.slow_down_min_speed, " mm/s", 1);
            push_diff_f32(&mut diffs, ek, "retraction_length_override", "Overrides", "Retraction Length Override", old_f.retraction_length_override, new_f.retraction_length_override, " mm", 2);
            push_diff_f32(&mut diffs, ek, "retraction_speed_override", "Overrides", "Retraction Speed Override", old_f.retraction_speed_override, new_f.retraction_speed_override, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "z_hop_override", "Overrides", "Z-Hop Override", old_f.z_hop_override, new_f.z_hop_override, " mm", 2);
            push_diff_str(&mut diffs, ek, "filament_start_gcode", "G-code", "Filament Start G-code", &old_f.filament_start_gcode, &new_f.filament_start_gcode, true);
            push_diff_str(&mut diffs, ek, "filament_end_gcode", "G-code", "Filament End G-code", &old_f.filament_end_gcode, &new_f.filament_end_gcode, true);
        }
        StagedProfile::Process(new_pr) => {
            let Some(old_pr) = processes.get(item.target_idx) else {
                item.diffs = diffs;
                return;
            };
            push_diff_f32(&mut diffs, ek, "layer_height", "Quality", "Layer Height", old_pr.layer_height, new_pr.layer_height, " mm", 2);
            push_diff_f32(&mut diffs, ek, "first_layer_height", "Quality", "First Layer Height", old_pr.first_layer_height, new_pr.first_layer_height, " mm", 2);
            push_diff_f32(&mut diffs, ek, "line_width", "Quality", "Default Line Width", old_pr.line_width, new_pr.line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "first_layer_line_width", "Quality", "First Layer Width", old_pr.first_layer_line_width, new_pr.first_layer_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "outer_wall_line_width", "Quality", "Outer Wall Width", old_pr.outer_wall_line_width, new_pr.outer_wall_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "inner_wall_line_width", "Quality", "Inner Wall Width", old_pr.inner_wall_line_width, new_pr.inner_wall_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "top_surface_line_width", "Quality", "Top Surface Width", old_pr.top_surface_line_width, new_pr.top_surface_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "infill_line_width", "Quality", "Sparse Infill Width", old_pr.infill_line_width, new_pr.infill_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "solid_infill_line_width", "Quality", "Solid Infill Width", old_pr.solid_infill_line_width, new_pr.solid_infill_line_width, " mm", 2);
            push_diff_f32(&mut diffs, ek, "support_line_width", "Quality", "Support Line Width", old_pr.support_line_width, new_pr.support_line_width, " mm", 2);
            push_diff_usize(&mut diffs, ek, "wall_loops", "Strength", "Wall Loops", old_pr.wall_loops, new_pr.wall_loops);
            push_diff_usize(&mut diffs, ek, "top_shell_layers", "Strength", "Top Shell Layers", old_pr.top_shell_layers, new_pr.top_shell_layers);
            push_diff_usize(&mut diffs, ek, "bottom_shell_layers", "Strength", "Bottom Shell Layers", old_pr.bottom_shell_layers, new_pr.bottom_shell_layers);
            push_diff_f32(&mut diffs, ek, "sparse_infill_density", "Strength", "Sparse Infill Density", old_pr.sparse_infill_density, new_pr.sparse_infill_density, "%", 0);
            push_diff_str(&mut diffs, ek, "sparse_infill_pattern", "Strength", "Infill Pattern", old_pr.sparse_infill_pattern.label(), new_pr.sparse_infill_pattern.label(), false);
            push_diff_f32(&mut diffs, ek, "first_layer_speed", "Speed", "First Layer Speed", old_pr.first_layer_speed, new_pr.first_layer_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "first_layer_infill_speed", "Speed", "First Layer Infill Speed", old_pr.first_layer_infill_speed, new_pr.first_layer_infill_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "outer_wall_speed", "Speed", "Outer Wall Speed", old_pr.outer_wall_speed, new_pr.outer_wall_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "inner_wall_speed", "Speed", "Inner Wall Speed", old_pr.inner_wall_speed, new_pr.inner_wall_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "infill_speed", "Speed", "Sparse Infill Speed", old_pr.infill_speed, new_pr.infill_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "solid_infill_speed", "Speed", "Solid Infill Speed", old_pr.solid_infill_speed, new_pr.solid_infill_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "top_surface_speed", "Speed", "Top Surface Speed", old_pr.top_surface_speed, new_pr.top_surface_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "bridge_speed", "Speed", "Bridge Speed", old_pr.bridge_speed, new_pr.bridge_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "travel_speed", "Speed", "Travel Speed", old_pr.travel_speed, new_pr.travel_speed, " mm/s", 0);
            push_diff_f32(&mut diffs, ek, "normal_accel", "Accel", "Normal Acceleration", old_pr.normal_accel, new_pr.normal_accel, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "outer_wall_accel", "Accel", "Outer Wall Accel", old_pr.outer_wall_accel, new_pr.outer_wall_accel, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "inner_wall_accel", "Accel", "Inner Wall Accel", old_pr.inner_wall_accel, new_pr.inner_wall_accel, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "first_layer_accel", "Accel", "First Layer Accel", old_pr.first_layer_accel, new_pr.first_layer_accel, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "top_surface_accel", "Accel", "Top Surface Accel", old_pr.top_surface_accel, new_pr.top_surface_accel, " mm/s²", 0);
            push_diff_f32(&mut diffs, ek, "travel_accel", "Accel", "Travel Accel", old_pr.travel_accel, new_pr.travel_accel, " mm/s²", 0);
            push_diff_bool(&mut diffs, ek, "enable_support", "Support", "Enable Support", old_pr.enable_support, new_pr.enable_support);
            push_diff_str(&mut diffs, ek, "support_type", "Support", "Support Type", old_pr.support_type.label(), new_pr.support_type.label(), false);
            push_diff_str(&mut diffs, ek, "support_style", "Support", "Support Style", old_pr.support_style.label(), new_pr.support_style.label(), false);
            push_diff_f32(&mut diffs, ek, "overhang_threshold_deg", "Support", "Threshold Angle", old_pr.overhang_threshold_deg, new_pr.overhang_threshold_deg, "°", 0);
            push_diff_bool(&mut diffs, ek, "support_on_build_plate_only", "Support", "On Build Plate Only", old_pr.support_on_build_plate_only, new_pr.support_on_build_plate_only);
            push_diff_bool(&mut diffs, ek, "support_critical_regions_only", "Support", "Critical Regions Only", old_pr.support_critical_regions_only, new_pr.support_critical_regions_only);
            push_diff_bool(&mut diffs, ek, "remove_small_overhangs", "Support", "Remove Small Overhangs", old_pr.remove_small_overhangs, new_pr.remove_small_overhangs);
            push_diff_bool(&mut diffs, ek, "dont_support_bridges", "Support", "Don't Support Bridges", old_pr.dont_support_bridges, new_pr.dont_support_bridges);
            push_diff_f32(&mut diffs, ek, "support_top_z_distance", "Support", "Top Z Distance", old_pr.support_top_z_distance, new_pr.support_top_z_distance, " mm", 2);
            push_diff_f32(&mut diffs, ek, "support_bottom_z_distance", "Support", "Bottom Z Distance", old_pr.support_bottom_z_distance, new_pr.support_bottom_z_distance, " mm", 2);
            push_diff_usize(&mut diffs, ek, "support_interface_layers", "Support", "Top Interface Layers", old_pr.support_interface_layers, new_pr.support_interface_layers);
            push_diff_usize(&mut diffs, ek, "support_interface_bottom_layers", "Support", "Bottom Interface Layers", old_pr.support_interface_bottom_layers, new_pr.support_interface_bottom_layers);
            push_diff_f32(&mut diffs, ek, "support_interface_spacing", "Support", "Interface Spacing", old_pr.support_interface_spacing, new_pr.support_interface_spacing, " mm", 2);
            push_diff_f32(&mut diffs, ek, "support_xy_distance", "Support", "Support XY Distance", old_pr.support_xy_distance, new_pr.support_xy_distance, " mm", 2);
            push_diff_usize(&mut diffs, ek, "raft_layers", "Support", "Raft Layers", old_pr.raft_layers, new_pr.raft_layers);
            push_diff_f32(&mut diffs, ek, "raft_contact_z", "Support", "Raft Contact Z", old_pr.raft_contact_z, new_pr.raft_contact_z, " mm", 2);
            push_diff_f32(&mut diffs, ek, "raft_expansion", "Support", "Raft Expansion", old_pr.raft_expansion, new_pr.raft_expansion, " mm", 1);
            push_diff_str(&mut diffs, ek, "brim_type", "Others", "Brim / Adhesion", &format!("{} ({})", old_pr.adhesion.label(), old_pr.brim_type.label()), &format!("{} ({})", new_pr.adhesion.label(), new_pr.brim_type.label()), false);
            push_diff_f32(&mut diffs, ek, "brim_width", "Others", "Brim Width", old_pr.brim_width, new_pr.brim_width, " mm", 1);
            push_diff_usize(&mut diffs, ek, "skirt_loops", "Others", "Skirt Loops", old_pr.skirt_loops, new_pr.skirt_loops);
            push_diff_f32(&mut diffs, ek, "skirt_distance", "Others", "Skirt Distance", old_pr.skirt_distance, new_pr.skirt_distance, " mm", 1);
            push_diff_bool(&mut diffs, ek, "spiral_vase_mode", "Others", "Spiral Vase Mode", old_pr.spiral_vase_mode, new_pr.spiral_vase_mode);
        }
    }
    item.diffs = diffs;
}

fn apply_printer_diff_key(dst: &mut PrinterProfile, src: &PrinterProfile, key: &str) {
    match key {
        "build_volume_x" => dst.build_volume.x = src.build_volume.x,
        "build_volume_y" => dst.build_volume.y = src.build_volume.y,
        "build_volume_z" => dst.build_volume.z = src.build_volume.z,
        "nozzle_diameter" => dst.nozzle_diameter = src.nozzle_diameter,
        "nozzle_type" => dst.nozzle_type = src.nozzle_type,
        "extruder_type" => dst.extruder_type = src.extruder_type,
        "gcode_flavor" => dst.gcode_flavor = src.gcode_flavor,
        "max_speed_mm_s" => dst.max_speed_mm_s = src.max_speed_mm_s,
        "max_speed_z" => dst.max_speed_z = src.max_speed_z,
        "max_speed_e" => dst.max_speed_e = src.max_speed_e,
        "max_accel_mm_s2" => dst.max_accel_mm_s2 = src.max_accel_mm_s2,
        "max_accel_z" => dst.max_accel_z = src.max_accel_z,
        "max_accel_e" => dst.max_accel_e = src.max_accel_e,
        "max_jerk_xy" => dst.max_jerk_xy = src.max_jerk_xy,
        "max_jerk_z" => dst.max_jerk_z = src.max_jerk_z,
        "max_jerk_e" => dst.max_jerk_e = src.max_jerk_e,
        "max_junction_deviation" => dst.max_junction_deviation = src.max_junction_deviation,
        "min_layer_height" => dst.min_layer_height = src.min_layer_height,
        "max_layer_height" => dst.max_layer_height = src.max_layer_height,
        "retraction_length" => dst.retraction_length = src.retraction_length,
        "retraction_speed" => dst.retraction_speed = src.retraction_speed,
        "deretraction_speed" => dst.deretraction_speed = src.deretraction_speed,
        "min_travel_before_retract" => dst.min_travel_before_retract = src.min_travel_before_retract,
        "retract_on_layer_change" => dst.retract_on_layer_change = src.retract_on_layer_change,
        "retract_restart_extra" => dst.retract_restart_extra = src.retract_restart_extra,
        "z_hop" => dst.z_hop = src.z_hop,
        "z_hop_type" => dst.z_hop_type = src.z_hop_type,
        "wipe_while_retracting" => dst.wipe_while_retracting = src.wipe_while_retracting,
        "wipe_distance" => dst.wipe_distance = src.wipe_distance,
        "z_offset" => dst.z_offset = src.z_offset,
        "use_relative_e" => dst.use_relative_e = src.use_relative_e,
        "use_firmware_retraction" => dst.use_firmware_retraction = src.use_firmware_retraction,
        "emit_machine_limits_to_gcode" => dst.emit_machine_limits_to_gcode = src.emit_machine_limits_to_gcode,
        "disable_m73" => dst.disable_m73 = src.disable_m73,
        "has_auxiliary_fan" => dst.has_auxiliary_fan = src.has_auxiliary_fan,
        "support_air_filtration" => dst.support_air_filtration = src.support_air_filtration,
        "support_chamber_temp_control" => dst.support_chamber_temp_control = src.support_chamber_temp_control,
        "machine_start_gcode" => dst.machine_start_gcode = src.machine_start_gcode.clone(),
        "machine_end_gcode" => dst.machine_end_gcode = src.machine_end_gcode.clone(),
        "before_layer_change_gcode" => dst.before_layer_change_gcode = src.before_layer_change_gcode.clone(),
        "layer_change_gcode" => dst.layer_change_gcode = src.layer_change_gcode.clone(),
        "pause_gcode" => dst.pause_gcode = src.pause_gcode.clone(),
        "tool_change_gcode" => dst.tool_change_gcode = src.tool_change_gcode.clone(),
        "timelapse_gcode" => dst.timelapse_gcode = src.timelapse_gcode.clone(),
        _ => {}
    }
}

fn apply_filament_diff_key(dst: &mut FilamentProfile, src: &FilamentProfile, key: &str) {
    match key {
        "vendor" => dst.vendor = src.vendor.clone(),
        "material" => dst.material = src.material.clone(),
        "diameter_mm" => dst.diameter_mm = src.diameter_mm,
        "density_g_cm3" => dst.density_g_cm3 = src.density_g_cm3,
        "cost_per_kg" => dst.cost_per_kg = src.cost_per_kg,
        "nozzle_temp" => dst.nozzle_temp = src.nozzle_temp,
        "first_layer_nozzle_temp" => dst.first_layer_nozzle_temp = src.first_layer_nozzle_temp,
        "bed_temp" => dst.bed_temp = src.bed_temp,
        "first_layer_bed_temp" => dst.first_layer_bed_temp = src.first_layer_bed_temp,
        "chamber_temp" => dst.chamber_temp = src.chamber_temp,
        "softening_temp" => dst.softening_temp = src.softening_temp,
        "flow_ratio" => dst.flow_ratio = src.flow_ratio,
        "max_volumetric_speed" => dst.max_volumetric_speed = src.max_volumetric_speed,
        "pressure_advance_enabled" => dst.pressure_advance_enabled = src.pressure_advance_enabled,
        "pressure_advance" => dst.pressure_advance = src.pressure_advance,
        "shrinkage_xy_pct" => dst.shrinkage_xy_pct = src.shrinkage_xy_pct,
        "shrinkage_z_pct" => dst.shrinkage_z_pct = src.shrinkage_z_pct,
        "min_fan_speed_pct" => dst.min_fan_speed_pct = src.min_fan_speed_pct,
        "fan_percent" => dst.fan_percent = src.fan_percent,
        "no_cooling_first_layers" => dst.no_cooling_first_layers = src.no_cooling_first_layers,
        "full_fan_speed_at_layer" => dst.full_fan_speed_at_layer = src.full_fan_speed_at_layer,
        "overhang_fan_speed_pct" => dst.overhang_fan_speed_pct = src.overhang_fan_speed_pct,
        "aux_part_fan_pct" => dst.aux_part_fan_pct = src.aux_part_fan_pct,
        "exhaust_fan_pct" => dst.exhaust_fan_pct = src.exhaust_fan_pct,
        "slow_down_for_layer_cooling" => dst.slow_down_for_layer_cooling = src.slow_down_for_layer_cooling,
        "fan_min_layer_time_s" => dst.fan_min_layer_time_s = src.fan_min_layer_time_s,
        "slow_down_min_speed" => dst.slow_down_min_speed = src.slow_down_min_speed,
        "retraction_length_override" => {
            dst.override_retraction = true;
            dst.retraction_length_override = src.retraction_length_override;
        }
        "retraction_speed_override" => dst.retraction_speed_override = src.retraction_speed_override,
        "z_hop_override" => dst.z_hop_override = src.z_hop_override,
        "filament_start_gcode" => dst.filament_start_gcode = src.filament_start_gcode.clone(),
        "filament_end_gcode" => dst.filament_end_gcode = src.filament_end_gcode.clone(),
        _ => {}
    }
}

fn apply_process_diff_key(dst: &mut ProcessProfile, src: &ProcessProfile, key: &str) {
    match key {
        "layer_height" => dst.layer_height = src.layer_height,
        "first_layer_height" => dst.first_layer_height = src.first_layer_height,
        "line_width" => dst.line_width = src.line_width,
        "first_layer_line_width" => dst.first_layer_line_width = src.first_layer_line_width,
        "outer_wall_line_width" => dst.outer_wall_line_width = src.outer_wall_line_width,
        "inner_wall_line_width" => dst.inner_wall_line_width = src.inner_wall_line_width,
        "top_surface_line_width" => dst.top_surface_line_width = src.top_surface_line_width,
        "infill_line_width" => dst.infill_line_width = src.infill_line_width,
        "solid_infill_line_width" => dst.solid_infill_line_width = src.solid_infill_line_width,
        "support_line_width" => dst.support_line_width = src.support_line_width,
        "wall_loops" => dst.wall_loops = src.wall_loops,
        "top_shell_layers" => dst.top_shell_layers = src.top_shell_layers,
        "bottom_shell_layers" => dst.bottom_shell_layers = src.bottom_shell_layers,
        "sparse_infill_density" => dst.sparse_infill_density = src.sparse_infill_density,
        "sparse_infill_pattern" => dst.sparse_infill_pattern = src.sparse_infill_pattern,
        "first_layer_speed" => dst.first_layer_speed = src.first_layer_speed,
        "first_layer_infill_speed" => dst.first_layer_infill_speed = src.first_layer_infill_speed,
        "outer_wall_speed" => dst.outer_wall_speed = src.outer_wall_speed,
        "inner_wall_speed" => dst.inner_wall_speed = src.inner_wall_speed,
        "infill_speed" => dst.infill_speed = src.infill_speed,
        "solid_infill_speed" => dst.solid_infill_speed = src.solid_infill_speed,
        "top_surface_speed" => dst.top_surface_speed = src.top_surface_speed,
        "bridge_speed" => dst.bridge_speed = src.bridge_speed,
        "travel_speed" => dst.travel_speed = src.travel_speed,
        "normal_accel" => dst.normal_accel = src.normal_accel,
        "outer_wall_accel" => dst.outer_wall_accel = src.outer_wall_accel,
        "inner_wall_accel" => dst.inner_wall_accel = src.inner_wall_accel,
        "first_layer_accel" => dst.first_layer_accel = src.first_layer_accel,
        "top_surface_accel" => dst.top_surface_accel = src.top_surface_accel,
        "travel_accel" => dst.travel_accel = src.travel_accel,
        "enable_support" => dst.enable_support = src.enable_support,
        "support_type" => dst.support_type = src.support_type,
        "support_style" => dst.support_style = src.support_style,
        "overhang_threshold_deg" => dst.overhang_threshold_deg = src.overhang_threshold_deg,
        "support_on_build_plate_only" => dst.support_on_build_plate_only = src.support_on_build_plate_only,
        "support_critical_regions_only" => dst.support_critical_regions_only = src.support_critical_regions_only,
        "remove_small_overhangs" => dst.remove_small_overhangs = src.remove_small_overhangs,
        "dont_support_bridges" => dst.dont_support_bridges = src.dont_support_bridges,
        "support_top_z_distance" => dst.support_top_z_distance = src.support_top_z_distance,
        "support_bottom_z_distance" => dst.support_bottom_z_distance = src.support_bottom_z_distance,
        "support_interface_layers" => dst.support_interface_layers = src.support_interface_layers,
        "support_interface_bottom_layers" => dst.support_interface_bottom_layers = src.support_interface_bottom_layers,
        "support_interface_spacing" => dst.support_interface_spacing = src.support_interface_spacing,
        "support_xy_distance" => dst.support_xy_distance = src.support_xy_distance,
        "raft_layers" => dst.raft_layers = src.raft_layers,
        "raft_contact_z" => dst.raft_contact_z = src.raft_contact_z,
        "raft_expansion" => dst.raft_expansion = src.raft_expansion,
        "brim_type" => {
            dst.adhesion = src.adhesion;
            dst.brim_type = src.brim_type;
        }
        "brim_width" => dst.brim_width = src.brim_width,
        "skirt_loops" => dst.skirt_loops = src.skirt_loops,
        "skirt_distance" => dst.skirt_distance = src.skirt_distance,
        "spiral_vase_mode" => dst.spiral_vase_mode = src.spiral_vase_mode,
        _ => {}
    }
}

fn detect_json_slicer_source(path: &std::path::Path, map: &OrcaJsonMap) -> SlicerSource {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "orca_printer" || ext == "orca_filament" {
        return SlicerSource::OrcaSlicer;
    }
    if ext == "bbsflmt" {
        return SlicerSource::BambuStudio;
    }
    if let Some(ver) = orca_str(map, "version") {
        if ver.to_ascii_lowercase().contains("bambu") {
            return SlicerSource::BambuStudio;
        }
    }
    if map.contains_key("from")
        || map.contains_key("printer_settings_id")
        || map.contains_key("filament_settings_id")
        || map.contains_key("print_settings_id")
        || map.contains_key("printer_model")
        || map.contains_key("machine_start_gcode")
        || map.contains_key("printable_area")
        || map.contains_key("sparse_infill_density")
    {
        SlicerSource::OrcaSlicer
    } else {
        SlicerSource::External
    }
}

/// Stage presets from an external slicer config file (`.orca_printer`, `.orca_filament`, `.bbsflmt`,
/// `.json`, or PrusaSlicer/SuperSlicer `.ini`) for interactive review before modifying local profiles.
pub fn stage_external_config_file(
    path: &std::path::Path,
    printers: &[PrinterProfile],
    filaments: &[FilamentProfile],
    processes: &[ProcessProfile],
    active_printer: usize,
    active_filament: usize,
    active_process: usize,
) -> Result<Vec<StagedImportItem>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot read file: {e}"))?;
    let mut items = Vec::new();
    let mut next_id = 0usize;

    // 1. Try ZIP bundle (`.orca_printer`, `.orca_filament`, `.bbsflmt`)
    let cursor = std::io::Cursor::new(&bytes);
    if let Ok(mut archive) = zip::ZipArchive::new(cursor) {
        for i in 0..archive.len() {
            let Ok(mut entry) = archive.by_index(i) else { continue };
            let Ok(name_cow) = entry.name() else { continue };
            let name = name_cow.into_owned();
            if !name.ends_with(".json") || name.ends_with("bundle_structure.json") {
                continue;
            }
            let mut text = String::new();
            if std::io::Read::read_to_string(&mut entry, &mut text).is_err() {
                continue;
            }
            let Ok(val) = parse_orca_json_map(&text) else { continue };
            let source = detect_json_slicer_source(path, &val);
            let mut item = if name.starts_with("printer/")
                || val.contains_key("machine_start_gcode")
                || val.contains_key("printable_area")
            {
                parse_printer_into_staged(&val, source, printers, active_printer, next_id)
            } else if name.starts_with("filament/")
                || val.contains_key("filament_settings_id")
                || val.contains_key("filament_type")
            {
                parse_filament_into_staged(&val, source, filaments, active_filament, next_id)
            } else if name.starts_with("process/")
                || val.contains_key("print_settings_id")
                || val.contains_key("layer_height")
            {
                parse_process_into_staged(&val, source, processes, active_process, next_id)
            } else {
                continue;
            };
            recompute_staged_diffs(&mut item, printers, filaments, processes);
            items.push(item);
            next_id += 1;
        }
    } else {
        let text = String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8: {e}"))?;
        let trimmed = text.trim_start();
        if trimmed.starts_with('{') {
            // 2. Standalone JSON preset (OrcaSlicer / Bambu Studio)
            let val = parse_orca_json_map(&text)?;
            let source = detect_json_slicer_source(path, &val);
            let mut item = if val.contains_key("machine_start_gcode")
                || val.contains_key("printable_area")
                || val.contains_key("printer_settings_id")
            {
                parse_printer_into_staged(&val, source, printers, active_printer, next_id)
            } else if val.contains_key("filament_settings_id") || val.contains_key("filament_type") {
                parse_filament_into_staged(&val, source, filaments, active_filament, next_id)
            } else {
                parse_process_into_staged(&val, source, processes, active_process, next_id)
            };
            recompute_staged_diffs(&mut item, printers, filaments, processes);
            items.push(item);
        } else {
            // 3. INI config or bundle (PrusaSlicer / SuperSlicer)
            let (source, sections) = parse_slicer_ini_sections(&text);
            for (kind, map) in sections {
                let mut item = match kind {
                    ImportKind::Printer => {
                        parse_printer_into_staged(&map, source, printers, active_printer, next_id)
                    }
                    ImportKind::Filament => {
                        parse_filament_into_staged(&map, source, filaments, active_filament, next_id)
                    }
                    ImportKind::Process => {
                        parse_process_into_staged(&map, source, processes, active_process, next_id)
                    }
                };
                recompute_staged_diffs(&mut item, printers, filaments, processes);
                items.push(item);
                next_id += 1;
            }
        }
    }

    if items.is_empty() {
        return Err("No printer, filament, or process presets found in file.".to_string());
    }
    Ok(items)
}

/// Apply user-reviewed staged import items (either creating new prefixed profiles or selectively
/// patching only the checked parameter diffs onto existing profiles).
pub fn apply_staged_imports(
    items: &[StagedImportItem],
    printers: &mut Vec<PrinterProfile>,
    filaments: &mut Vec<FilamentProfile>,
    processes: &mut Vec<ProcessProfile>,
) -> OrcaImportSummary {
    let mut summary = OrcaImportSummary::default();

    for item in items.iter().filter(|it| it.include) {
        match (&item.staged, item.mode) {
            (StagedProfile::Printer(src), ImportTargetMode::CreateNew) => {
                let mut p = src.clone();
                let new_name = item.suggested_new_name.trim();
                if !new_name.is_empty() {
                    p.name = new_name.to_string();
                }
                if let Some(existing) = printers
                    .iter()
                    .position(|x| x.vendor.eq_ignore_ascii_case(&p.vendor) && x.name.eq_ignore_ascii_case(&p.name))
                {
                    printers[existing] = p;
                    summary.last_printer_idx = Some(existing);
                } else {
                    printers.push(p);
                    summary.last_printer_idx = Some(printers.len() - 1);
                }
                summary.printers_imported += 1;
            }
            (StagedProfile::Printer(src), ImportTargetMode::OverwriteExisting) => {
                if let Some(dst) = printers.get_mut(item.target_idx) {
                    for d in item.diffs.iter().filter(|d| d.selected) {
                        apply_printer_diff_key(dst, src, &d.key);
                    }
                    summary.last_printer_idx = Some(item.target_idx);
                    summary.printers_imported += 1;
                }
            }
            (StagedProfile::Filament(src), ImportTargetMode::CreateNew) => {
                let mut f = src.clone();
                let new_name = item.suggested_new_name.trim();
                if !new_name.is_empty() {
                    f.name = new_name.to_string();
                }
                if let Some(existing) = filaments
                    .iter()
                    .position(|x| x.vendor.eq_ignore_ascii_case(&f.vendor) && x.name.eq_ignore_ascii_case(&f.name))
                {
                    filaments[existing] = f;
                    summary.last_filament_idx = Some(existing);
                } else {
                    filaments.push(f);
                    summary.last_filament_idx = Some(filaments.len() - 1);
                }
                summary.filaments_imported += 1;
            }
            (StagedProfile::Filament(src), ImportTargetMode::OverwriteExisting) => {
                if let Some(dst) = filaments.get_mut(item.target_idx) {
                    for d in item.diffs.iter().filter(|d| d.selected) {
                        apply_filament_diff_key(dst, src, &d.key);
                    }
                    summary.last_filament_idx = Some(item.target_idx);
                    summary.filaments_imported += 1;
                }
            }
            (StagedProfile::Process(src), ImportTargetMode::CreateNew) => {
                let mut pr = src.clone();
                let new_name = item.suggested_new_name.trim();
                if !new_name.is_empty() {
                    pr.name = new_name.to_string();
                }
                if let Some(existing) = processes
                    .iter()
                    .position(|x| x.name.eq_ignore_ascii_case(&pr.name))
                {
                    processes[existing] = pr;
                    summary.last_process_idx = Some(existing);
                } else {
                    processes.push(pr);
                    summary.last_process_idx = Some(processes.len() - 1);
                }
                summary.processes_imported += 1;
            }
            (StagedProfile::Process(src), ImportTargetMode::OverwriteExisting) => {
                if let Some(dst) = processes.get_mut(item.target_idx) {
                    for d in item.diffs.iter().filter(|d| d.selected) {
                        apply_process_diff_key(dst, src, &d.key);
                    }
                    summary.last_process_idx = Some(item.target_idx);
                    summary.processes_imported += 1;
                }
            }
        }
    }

    summary
}

/// Direct import helper (creates new prefixed profiles immediately without interactive review).
pub fn import_orca_config_file(
    path: &std::path::Path,
    printers: &mut Vec<PrinterProfile>,
    filaments: &mut Vec<FilamentProfile>,
    processes: &mut Vec<ProcessProfile>,
) -> Result<OrcaImportSummary, String> {
    let items = stage_external_config_file(path, printers, filaments, processes, 0, 0, 0)?;
    Ok(apply_staged_imports(&items, printers, filaments, processes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printer_and_filament_databases_should_be_sorted_alphabetically_and_valid() {
        let printers = PrinterProfile::presets();
        let filaments = FilamentProfile::presets();
        assert!(printers.len() >= 95, "expected >=95 printers, got {}", printers.len());
        assert!(filaments.len() >= 110, "expected >=110 filaments, got {}", filaments.len());

        // Verify strict alphabetical order
        for w in printers.windows(2) {
            assert!(
                w[0].display_name().to_ascii_lowercase()
                    <= w[1].display_name().to_ascii_lowercase(),
                "Printers not alphabetical: {} vs {}",
                w[0].display_name(),
                w[1].display_name()
            );
        }
        for w in filaments.windows(2) {
            assert!(
                w[0].display_name().to_ascii_lowercase()
                    <= w[1].display_name().to_ascii_lowercase(),
                "Filaments not alphabetical: {} vs {}",
                w[0].display_name(),
                w[1].display_name()
            );
        }

        // Verify searching "petg" matches many brands
        let petg_matches: Vec<_> = filaments
            .iter()
            .filter(|f| {
                format!("{} {} {}", f.vendor, f.name, f.material)
                    .to_ascii_lowercase()
                    .contains("petg")
            })
            .collect();
        assert!(petg_matches.len() >= 20, "got {}", petg_matches.len());

        // Verify material reset default_for + differs_from
        let mut modified = FilamentProfile::default_for("Bambu", "PLA Basic")
            .expect("Bambu PLA Basic should exist");
        let original = modified.clone();
        assert!(!modified.differs_from(&original));
        modified.nozzle_temp += 10.0;
        assert!(modified.differs_from(&original));
    }

    #[test]
    fn printer_hardware_defaults_match_real_machines() {
        let printers = PrinterProfile::presets();
        for p in &printers {
            assert!(p.extruder_count >= 1, "{} extruder_count >= 1", p.display_name());
            assert!(p.max_accel_extruding > 0.0, "{} max_accel_extruding > 0", p.display_name());
            assert!(p.max_accel_retracting > 0.0, "{} max_accel_retracting > 0", p.display_name());
            assert!(p.max_accel_travel > 0.0, "{} max_accel_travel > 0", p.display_name());
            assert!(p.extruder_clearance_radius > 0.0 && p.extruder_clearance_height > 0.0);
        }

        let flsun = PrinterProfile::default_for("Flsun", "V400").expect("Flsun V400");
        assert_eq!(flsun.bed_shape, BedShape::Circular);
        assert!(flsun.adaptive_bed_mesh);

        let x1c = PrinterProfile::default_for("Bambu Lab", "X1-Carbon").expect("Bambu X1-Carbon");
        assert_eq!(x1c.nozzle_type, NozzleType::HardenedSteel);
        assert!(x1c.has_auxiliary_fan);
        assert!(x1c.single_extruder_multi_material);

        let xl5 = PrinterProfile::default_for("Prusa", "XL 5-Head").expect("Prusa XL 5-Head");
        assert_eq!(xl5.extruder_count, 5);
        assert_eq!(xl5.nozzle_type, NozzleType::HardenedSteel);

        let qidi = PrinterProfile::default_for("QIDI", "Plus4").expect("QIDI Plus4");
        assert!(qidi.support_chamber_temp_control);
        assert!(qidi.chamber_temp >= 55.0);
        assert!(qidi.adaptive_bed_mesh);

        let x3 = PrinterProfile::default_for("Artillery", "Sidewinder X3 Pro").expect("X3 Pro");
        assert_eq!(x3.nozzle_type, NozzleType::Brass);
        assert_eq!(x3.extruder_type, ExtruderType::DirectDrive);
        assert!(x3.emit_machine_limits_to_gcode);
    }

    #[test]
    fn filament_material_defaults_match_polymer_physics() {
        let filaments = FilamentProfile::presets();
        for f in &filaments {
            assert!(f.softening_temp >= 40.0, "{} softening_temp", f.display_name());
            assert!(f.recommended_nozzle_min < f.recommended_nozzle_max);
            assert!(f.min_fan_speed_pct <= f.fan_percent + 0.01);
        }

        let pla = FilamentProfile::default_for("Bambu", "PLA Basic").expect("Bambu PLA Basic");
        assert!((pla.softening_temp - 55.0).abs() < 0.1);
        assert!((pla.aux_part_fan_pct - 70.0).abs() < 0.1);
        assert!(pla.pressure_advance_enabled);
        assert!(!pla.override_retraction);

        let tpu = FilamentProfile::default_for("Elegoo", "TPU 95A").expect("Elegoo TPU 95A");
        assert!(tpu.override_retraction);
        assert!((tpu.retraction_length_override - 0.4).abs() < 0.01);
        assert!(!tpu.pressure_advance_enabled);

        let abs = FilamentProfile::default_for("Bambu", "ABS").expect("Bambu ABS");
        assert!((abs.chamber_temp - 50.0).abs() < 0.1);
        assert!((abs.shrinkage_z_pct - 99.7).abs() < 0.05);

        let pps = FilamentProfile::default_for("Bambu", "PPS-CF").expect("Bambu PPS-CF");
        assert!((pps.softening_temp - 180.0).abs() < 0.1);
        assert!((pps.chamber_temp - 65.0).abs() < 0.1);
    }

    #[test]
    fn printer_and_filament_overrides_roundtrip_cleanly() {
        let mut printers = PrinterProfile::presets();
        let x3_idx = printers
            .iter()
            .position(|p| p.vendor == "Artillery" && p.name == "Sidewinder X3 Pro")
            .unwrap();
        printers[x3_idx].nozzle_diameter = 0.6;
        printers[x3_idx].z_offset = -0.08;
        printers[x3_idx].machine_start_gcode = "G28\nG29 ; custom mesh".to_string();
        let p_ini = PrinterProfile::serialize_overrides(&printers);
        assert!(p_ini.contains("[Artillery|Sidewinder X3 Pro]"));
        assert!(!p_ini.contains("[Bambu Lab|X1-Carbon]"));

        let mut fresh_printers = PrinterProfile::presets();
        PrinterProfile::apply_overrides_str(&mut fresh_printers, &p_ini);
        assert!((fresh_printers[x3_idx].nozzle_diameter - 0.6).abs() < 0.001);
        assert!((fresh_printers[x3_idx].z_offset + 0.08).abs() < 0.001);
        assert_eq!(fresh_printers[x3_idx].machine_start_gcode, "G28\nG29 ; custom mesh");

        let mut filaments = FilamentProfile::presets();
        let petg_idx = filaments
            .iter()
            .position(|f| f.vendor == "Elegoo" && f.name == "Rapid PETG")
            .unwrap();
        filaments[petg_idx].nozzle_temp = 248.0;
        filaments[petg_idx].aux_part_fan_pct = 35.0;
        filaments[petg_idx].filament_start_gcode = "; PETG line 1\n; PETG line 2".to_string();
        let f_ini = FilamentProfile::serialize_overrides(&filaments);
        assert!(f_ini.contains("[Elegoo|Rapid PETG]"));
        assert!(!f_ini.contains("[Bambu|PLA Basic]"));

        let mut fresh_filaments = FilamentProfile::presets();
        FilamentProfile::apply_overrides_str(&mut fresh_filaments, &f_ini);
        assert!((fresh_filaments[petg_idx].nozzle_temp - 248.0).abs() < 0.01);
        assert!((fresh_filaments[petg_idx].aux_part_fan_pct - 35.0).abs() < 0.01);
        assert_eq!(
            fresh_filaments[petg_idx].filament_start_gcode,
            "; PETG line 1\n; PETG line 2"
        );

        // Verify duplicating a modified profile keeps BOTH the modified original and the custom copy
        let mut p_copy = printers[x3_idx].clone();
        p_copy.name = "Sidewinder X3 Pro (0.6mm)".to_string();
        p_copy.z_offset = 0.05;
        printers.push(p_copy);
        let p_ini_both = PrinterProfile::serialize_overrides(&printers);
        let mut reload_p = PrinterProfile::presets();
        PrinterProfile::apply_overrides_str(&mut reload_p, &p_ini_both);
        let orig_p = reload_p
            .iter()
            .find(|p| p.vendor == "Artillery" && p.name == "Sidewinder X3 Pro")
            .unwrap();
        let copy_p = reload_p
            .iter()
            .find(|p| p.vendor == "Artillery" && p.name == "Sidewinder X3 Pro (0.6mm)")
            .unwrap();
        assert!((orig_p.z_offset + 0.08).abs() < 0.001);
        assert!((copy_p.z_offset - 0.05).abs() < 0.001);

        let mut f_copy = filaments[petg_idx].clone();
        f_copy.name = "Rapid PETG (Fast)".to_string();
        f_copy.nozzle_temp = 255.0;
        filaments.push(f_copy);
        let f_ini_both = FilamentProfile::serialize_overrides(&filaments);
        let mut reload_f = FilamentProfile::presets();
        FilamentProfile::apply_overrides_str(&mut reload_f, &f_ini_both);
        let orig_f = reload_f
            .iter()
            .find(|f| f.vendor == "Elegoo" && f.name == "Rapid PETG")
            .unwrap();
        let copy_f = reload_f
            .iter()
            .find(|f| f.vendor == "Elegoo" && f.name == "Rapid PETG (Fast)")
            .unwrap();
        assert!((orig_f.nozzle_temp - 248.0).abs() < 0.01);
        assert!((copy_f.nozzle_temp - 255.0).abs() < 0.01);
        assert_eq!(copy_f.material, "PETG");
    }

    #[test]
    fn process_overrides_and_copy_roundtrip_cleanly() {
        let mut procs = ProcessProfile::presets();
        procs[2].layer_height = 0.16;
        procs[2].wall_loops = 4;
        procs[2].sparse_infill_pattern = InfillPattern::Crosshatch;

        let mut custom = procs[2].clone();
        custom.name = "0.16mm Custom Strong".to_string();
        custom.sparse_infill_density = 35.0;
        procs.push(custom);

        let ini = ProcessProfile::serialize_overrides(&procs);
        assert!(ini.contains("[0.20mm Standard]"));
        assert!(ini.contains("[0.16mm Custom Strong]"));
        assert!(!ini.contains("[0.28mm Extra Draft]"));

        let mut reloaded = ProcessProfile::presets();
        ProcessProfile::apply_overrides_str(&mut reloaded, &ini);
        assert!((reloaded[2].layer_height - 0.16).abs() < 0.001);
        assert_eq!(reloaded[2].wall_loops, 4);
        assert_eq!(reloaded[2].sparse_infill_pattern, InfillPattern::Crosshatch);
        let custom_reloaded = reloaded
            .iter()
            .find(|p| p.name == "0.16mm Custom Strong")
            .expect("custom process copy reloaded");
        assert!((custom_reloaded.sparse_infill_density - 35.0).abs() < 0.01);
    }

    #[test]
    fn import_orca_printer_bundle_loads_printer_filament_and_process() {
        use std::io::Write as _;

        let tmp = std::env::temp_dir().join("ferrislicer_test_import.orca_printer");
        {
            let f = std::fs::File::create(&tmp).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();

            z.start_file("printer/Artillery Sidewinder X3 Pro 0.4 nozzle - Copy.json", opts).unwrap();
            z.write_all(br#"{
                "name": "Artillery Sidewinder X3 Pro 0.4 nozzle - Copy",
                "printer_model": "Artillery Sidewinder X3 Pro",
                "inherits": "Artillery Sidewinder X3 Pro 0.4 nozzle",
                "printable_area": ["0x0", "240x0", "240x245", "0x245"],
                "printable_height": "260",
                "nozzle_diameter": ["0.4"],
                "gcode_flavor": "marlin2",
                "retraction_length": ["2.2"],
                "z_hop": ["0.4"],
                "emit_machine_limits_to_gcode": "0",
                "machine_start_gcode": "G28;\nM420 S1\nNOZZLE_WIPE"
            }"#).unwrap();

            z.start_file("filament/Elegoo Rapid PETG @System - Copy.json", opts).unwrap();
            z.write_all(br#"{
                "name": "Elegoo Rapid PETG @System - Copy",
                "inherits": "Elegoo Rapid PETG @System",
                "filament_cost": ["12"]
            }"#).unwrap();

            z.start_file("process/0.20mm Standard @Artillery X3Pro 0.4 nozzle - Copy.json", opts).unwrap();
            z.write_all(br#"{
                "name": "0.20mm Standard @Artillery X3Pro 0.4 nozzle - Copy",
                "inherits": "0.20mm Standard @Artillery X3Pro 0.4 nozzle",
                "brim_type": "brim_ears",
                "enable_support": "1",
                "support_type": "tree(auto)",
                "support_critical_regions_only": "1"
            }"#).unwrap();
            z.finish().unwrap();
        }

        let mut printers = PrinterProfile::presets();
        let mut filaments = FilamentProfile::presets();
        let mut processes = ProcessProfile::presets();
        let summary = import_orca_config_file(&tmp, &mut printers, &mut filaments, &mut processes)
            .expect("import_orca_config_file should succeed");
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(summary.printers_imported, 1);
        assert_eq!(summary.filaments_imported, 1);
        assert_eq!(summary.processes_imported, 1);
        let imp_p = &printers[summary.last_printer_idx.unwrap()];
        assert_eq!(imp_p.vendor, "Artillery");
        assert!(imp_p.machine_start_gcode.contains("M420 S1"));
        assert!(!imp_p.emit_machine_limits_to_gcode);
        let imp_f = &filaments[summary.last_filament_idx.unwrap()];
        assert!((imp_f.cost_per_kg - 12.0).abs() < 0.01);
        let imp_proc = &processes[summary.last_process_idx.unwrap()];
        assert_eq!(imp_proc.adhesion, AdhesionType::BrimEars);
        assert!(imp_proc.enable_support);
    }

    #[test]
    fn staged_import_selective_overwrite_and_prusaslicer_ini() {
        let tmp_json = std::env::temp_dir().join("ferrislicer_test_selective.json");
        std::fs::write(
            &tmp_json,
            r#"{
                "name": "Artillery Sidewinder X3 Pro Custom",
                "printer_model": "Artillery Sidewinder X3 Pro",
                "retraction_length": ["3.5"],
                "z_hop": ["0.8"],
                "machine_start_gcode": "G28;\nM420 S1\n; custom start"
            }"#,
        )
        .unwrap();

        let mut printers = PrinterProfile::presets();
        let mut filaments = FilamentProfile::presets();
        let mut processes = ProcessProfile::presets();

        let mut items = stage_external_config_file(
            &tmp_json,
            &printers,
            &filaments,
            &processes,
            0,
            0,
            0,
        )
        .expect("stage json");
        let _ = std::fs::remove_file(&tmp_json);

        assert_eq!(items.len(), 1);
        assert!(items[0].suggested_new_name.starts_with("[Orca]"));

        // Switch to OverwriteExisting on target_idx and uncheck z_hop
        items[0].mode = ImportTargetMode::OverwriteExisting;
        let target_idx = items[0].target_idx;
        let orig_zhop = printers[target_idx].z_hop;
        recompute_staged_diffs(&mut items[0], &printers, &filaments, &processes);
        assert!(items[0].diffs.iter().any(|d| d.key == "retraction_length"));
        assert!(items[0].diffs.iter().any(|d| d.key == "z_hop"));
        for d in &mut items[0].diffs {
            if d.key == "z_hop" {
                d.selected = false;
            }
        }

        let summary = apply_staged_imports(&items, &mut printers, &mut filaments, &mut processes);
        assert_eq!(summary.printers_imported, 1);
        assert!((printers[target_idx].retraction_length - 3.5).abs() < 0.01);
        assert!((printers[target_idx].z_hop - orig_zhop).abs() < 0.01);

        // Test PrusaSlicer INI bundle parsing
        let tmp_ini = std::env::temp_dir().join("ferrislicer_test_prusa.ini");
        std::fs::write(
            &tmp_ini,
            "# generated by PrusaSlicer 2.8.0\n\
             [printer:Custom CoreXY]\n\
             bed_shape = 0x0,300x0,300x300,0x300\n\
             max_print_height = 320\n\
             nozzle_diameter = 0.6\n\
             start_gcode = G28\\nM420 S1\n\
             [print:0.20mm Prusa Fast]\n\
             layer_height = 0.2\n\
             perimeters = 4\n\
             fill_density = 25%\n",
        )
        .unwrap();

        let ini_items = stage_external_config_file(
            &tmp_ini,
            &printers,
            &filaments,
            &processes,
            0,
            0,
            0,
        )
        .expect("stage prusa ini");
        let _ = std::fs::remove_file(&tmp_ini);

        assert_eq!(ini_items.len(), 2);
        assert_eq!(ini_items[0].source, SlicerSource::PrusaSlicer);
        assert!(ini_items[0].suggested_new_name.starts_with("[Prusa]"));
        if let StagedProfile::Printer(ref p) = ini_items[0].staged {
            assert!((p.build_volume.x - 300.0).abs() < 0.01);
            assert!((p.build_volume.z - 320.0).abs() < 0.01);
            assert!((p.nozzle_diameter - 0.6).abs() < 0.01);
            assert!(p.machine_start_gcode.contains("M420 S1"));
        } else {
            panic!("expected staged printer");
        }
        if let StagedProfile::Process(ref pr) = ini_items[1].staged {
            assert_eq!(pr.wall_loops, 4);
            assert!((pr.sparse_infill_density - 25.0).abs() < 0.01);
        } else {
            panic!("expected staged process");
        }
    }
}
