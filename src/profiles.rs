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
                machine_start_gcode: Self::default_start_gcode(flavor),
                machine_end_gcode: Self::default_end_gcode(flavor),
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

/// Material and extrusion behavior of a filament spool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilamentProfile {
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
    pub bed_temp: f32,
    pub first_layer_bed_temp: f32,
    pub flow_ratio: f32,
    pub max_volumetric_speed: f32,
    pub fan_percent: f32,
    pub pressure_advance: f32,
    pub shrinkage_xy_pct: f32,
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
            || (self.flow_ratio - other.flow_ratio).abs() > 0.0005
            || (self.max_volumetric_speed - other.max_volumetric_speed).abs() > 0.05
            || (self.fan_percent - other.fan_percent).abs() > 0.05
            || (self.pressure_advance - other.pressure_advance).abs() > 0.0002
            || (self.shrinkage_xy_pct - other.shrinkage_xy_pct).abs() > 0.005
    }

    /// Comprehensive alphabetically sorted database of 115+ real-world filaments across brands.
    pub fn presets() -> Vec<Self> {
        let mut list = Vec::with_capacity(125);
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
                bed_temp: bed,
                first_layer_bed_temp: bed,
                flow_ratio: flow,
                max_volumetric_speed: vol,
                fan_percent: fan,
                pressure_advance: pa,
                shrinkage_xy_pct: shrink,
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
}

impl SupportType {
    pub const ALL: [Self; 3] = [Self::NormalAuto, Self::TreeAuto, Self::TreeOrganic];
    pub fn label(self) -> &'static str {
        match self {
            Self::NormalAuto => "Normal (Auto)",
            Self::TreeAuto => "Tree (Auto)",
            Self::TreeOrganic => "Tree (Organic)",
        }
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
    Hollow,
}

impl SupportPattern {
    pub const ALL: [Self; 3] = [Self::Rectilinear, Self::RectilinearGrid, Self::Hollow];
    pub fn label(self) -> &'static str {
        match self {
            Self::Rectilinear => "Rectilinear",
            Self::RectilinearGrid => "Grid",
            Self::Hollow => "Hollow",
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
    pub wall_generator: WallGenerator,
    pub wall_order: WallOrder,
    pub precise_wall: bool,
    pub precise_z_height: bool,
    pub resolution_mm: f32,
    pub arc_fitting: bool,
    pub elephant_foot_compensation: f32,
    pub xy_contour_compensation: f32,
    pub xy_hole_compensation: f32,
    pub ironing_enabled: bool,
    pub ironing_type: IroningType,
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
    pub sparse_infill_density: f32,
    pub sparse_infill_pattern: InfillPattern,
    pub infill_wall_overlap_pct: f32,
    pub infill_direction_deg: f32,
    pub infill_combination: usize,
    pub solid_infill_threshold_area: f32,

    // --- Speed & Acceleration ---
    pub first_layer_speed: f32,
    pub first_layer_infill_speed: f32,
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
    pub overhang_speed_10_25: f32,
    pub overhang_speed_25_50: f32,
    pub overhang_speed_50_75: f32,
    pub overhang_speed_75_100: f32,
    pub support_speed: f32,
    pub support_interface_speed: f32,
    pub travel_speed: f32,
    pub normal_accel: f32,
    pub outer_wall_accel: f32,
    pub inner_wall_accel: f32,
    pub sparse_infill_accel: f32,
    pub bridge_accel: f32,
    pub first_layer_accel: f32,
    pub top_surface_accel: f32,
    pub travel_accel: f32,
    pub accel_to_decel_enable: bool,
    pub accel_to_decel_factor: f32,
    pub extrusion_rate_smoothing: f32,
    pub xy_jerk: f32,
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
    pub support_top_z_distance: f32,
    pub support_bottom_z_distance: f32,
    pub support_interface_layers: usize,
    pub support_interface_bottom_layers: usize,
    pub support_interface_spacing: f32,
    pub support_xy_distance: f32,
    pub tree_branch_angle: f32,
    pub tree_branch_diameter: f32,
    pub tree_branch_diameter_angle: f32,
    pub tree_branch_distance: f32,
    pub tree_tip_diameter: f32,
    pub tree_support_auto_brim: bool,
    pub tree_support_brim_width: f32,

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
    pub support_filament: usize,
    pub support_interface_filament: usize,
    pub flush_into_infill: bool,
    pub flush_into_support: bool,
    pub ooze_prevention: bool,
    pub standby_temperature_delta: f32,

    // --- Others / Adhesion / Special Modes ---
    pub adhesion: AdhesionType,
    pub skirt_loops: usize,
    pub skirt_height: usize,
    pub skirt_distance: f32,
    pub draft_shield: DraftShieldMode,
    pub brim_width: f32,
    pub brim_object_gap: f32,
    pub brim_ears_max_angle: f32,
    pub brim_ears_detection_length: f32,
    pub raft_layers: usize,
    pub raft_contact_z: f32,
    pub print_sequence: PrintSequence,
    pub spiral_vase_mode: bool,
    pub fuzzy_skin: FuzzySkinMode,
    pub fuzzy_skin_first_layer: bool,
    pub fuzzy_skin_noise_type: FuzzySkinNoise,
    pub fuzzy_skin_thickness: f32,
    pub fuzzy_skin_point_dist: f32,
    pub reduce_infill_retraction: bool,
    pub exclude_objects: bool,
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
            wall_generator: WallGenerator::Arachne,
            wall_order: WallOrder::InnerOuter,
            precise_wall: true,
            precise_z_height: true,
            resolution_mm: 0.012,
            arc_fitting: false,
            elephant_foot_compensation: 0.15,
            xy_contour_compensation: 0.0,
            xy_hole_compensation: 0.0,
            ironing_enabled: false,
            ironing_type: IroningType::TopSurfaces,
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
            sparse_infill_density: 15.0,
            sparse_infill_pattern: InfillPattern::Gyroid,
            infill_wall_overlap_pct: 15.0,
            infill_direction_deg: 45.0,
            infill_combination: 1,
            solid_infill_threshold_area: 0.0,
            // Speed & Accel
            first_layer_speed: 50.0,
            first_layer_infill_speed: 105.0,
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
            overhang_speed_10_25: 60.0,
            overhang_speed_25_50: 40.0,
            overhang_speed_50_75: 25.0,
            overhang_speed_75_100: 15.0,
            support_speed: 130.0,
            support_interface_speed: 80.0,
            travel_speed: 500.0,
            normal_accel: 8_000.0,
            outer_wall_accel: 4_500.0,
            inner_wall_accel: 6_500.0,
            sparse_infill_accel: 8_000.0,
            bridge_accel: 2_000.0,
            first_layer_accel: 500.0,
            top_surface_accel: 2_000.0,
            travel_accel: 10_000.0,
            accel_to_decel_enable: true,
            accel_to_decel_factor: 50.0,
            extrusion_rate_smoothing: 0.0,
            xy_jerk: 9.0,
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
            support_top_z_distance: 0.20,
            support_bottom_z_distance: 0.20,
            support_interface_layers: 3,
            support_interface_bottom_layers: 2,
            support_interface_spacing: 0.50,
            support_xy_distance: 0.35,
            tree_branch_angle: 40.0,
            tree_branch_diameter: 5.0,
            tree_branch_diameter_angle: 5.0,
            tree_branch_distance: 5.0,
            tree_tip_diameter: 0.8,
            tree_support_auto_brim: true,
            tree_support_brim_width: 3.0,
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
            support_filament: 0,
            support_interface_filament: 0,
            flush_into_infill: false,
            flush_into_support: true,
            ooze_prevention: false,
            standby_temperature_delta: -5.0,
            // Others
            adhesion: AdhesionType::Skirt,
            skirt_loops: 2,
            skirt_height: 1,
            skirt_distance: 4.0,
            draft_shield: DraftShieldMode::Disabled,
            brim_width: 5.0,
            brim_object_gap: 0.15,
            brim_ears_max_angle: 125.0,
            brim_ears_detection_length: 1.0,
            raft_layers: 0,
            raft_contact_z: 0.15,
            print_sequence: PrintSequence::ByLayer,
            spiral_vase_mode: false,
            fuzzy_skin: FuzzySkinMode::None,
            fuzzy_skin_first_layer: false,
            fuzzy_skin_noise_type: FuzzySkinNoise::Classic,
            fuzzy_skin_thickness: 0.30,
            fuzzy_skin_point_dist: 0.80,
            reduce_infill_retraction: true,
            exclude_objects: true,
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
}
