use std::f32::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ferrislicer::mesh::{
    load_mesh_file, make_benchmark_boat, make_calibration_cube, make_cylinder_part,
    make_flow_chips, make_overhang_test, make_pa_tower, make_parametric_bracket,
    make_retraction_tower, make_temp_tower, make_volumetric_test, Mesh, SceneObject, Transform,
    Vec3,
};
use ferrislicer::profiles::{
    AdhesionType, CalibrationHook, FilamentProfile, GcodeFlavor, InfillPattern, Kinematics,
    PrinterProfile, ProcessProfile, SupportType,
};
use ferrislicer::slicer::{
    bridge_extrusion_spacing, flow_mm3_per_mm, generate_full_gcode_with_thumbnails,
    rounded_rectangle_extrusion_spacing, slice_plate, FeatureKind, SliceResult,
};
use ferrislicer::support::SupportPlan;
use ferrislicer::viewport::render_plate_gcode_thumbnails;

const SERVER_NAME: &str = "ferrislicer-mcp";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";

// ============================================================================
// Minimal, RFC 8259-compliant JSON value, parser, and serializer (zero deps)
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn obj(entries: Vec<(&str, Json)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    fn s(v: impl Into<String>) -> Self {
        Self::Str(v.into())
    }

    fn n(v: f64) -> Self {
        if v.is_finite() {
            Self::Number(v)
        } else {
            Self::Null
        }
    }

    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Number(n) => Some(*n),
            _ => None,
        }
    }

    fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|n| n as f32)
    }

    fn as_usize(&self) -> Option<usize> {
        self.as_f64()
            .filter(|n| *n >= 0.0)
            .map(|n| n.round() as usize)
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    fn to_compact_string(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out, None, 0);
        out
    }

    fn to_pretty_string(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out, Some(2), 0);
        out
    }

    fn write_json(&self, out: &mut String, indent: Option<usize>, depth: usize) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Number(n) => {
                if !n.is_finite() {
                    out.push_str("null");
                } else if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
                    let _ = write!(out, "{}", *n as i64);
                } else {
                    let _ = write!(out, "{n}");
                }
            }
            Json::Str(s) => write_escaped_str(out, s),
            Json::Array(items) => {
                out.push('[');
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    if let Some(step) = indent {
                        out.push('\n');
                        for _ in 0..((depth + 1) * step) {
                            out.push(' ');
                        }
                    }
                    item.write_json(out, indent, depth + 1);
                }
                if !items.is_empty() {
                    if let Some(step) = indent {
                        out.push('\n');
                        for _ in 0..(depth * step) {
                            out.push(' ');
                        }
                    }
                }
                out.push(']');
            }
            Json::Object(entries) => {
                out.push('{');
                for (idx, (k, v)) in entries.iter().enumerate() {
                    if idx > 0 {
                        out.push(',');
                    }
                    if let Some(step) = indent {
                        out.push('\n');
                        for _ in 0..((depth + 1) * step) {
                            out.push(' ');
                        }
                    }
                    write_escaped_str(out, k);
                    out.push(':');
                    if indent.is_some() {
                        out.push(' ');
                    }
                    v.write_json(out, indent, depth + 1);
                }
                if !entries.is_empty() {
                    if let Some(step) = indent {
                        out.push('\n');
                        for _ in 0..(depth * step) {
                            out.push(' ');
                        }
                    }
                }
                out.push('}');
            }
        }
    }
}

fn write_escaped_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn parse(input: &'a str) -> Result<Json, String> {
        let mut p = Self {
            bytes: input.as_bytes(),
            pos: 0,
        };
        let val = p.parse_value()?;
        p.skip_ws();
        if p.pos != p.bytes.len() {
            return Err(format!("Unexpected trailing data at byte {}", p.pos));
        }
        Ok(val)
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => self.parse_literal(b"null", Json::Null),
            Some(b't') => self.parse_literal(b"true", Json::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", Json::Bool(false)),
            Some(b'"') => self.parse_string().map(Json::Str),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(format!(
                "Unexpected byte '{}' at position {}",
                c as char, self.pos
            )),
            None => Err("Unexpected end of JSON input".to_string()),
        }
    }

    fn parse_literal(&mut self, lit: &[u8], val: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("Invalid literal at position {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("Expected '\"' at position {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "Unterminated escape sequence".to_string())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if (0xDC00..=0xDFFF).contains(&low) {
                                    let combined = 0x10000
                                        + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                    if let Some(ch) = char::from_u32(combined) {
                                        out.push(ch);
                                        continue;
                                    }
                                }
                            }
                            return Err("Invalid UTF-16 surrogate pair".to_string());
                        }
                        let ch = char::from_u32(code as u32)
                            .ok_or_else(|| "Invalid unicode scalar".to_string())?;
                        out.push(ch);
                    }
                    other => {
                        return Err(format!("Invalid escape '\\{}'", other as char));
                    }
                }
            } else {
                let s = std::str::from_utf8(&self.bytes[self.pos..])
                    .map_err(|_| "Invalid UTF-8 in string".to_string())?;
                let ch = s.chars().next().ok_or_else(|| "EOF in string".to_string())?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("Unterminated JSON string".to_string())
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| "Truncated \\uXXXX escape".to_string())?;
        let hex = std::str::from_utf8(slice).map_err(|_| "Invalid hex escape".to_string())?;
        self.pos += 4;
        u16::from_str_radix(hex, 16).map_err(|_| format!("Invalid hex digits '{hex}'"))
    }

    fn parse_number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "Invalid UTF-8 in number".to_string())?;
        let val = s
            .parse::<f64>()
            .map_err(|_| format!("Invalid number '{s}'"))?;
        Ok(Json::Number(val))
    }

    fn parse_array(&mut self) -> Result<Json, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(format!("Expected ',' or ']' at position {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, String> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("Expected ':' at position {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(entries));
                }
                _ => return Err(format!("Expected ',' or '}}' at position {}", self.pos)),
            }
        }
    }
}

// ============================================================================
// Domain helpers for resolving profiles, meshes, and transforms
// ============================================================================

fn round3(v: f32) -> f64 {
    ((v as f64) * 1000.0).round() / 1000.0
}

fn resolve_printer(query: Option<&str>) -> Result<PrinterProfile, String> {
    let presets = PrinterProfile::presets();
    let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(presets.into_iter().next().expect("printer presets non-empty"));
    };
    let ql = q.to_ascii_lowercase();
    presets
        .iter()
        .find(|p| p.display_name().to_ascii_lowercase() == ql)
        .or_else(|| {
            presets
                .iter()
                .find(|p| format!("{} {}", p.vendor, p.name).to_ascii_lowercase() == ql)
        })
        .or_else(|| {
            presets.iter().find(|p| {
                format!("{} {}", p.vendor, p.name)
                    .to_ascii_lowercase()
                    .contains(&ql)
            })
        })
        .cloned()
        .ok_or_else(|| format!("No printer preset matched '{q}'. Use list_printers to search."))
}

fn resolve_filament(query: Option<&str>) -> Result<FilamentProfile, String> {
    let presets = FilamentProfile::presets();
    let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(presets
            .into_iter()
            .next()
            .expect("filament presets non-empty"));
    };
    let ql = q.to_ascii_lowercase();
    presets
        .iter()
        .find(|f| f.display_name().to_ascii_lowercase() == ql)
        .or_else(|| {
            presets.iter().find(|f| {
                format!("{} {} {}", f.vendor, f.name, f.material)
                    .to_ascii_lowercase()
                    .contains(&ql)
            })
        })
        .cloned()
        .ok_or_else(|| format!("No filament preset matched '{q}'. Use list_filaments to search."))
}

fn resolve_process(query: Option<&str>) -> Result<ProcessProfile, String> {
    let presets = ProcessProfile::presets();
    let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(presets
            .into_iter()
            .nth(2)
            .expect("0.20mm Standard preset exists"));
    };
    let ql = q.to_ascii_lowercase();
    presets
        .iter()
        .find(|p| p.name.to_ascii_lowercase() == ql)
        .or_else(|| {
            presets
                .iter()
                .find(|p| p.name.to_ascii_lowercase().contains(&ql))
        })
        .cloned()
        .ok_or_else(|| {
            format!("No process preset matched '{q}'. Use list_process_profiles to list options.")
        })
}

fn load_mesh_or_sample(args: &Json) -> Result<(String, Mesh, bool), String> {
    if let Some(path_str) = args.get("mesh_path").and_then(Json::as_str) {
        let p = Path::new(path_str);
        let mut mesh = load_mesh_file(p).map_err(|e| format!("Failed to load '{path_str}': {e}"))?;
        let fixed_winding = mesh.fix_winding();
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("model")
            .to_string();
        return Ok((name, mesh, fixed_winding));
    }
    if let Some(sample) = args.get("sample").and_then(Json::as_str) {
        let (name, mut mesh) = match sample.to_ascii_lowercase().as_str() {
            "boat" => ("Benchmark_Boat.stl", make_benchmark_boat()),
            "cube" => ("Calibration_Cube_20mm.stl", make_calibration_cube(20.0)),
            "bracket" => ("Parametric_Bracket.stl", make_parametric_bracket()),
            "cylinder" => ("Cylinder_Part.stl", make_cylinder_part(18.0, 36.0)),
            "temp" | "temp_tower" => ("TempTower_230-190C.stl", make_temp_tower(6)),
            "flow" | "flow_chips" => ("FlowRate_Pass1_Chips.stl", make_flow_chips(9)),
            "retraction" => ("Retraction_Tower.stl", make_retraction_tower(32.0)),
            "pa" | "pressure_advance" => ("PA_Tower.stl", make_pa_tower(30.0)),
            "volumetric" | "volumetric_speed" => {
                ("Volumetric_Test.stl", make_volumetric_test(30.0))
            }
            "overhang" => ("Overhang_Test_35-65deg.stl", make_overhang_test()),
            other => {
                return Err(format!(
                    "Unknown sample '{other}'. Valid samples: boat, cube, bracket, cylinder, temp, flow, retraction, pa, volumetric, overhang."
                ));
            }
        };
        let fixed = mesh.fix_winding();
        return Ok((name.to_string(), mesh, fixed));
    }
    Err("Provide either 'mesh_path' (.stl/.obj/.3mf) or 'sample' (boat, cube, bracket, cylinder, temp, flow, retraction, pa, volumetric, overhang).".to_string())
}

fn parse_vec3_opt(val: Option<&Json>, default: Vec3) -> Vec3 {
    let Some(arr) = val.and_then(Json::as_array) else {
        return default;
    };
    if arr.len() == 3 {
        Vec3::new(
            arr[0].as_f32().unwrap_or(default.x),
            arr[1].as_f32().unwrap_or(default.y),
            arr[2].as_f32().unwrap_or(default.z),
        )
    } else {
        default
    }
}

fn parse_transform(args: &Json) -> Transform {
    let mut tf = Transform::default();
    if let Some(scale_num) = args.get("scale").and_then(Json::as_f32) {
        let s = scale_num.clamp(0.01, 100.0);
        tf.scale = Vec3::new(s, s, s);
    } else {
        tf.scale = parse_vec3_opt(args.get("scale"), tf.scale);
    }
    tf.rotation_deg = parse_vec3_opt(args.get("rotation_deg"), tf.rotation_deg);
    tf.position = parse_vec3_opt(args.get("position"), tf.position);
    tf
}

fn parse_infill_pattern(s: &str) -> Result<InfillPattern, String> {
    match s.to_ascii_lowercase().as_str() {
        "gyroid" => Ok(InfillPattern::Gyroid),
        "crosshatch" => Ok(InfillPattern::Crosshatch),
        "grid" => Ok(InfillPattern::Grid),
        "rectilinear" => Ok(InfillPattern::Rectilinear),
        "honeycomb" => Ok(InfillPattern::Honeycomb),
        "triangles" => Ok(InfillPattern::Triangles),
        "lines" => Ok(InfillPattern::Lines),
        "cubic" => Ok(InfillPattern::Cubic),
        "adaptive_cubic" | "adaptivecubic" => Ok(InfillPattern::AdaptiveCubic),
        "lightning" => Ok(InfillPattern::Lightning),
        "concentric" => Ok(InfillPattern::Concentric),
        other => Err(format!(
            "Unknown infill_pattern '{other}'. Valid: gyroid, crosshatch, grid, rectilinear, honeycomb, triangles, lines, cubic, adaptive_cubic, lightning, concentric."
        )),
    }
}

fn parse_support_type(s: &str) -> Result<SupportType, String> {
    match s.to_ascii_lowercase().as_str() {
        "normal" | "normal_auto" => Ok(SupportType::NormalAuto),
        "tree" | "tree_auto" => Ok(SupportType::TreeAuto),
        "organic" | "tree_organic" => Ok(SupportType::TreeOrganic),
        other => Err(format!(
            "Unknown support_type '{other}'. Valid: normal_auto, tree_auto, tree_organic."
        )),
    }
}

fn parse_adhesion(s: &str) -> Result<AdhesionType, String> {
    match s.to_ascii_lowercase().as_str() {
        "none" => Ok(AdhesionType::None),
        "skirt" => Ok(AdhesionType::Skirt),
        "auto_brim" | "autobrim" => Ok(AdhesionType::AutoBrim),
        "brim" | "outer_brim" => Ok(AdhesionType::Brim),
        "brim_inner_outer" => Ok(AdhesionType::BrimInnerOuter),
        "brim_ears" | "mouse_ears" => Ok(AdhesionType::BrimEars),
        "raft" => Ok(AdhesionType::Raft),
        other => Err(format!(
            "Unknown adhesion '{other}'. Valid: none, skirt, auto_brim, brim, brim_inner_outer, brim_ears, raft."
        )),
    }
}

fn slice_result_to_json(
    result: &SliceResult,
    printer: &PrinterProfile,
    filament: &FilamentProfile,
    process: &ProcessProfile,
    output_gcode_path: Option<&str>,
) -> Json {
    let mut breakdown = Vec::new();
    for (idx, kind) in FeatureKind::ALL.iter().enumerate() {
        let st = result.feature_stats[idx];
        if st.segment_count > 0 {
            breakdown.push(Json::obj(vec![
                ("feature", Json::s(kind.label())),
                ("time_s", Json::n(round3(st.time_s))),
                ("filament_mm", Json::n(round3(st.filament_mm))),
                ("segments", Json::n(st.segment_count as f64)),
            ]));
        }
    }

    Json::obj(vec![
        ("printer", Json::s(printer.display_name())),
        ("filament", Json::s(filament.display_name())),
        ("process", Json::s(process.name.clone())),
        ("gcode_flavor", Json::s(printer.gcode_flavor.label())),
        ("layers", Json::n(result.layers.len() as f64)),
        (
            "slice_duration_ms",
            Json::n((result.slice_duration_ms * 100.0).round() / 100.0),
        ),
        ("threads_used", Json::n(result.threads_used as f64)),
        (
            "estimated_time",
            Json::s(SliceResult::format_duration(result.total_time_s)),
        ),
        ("total_time_s", Json::n(round3(result.total_time_s))),
        (
            "total_filament_mm",
            Json::n(round3(result.total_filament_mm)),
        ),
        (
            "total_filament_m",
            Json::n(round3(result.total_filament_mm / 1000.0)),
        ),
        ("total_filament_g", Json::n(round3(result.total_filament_g))),
        (
            "estimated_cost_usd",
            Json::n(((result.estimated_cost as f64) * 100.0).round() / 100.0),
        ),
        ("peak_flow_mm3_s", Json::n(round3(result.peak_flow_mm3_s))),
        ("peak_speed_mm_s", Json::n(round3(result.peak_speed_mm_s))),
        (
            "total_gcode_lines",
            Json::n(result.total_gcode_lines as f64),
        ),
        ("feature_breakdown", Json::Array(breakdown)),
        (
            "warnings",
            Json::Array(result.warnings.iter().cloned().map(Json::Str).collect()),
        ),
        (
            "gcode_preview_head",
            Json::Array(
                result
                    .gcode_preview_lines
                    .iter()
                    .take(25)
                    .cloned()
                    .map(Json::Str)
                    .collect(),
            ),
        ),
        (
            "output_gcode_path",
            match output_gcode_path {
                Some(p) => Json::s(p),
                None => Json::Null,
            },
        ),
    ])
}

// ============================================================================
// Tool implementations
// ============================================================================

fn tool_list_printers(args: &Json) -> Result<Json, String> {
    let query = args
        .get("query")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let vendor = args
        .get("vendor")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let kinematics_filter = args
        .get("kinematics")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let flavor_filter = args
        .get("gcode_flavor")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let enclosed_filter = args.get("enclosed").and_then(Json::as_bool);
    let limit = args
        .get("limit")
        .and_then(Json::as_usize)
        .unwrap_or(25)
        .clamp(1, 200);

    let all = PrinterProfile::presets();
    let total_database = all.len();
    let filtered: Vec<&PrinterProfile> = all
        .iter()
        .filter(|p| {
            if let Some(ref q) = query {
                let hay = format!("{} {}", p.vendor, p.name).to_ascii_lowercase();
                if !hay.contains(q) {
                    return false;
                }
            }
            if let Some(ref v) = vendor {
                if !p.vendor.to_ascii_lowercase().contains(v) {
                    return false;
                }
            }
            if let Some(ref k) = kinematics_filter {
                let k_str = match p.kinematics {
                    Kinematics::CoreXY => "corexy",
                    Kinematics::BedSlinger => "bedslinger",
                    Kinematics::CoreXZ => "corexz",
                    Kinematics::IDEX => "idex",
                    Kinematics::Delta => "delta",
                };
                if k_str != k.replace([' ', '-', '_'], "") {
                    return false;
                }
            }
            if let Some(ref f) = flavor_filter {
                let f_str = match p.gcode_flavor {
                    GcodeFlavor::Klipper => "klipper",
                    GcodeFlavor::Marlin => "marlin",
                    GcodeFlavor::Bambu => "bambu",
                };
                if !f.contains(f_str) {
                    return false;
                }
            }
            if let Some(enc) = enclosed_filter {
                if p.enclosed != enc {
                    return false;
                }
            }
            true
        })
        .collect();

    let total_matched = filtered.len();
    let items: Vec<Json> = filtered
        .into_iter()
        .take(limit)
        .map(|p| {
            Json::obj(vec![
                ("vendor", Json::s(p.vendor.clone())),
                ("name", Json::s(p.name.clone())),
                ("display_name", Json::s(p.display_name())),
                ("kinematics", Json::s(p.kinematics.label())),
                ("enclosed", Json::Bool(p.enclosed)),
                (
                    "build_volume_mm",
                    Json::Array(vec![
                        Json::n(p.build_volume.x as f64),
                        Json::n(p.build_volume.y as f64),
                        Json::n(p.build_volume.z as f64),
                    ]),
                ),
                ("nozzle_diameter_mm", Json::n(round3(p.nozzle_diameter))),
                ("max_nozzle_temp_c", Json::n(p.max_nozzle_temp as f64)),
                ("max_bed_temp_c", Json::n(p.max_bed_temp as f64)),
                ("max_speed_mm_s", Json::n(p.max_speed_mm_s as f64)),
                ("max_accel_mm_s2", Json::n(p.max_accel_mm_s2 as f64)),
                ("gcode_flavor", Json::s(p.gcode_flavor.label())),
                ("bed_shape", Json::s(p.bed_shape.label())),
                ("extruder_type", Json::s(p.extruder_type.label())),
                ("nozzle_type", Json::s(p.nozzle_type.label())),
                ("has_auxiliary_fan", Json::Bool(p.has_auxiliary_fan)),
                (
                    "support_chamber_temp_control",
                    Json::Bool(p.support_chamber_temp_control),
                ),
                ("support_air_filtration", Json::Bool(p.support_air_filtration)),
                ("adaptive_bed_mesh", Json::Bool(p.adaptive_bed_mesh)),
                ("extruder_count", Json::n(p.extruder_count as f64)),
                (
                    "single_extruder_multi_material",
                    Json::Bool(p.single_extruder_multi_material),
                ),
                ("thumbnail_format", Json::s(p.thumbnail_format.label())),
            ])
        })
        .collect();

    Ok(Json::obj(vec![
        ("total_database", Json::n(total_database as f64)),
        ("total_matched", Json::n(total_matched as f64)),
        ("returned", Json::n(items.len() as f64)),
        ("printers", Json::Array(items)),
    ]))
}

fn tool_list_filaments(args: &Json) -> Result<Json, String> {
    let query = args
        .get("query")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let vendor = args
        .get("vendor")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let material = args
        .get("material")
        .and_then(Json::as_str)
        .map(str::to_ascii_lowercase);
    let abrasive_filter = args.get("abrasive").and_then(Json::as_bool);
    let enclosure_filter = args.get("needs_enclosure").and_then(Json::as_bool);
    let limit = args
        .get("limit")
        .and_then(Json::as_usize)
        .unwrap_or(25)
        .clamp(1, 200);

    let all = FilamentProfile::presets();
    let total_database = all.len();
    let filtered: Vec<&FilamentProfile> = all
        .iter()
        .filter(|f| {
            if let Some(ref q) = query {
                let hay = format!("{} {} {}", f.vendor, f.name, f.material).to_ascii_lowercase();
                if !hay.contains(q) {
                    return false;
                }
            }
            if let Some(ref v) = vendor {
                if !f.vendor.to_ascii_lowercase().contains(v) {
                    return false;
                }
            }
            if let Some(ref m) = material {
                if !f.material.to_ascii_lowercase().contains(m) {
                    return false;
                }
            }
            if let Some(ab) = abrasive_filter {
                if f.abrasive != ab {
                    return false;
                }
            }
            if let Some(enc) = enclosure_filter {
                if f.needs_enclosure != enc {
                    return false;
                }
            }
            true
        })
        .collect();

    let total_matched = filtered.len();
    let items: Vec<Json> = filtered
        .into_iter()
        .take(limit)
        .map(|f| {
            Json::obj(vec![
                ("vendor", Json::s(f.vendor.clone())),
                ("name", Json::s(f.name.clone())),
                ("display_name", Json::s(f.display_name())),
                ("material", Json::s(f.material.clone())),
                ("needs_enclosure", Json::Bool(f.needs_enclosure)),
                ("abrasive", Json::Bool(f.abrasive)),
                ("nozzle_temp_c", Json::n(f.nozzle_temp as f64)),
                ("bed_temp_c", Json::n(f.bed_temp as f64)),
                ("flow_ratio", Json::n(round3(f.flow_ratio))),
                (
                    "max_volumetric_speed_mm3_s",
                    Json::n(round3(f.max_volumetric_speed)),
                ),
                ("density_g_cm3", Json::n(round3(f.density_g_cm3))),
                ("fan_percent", Json::n(f.fan_percent as f64)),
                ("min_fan_speed_pct", Json::n(f.min_fan_speed_pct as f64)),
                ("overhang_fan_speed_pct", Json::n(f.overhang_fan_speed_pct as f64)),
                ("aux_part_fan_pct", Json::n(f.aux_part_fan_pct as f64)),
                ("exhaust_fan_pct", Json::n(f.exhaust_fan_pct as f64)),
                ("chamber_temp_c", Json::n(f.chamber_temp as f64)),
                ("softening_temp_c", Json::n(f.softening_temp as f64)),
                ("pressure_advance_enabled", Json::Bool(f.pressure_advance_enabled)),
                ("pressure_advance", Json::n(round3(f.pressure_advance))),
                ("override_retraction", Json::Bool(f.override_retraction)),
                ("cost_per_kg_usd", Json::n(f.cost_per_kg as f64)),
            ])
        })
        .collect();

    Ok(Json::obj(vec![
        ("total_database", Json::n(total_database as f64)),
        ("total_matched", Json::n(total_matched as f64)),
        ("returned", Json::n(items.len() as f64)),
        ("filaments", Json::Array(items)),
    ]))
}

fn tool_list_process_profiles() -> Result<Json, String> {
    let items: Vec<Json> = ProcessProfile::presets()
        .into_iter()
        .map(|p| {
            Json::obj(vec![
                ("name", Json::s(p.name)),
                ("layer_height_mm", Json::n(round3(p.layer_height))),
                (
                    "first_layer_height_mm",
                    Json::n(round3(p.first_layer_height)),
                ),
                ("line_width_mm", Json::n(round3(p.line_width))),
                ("wall_loops", Json::n(p.wall_loops as f64)),
                ("top_shell_layers", Json::n(p.top_shell_layers as f64)),
                ("bottom_shell_layers", Json::n(p.bottom_shell_layers as f64)),
                (
                    "sparse_infill_density_pct",
                    Json::n(round3(p.sparse_infill_density)),
                ),
                (
                    "sparse_infill_pattern",
                    Json::s(p.sparse_infill_pattern.label()),
                ),
                ("outer_wall_speed_mm_s", Json::n(p.outer_wall_speed as f64)),
                ("inner_wall_speed_mm_s", Json::n(p.inner_wall_speed as f64)),
                ("infill_speed_mm_s", Json::n(p.infill_speed as f64)),
                ("travel_speed_mm_s", Json::n(p.travel_speed as f64)),
                ("enable_support", Json::Bool(p.enable_support)),
                ("support_type", Json::s(p.support_type.label())),
                ("adhesion", Json::s(p.adhesion.label())),
            ])
        })
        .collect();

    Ok(Json::obj(vec![
        ("count", Json::n(items.len() as f64)),
        ("profiles", Json::Array(items)),
    ]))
}

fn tool_inspect_mesh(args: &Json) -> Result<Json, String> {
    let (name, mesh, fixed_winding) = load_mesh_or_sample(args)?;
    let printer = resolve_printer(args.get("printer").and_then(Json::as_str))?;
    let overhang_deg = args
        .get("overhang_threshold_deg")
        .and_then(Json::as_f32)
        .unwrap_or(45.0);
    let transform = parse_transform(args);

    let obj = SceneObject {
        id: 1,
        name: name.clone(),
        mesh,
        transform,
        visible: true,
        color: [68, 138, 255],
        filament_slot: 0,
    };

    let bounds = obj.world_bounds();
    let size = bounds.size();
    let report = obj.analyze_safety(printer.build_volume, overhang_deg);

    Ok(Json::obj(vec![
        ("name", Json::s(name)),
        ("printer", Json::s(printer.display_name())),
        ("fixed_inverted_winding", Json::Bool(fixed_winding)),
        ("triangle_count", Json::n(report.triangle_count as f64)),
        (
            "dimensions_mm",
            Json::obj(vec![
                ("x", Json::n(round3(size.x))),
                ("y", Json::n(round3(size.y))),
                ("z", Json::n(round3(size.z))),
            ]),
        ),
        (
            "bounds_min_mm",
            Json::Array(vec![
                Json::n(round3(bounds.min.x)),
                Json::n(round3(bounds.min.y)),
                Json::n(round3(bounds.min.z)),
            ]),
        ),
        (
            "bounds_max_mm",
            Json::Array(vec![
                Json::n(round3(bounds.max.x)),
                Json::n(round3(bounds.max.y)),
                Json::n(round3(bounds.max.z)),
            ]),
        ),
        ("volume_cm3", Json::n(round3(report.volume_cm3))),
        ("surface_area_cm2", Json::n(round3(report.surface_area_cm2))),
        ("is_watertight", Json::Bool(report.is_watertight)),
        (
            "open_boundary_edges",
            Json::n(report.open_boundary_edges as f64),
        ),
        (
            "non_manifold_edges",
            Json::n(report.non_manifold_edges as f64),
        ),
        (
            "degenerate_triangles",
            Json::n(report.degenerate_triangles as f64),
        ),
        (
            "overhang_triangles",
            Json::n(report.overhang_triangles as f64),
        ),
        ("fits_build_plate", Json::Bool(report.fits_build_plate)),
    ]))
}

fn tool_auto_orient_mesh(args: &Json) -> Result<Json, String> {
    let (name, mesh, _) = load_mesh_or_sample(args)?;
    let printer = resolve_printer(args.get("printer").and_then(Json::as_str))?;
    let overhang_deg = args
        .get("overhang_threshold_deg")
        .and_then(Json::as_f32)
        .unwrap_or(45.0);
    let transform = parse_transform(args);

    let mut obj = SceneObject {
        id: 1,
        name: name.clone(),
        mesh,
        transform,
        visible: true,
        color: [68, 138, 255],
        filament_slot: 0,
    };

    let (best_rot, contact_area, overhang_area) =
        obj.auto_orient_and_fit(printer.build_volume, overhang_deg);
    let bounds = obj.world_bounds();
    let size = bounds.size();

    Ok(Json::obj(vec![
        ("name", Json::s(name)),
        ("printer", Json::s(printer.display_name())),
        (
            "recommended_rotation_deg",
            Json::Array(vec![
                Json::n(round3(best_rot.x)),
                Json::n(round3(best_rot.y)),
                Json::n(round3(best_rot.z)),
            ]),
        ),
        (
            "recommended_position_mm",
            Json::Array(vec![
                Json::n(round3(obj.transform.position.x)),
                Json::n(round3(obj.transform.position.y)),
                Json::n(round3(obj.transform.position.z)),
            ]),
        ),
        ("bed_contact_area_mm2", Json::n(round3(contact_area))),
        ("overhang_area_mm2", Json::n(round3(overhang_area))),
        (
            "oriented_dimensions_mm",
            Json::obj(vec![
                ("x", Json::n(round3(size.x))),
                ("y", Json::n(round3(size.y))),
                ("z", Json::n(round3(size.z))),
            ]),
        ),
    ]))
}

fn tool_analyze_supports(args: &Json) -> Result<Json, String> {
    let (name, mesh, _) = load_mesh_or_sample(args)?;
    let mut process = resolve_process(args.get("process").and_then(Json::as_str))?;
    process.enable_support = true;

    if let Some(st) = args.get("support_type").and_then(Json::as_str) {
        process.support_type = parse_support_type(st)?;
    }
    if let Some(deg) = args.get("overhang_threshold_deg").and_then(Json::as_f32) {
        process.overhang_threshold_deg = deg.clamp(5.0, 85.0);
    }
    if let Some(plate_only) = args.get("build_plate_only").and_then(Json::as_bool) {
        process.support_on_build_plate_only = plate_only;
    }

    let obj = SceneObject {
        id: 1,
        name: name.clone(),
        mesh,
        transform: parse_transform(args),
        visible: true,
        color: [16, 185, 129],
        filament_slot: 0,
    };

    let tris = obj.world_triangles();
    let bounds = obj.world_bounds();
    let plan = SupportPlan::build(&tris, &bounds, &process, process.layer_height);

    let max_branch_z = plan
        .branches
        .iter()
        .map(|b| b.top_z)
        .fold(0.0_f32, f32::max);

    Ok(Json::obj(vec![
        ("name", Json::s(name)),
        ("support_type", Json::s(process.support_type.label())),
        (
            "overhang_threshold_deg",
            Json::n(process.overhang_threshold_deg as f64),
        ),
        (
            "build_plate_only",
            Json::Bool(process.support_on_build_plate_only),
        ),
        ("has_overhangs", Json::Bool(plan.has_overhangs)),
        ("grid_cell_size_mm", Json::n(round3(plan.cell_size))),
        ("support_cell_count", Json::n(plan.cells.len() as f64)),
        ("tree_branch_count", Json::n(plan.branches.len() as f64)),
        ("max_branch_top_z_mm", Json::n(round3(max_branch_z))),
    ]))
}

fn tool_slice_model(args: &Json) -> Result<Json, String> {
    let (name, mesh, _) = load_mesh_or_sample(args)?;
    let printer = resolve_printer(args.get("printer").and_then(Json::as_str))?;
    let mut filament = resolve_filament(args.get("filament").and_then(Json::as_str))?;
    let mut process = resolve_process(args.get("process").and_then(Json::as_str))?;

    // Optional overrides
    if let Some(lh) = args.get("layer_height").and_then(Json::as_f32) {
        process.layer_height = lh.clamp(0.04, 0.80);
    }
    if let Some(walls) = args.get("wall_loops").and_then(Json::as_usize) {
        process.wall_loops = walls.clamp(1, 20);
    }
    if let Some(infill) = args.get("infill_density").and_then(Json::as_f32) {
        process.sparse_infill_density = infill.clamp(0.0, 100.0);
    }
    if let Some(pat) = args.get("infill_pattern").and_then(Json::as_str) {
        process.sparse_infill_pattern = parse_infill_pattern(pat)?;
    }
    if let Some(sup) = args.get("enable_support").and_then(Json::as_bool) {
        process.enable_support = sup;
    }
    if let Some(st) = args.get("support_type").and_then(Json::as_str) {
        process.support_type = parse_support_type(st)?;
    }
    if let Some(adh) = args.get("adhesion").and_then(Json::as_str) {
        process.adhesion = parse_adhesion(adh)?;
    }
    if let Some(nt) = args.get("nozzle_temp").and_then(Json::as_f32) {
        filament.nozzle_temp = nt.clamp(150.0, printer.max_nozzle_temp);
        filament.first_layer_nozzle_temp = filament.nozzle_temp;
    }
    if let Some(bt) = args.get("bed_temp").and_then(Json::as_f32) {
        filament.bed_temp = bt.clamp(0.0, printer.max_bed_temp);
        filament.first_layer_bed_temp = filament.bed_temp;
    }

    let mut obj = SceneObject {
        id: 1,
        name,
        mesh,
        transform: parse_transform(args),
        visible: true,
        color: filament.color,
        filament_slot: 0,
    };

    if args
        .get("auto_orient")
        .and_then(Json::as_bool)
        .unwrap_or(false)
    {
        obj.auto_orient_and_fit(printer.build_volume, process.overhang_threshold_deg);
    }

    let objects = [obj];
    let result = slice_plate(&objects, &printer, &filament, &process, &CalibrationHook::None);

    let output_path = args.get("output_gcode_path").and_then(Json::as_str);
    if let Some(out) = output_path {
        let thumbs = render_plate_gcode_thumbnails(&objects, &printer);
        let gcode =
            generate_full_gcode_with_thumbnails(&result, &printer, &filament, &process, &thumbs);
        std::fs::write(out, gcode)
            .map_err(|e| format!("Failed to write G-code to '{out}': {e}"))?;
    }

    Ok(slice_result_to_json(
        &result,
        &printer,
        &filament,
        &process,
        output_path,
    ))
}

fn tool_generate_calibration(args: &Json) -> Result<Json, String> {
    let test_kind = args
        .get("test")
        .and_then(Json::as_str)
        .ok_or_else(|| {
            "Missing required parameter 'test' (temp_tower | flow_chips | pressure_advance | retraction | volumetric_speed).".to_string()
        })?
        .to_ascii_lowercase();

    let printer = resolve_printer(args.get("printer").and_then(Json::as_str))?;
    let filament = resolve_filament(args.get("filament").and_then(Json::as_str))?;
    let mut process = resolve_process(args.get("process").and_then(Json::as_str))?;
    process.enable_support = false;

    let (name, mesh, hook) = match test_kind.as_str() {
        "temp_tower" | "temp" => {
            let start = args
                .get("start")
                .and_then(Json::as_f32)
                .unwrap_or(filament.nozzle_temp + 15.0);
            let end = args
                .get("end")
                .and_then(Json::as_f32)
                .unwrap_or(filament.nozzle_temp - 25.0);
            let step = args
                .get("step")
                .and_then(Json::as_f32)
                .unwrap_or(5.0)
                .max(1.0);
            let bands = (((start - end).abs() / step).floor() as usize + 1).clamp(2, 12);
            (
                format!("TempTower_{start:.0}-{end:.0}C.stl"),
                make_temp_tower(bands),
                CalibrationHook::TempTower {
                    start_temp: start,
                    end_temp: end,
                    step_temp: step,
                    band_height_mm: 8.0,
                },
            )
        }
        "flow_chips" | "flow" => {
            let count = args
                .get("count")
                .and_then(Json::as_usize)
                .unwrap_or(9)
                .clamp(3, 15);
            (
                format!("FlowRate_{count}chips.stl"),
                make_flow_chips(count),
                CalibrationHook::None,
            )
        }
        "pressure_advance" | "pa" => {
            let start = args.get("start").and_then(Json::as_f32).unwrap_or(0.0);
            let end = args.get("end").and_then(Json::as_f32).unwrap_or(0.10);
            let step = args
                .get("step")
                .and_then(Json::as_f32)
                .unwrap_or(0.005)
                .max(0.001);
            (
                "PressureAdvance_Tower.stl".to_string(),
                make_pa_tower(30.0),
                CalibrationHook::PressureAdvance {
                    start_pa: start,
                    end_pa: end,
                    step_pa: step,
                    band_height_mm: 2.0,
                },
            )
        }
        "retraction" => {
            let start = args.get("start").and_then(Json::as_f32).unwrap_or(0.0);
            let end = args.get("end").and_then(Json::as_f32).unwrap_or(2.0);
            let step = args
                .get("step")
                .and_then(Json::as_f32)
                .unwrap_or(0.2)
                .max(0.05);
            (
                "Retraction_Tower.stl".to_string(),
                make_retraction_tower(32.0),
                CalibrationHook::Retraction {
                    start_mm: start,
                    end_mm: end,
                    step_mm: step,
                    band_height_mm: 3.2,
                },
            )
        }
        "volumetric_speed" | "volumetric" => {
            let start = args.get("start").and_then(Json::as_f32).unwrap_or(5.0);
            let end = args.get("end").and_then(Json::as_f32).unwrap_or(25.0);
            (
                "MaxVolumetricSpeed_Test.stl".to_string(),
                make_volumetric_test(30.0),
                CalibrationHook::VolumetricSpeed {
                    start_mm3_s: start,
                    end_mm3_s: end,
                    band_height_mm: 2.0,
                },
            )
        }
        other => {
            return Err(format!(
                "Unknown calibration test '{other}'. Valid: temp_tower, flow_chips, pressure_advance, retraction, volumetric_speed."
            ));
        }
    };

    let obj = SceneObject {
        id: 1,
        name,
        mesh,
        transform: Transform::default(),
        visible: true,
        color: filament.color,
        filament_slot: 0,
    };
    let objects = [obj];
    let result = slice_plate(&objects, &printer, &filament, &process, &hook);

    let output_path = args.get("output_gcode_path").and_then(Json::as_str);
    if let Some(out) = output_path {
        let thumbs = render_plate_gcode_thumbnails(&objects, &printer);
        let gcode =
            generate_full_gcode_with_thumbnails(&result, &printer, &filament, &process, &thumbs);
        std::fs::write(out, gcode)
            .map_err(|e| format!("Failed to write calibration G-code to '{out}': {e}"))?;
    }

    Ok(slice_result_to_json(
        &result,
        &printer,
        &filament,
        &process,
        output_path,
    ))
}

fn tool_calculate_extrusion_physics(args: &Json) -> Result<Json, String> {
    let line_width = args
        .get("line_width_mm")
        .and_then(Json::as_f32)
        .unwrap_or(0.42);
    let layer_height = args
        .get("layer_height_mm")
        .and_then(Json::as_f32)
        .unwrap_or(0.20);
    let speed = args
        .get("speed_mm_s")
        .and_then(Json::as_f32)
        .unwrap_or(150.0);
    let is_bridge = args
        .get("is_bridge")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let filament_diameter = args
        .get("filament_diameter_mm")
        .and_then(Json::as_f32)
        .unwrap_or(1.75);
    let flow_ratio = args
        .get("flow_ratio")
        .and_then(Json::as_f32)
        .unwrap_or(0.98);
    let max_vol = args
        .get("max_volumetric_speed_mm3_s")
        .and_then(Json::as_f32)
        .unwrap_or(21.0);

    let area_bead = flow_mm3_per_mm(line_width, layer_height, is_bridge);
    let spacing = if is_bridge {
        bridge_extrusion_spacing(line_width)
    } else {
        rounded_rectangle_extrusion_spacing(line_width, layer_height)
    };
    let a_fil = PI * (filament_diameter * 0.5).powi(2);
    let e_per_mm = (area_bead / a_fil) * flow_ratio;
    let raw_flow = area_bead * speed;
    let capped_speed = if raw_flow > max_vol && area_bead > 1e-6 {
        max_vol / area_bead
    } else {
        speed
    };

    Ok(Json::obj(vec![
        ("line_width_mm", Json::n(round3(line_width))),
        ("layer_height_mm", Json::n(round3(layer_height))),
        ("is_bridge", Json::Bool(is_bridge)),
        (
            "bead_cross_section_mm2",
            Json::n(((area_bead as f64) * 100_000.0).round() / 100_000.0),
        ),
        ("extrusion_spacing_mm", Json::n(round3(spacing))),
        (
            "filament_e_mm_per_path_mm",
            Json::n(((e_per_mm as f64) * 100_000.0).round() / 100_000.0),
        ),
        ("volumetric_flow_mm3_s", Json::n(round3(raw_flow))),
        ("volumetric_capped", Json::Bool(raw_flow > max_vol)),
        ("effective_speed_mm_s", Json::n(round3(capped_speed))),
    ]))
}

fn find_ferrislicer_binary() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(if cfg!(windows) {
                "ferrislicer.exe"
            } else {
                "ferrislicer"
            });
            if candidate.exists() {
                return candidate;
            }
        }
    }
    PathBuf::from("ferrislicer")
}

fn tool_launch_gui(args: &Json) -> Result<Json, String> {
    let bin = find_ferrislicer_binary();
    let mut cmd = Command::new(&bin);
    let mut cli_args: Vec<String> = Vec::new();

    if let Some(mode) = args.get("mode").and_then(Json::as_str) {
        cli_args.push("--mode".to_string());
        cli_args.push(mode.to_string());
    }
    if let Some(theme) = args.get("theme").and_then(Json::as_str) {
        cli_args.push("--theme".to_string());
        cli_args.push(theme.to_string());
    }
    if let Some(sample) = args.get("sample").and_then(Json::as_str) {
        cli_args.push("--sample".to_string());
        cli_args.push(sample.to_string());
    }
    let screenshot = args.get("screenshot_path").and_then(Json::as_str);
    if let Some(shot) = screenshot {
        cli_args.push("--screenshot".to_string());
        cli_args.push(shot.to_string());
    }
    if let Some(mesh_path) = args.get("mesh_path").and_then(Json::as_str) {
        cli_args.push(mesh_path.to_string());
    }

    cmd.args(&cli_args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    if let Some(shot) = screenshot {
        let out = cmd
            .output()
            .map_err(|e| format!("Failed to run '{}' for screenshot: {e}", bin.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!(
                "FerriSlicer exited with {} while rendering screenshot: {}",
                out.status,
                err.trim()
            ));
        }
        Ok(Json::obj(vec![
            ("status", Json::s("screenshot_saved")),
            ("binary", Json::s(bin.to_string_lossy())),
            ("screenshot_path", Json::s(shot)),
        ]))
    } else {
        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to launch '{}': {e}", bin.display()))?;
        Ok(Json::obj(vec![
            ("status", Json::s("launched")),
            ("pid", Json::n(child.id() as f64)),
            ("binary", Json::s(bin.to_string_lossy())),
            (
                "args",
                Json::Array(cli_args.into_iter().map(Json::Str).collect()),
            ),
        ]))
    }
}

// ============================================================================
// MCP Tool Schemas & Dispatch
// ============================================================================

fn prop(ty: &str, desc: &str) -> Json {
    Json::obj(vec![("type", Json::s(ty)), ("description", Json::s(desc))])
}

fn prop_enum(ty: &str, desc: &str, values: &[&str]) -> Json {
    Json::obj(vec![
        ("type", Json::s(ty)),
        ("description", Json::s(desc)),
        (
            "enum",
            Json::Array(values.iter().map(|v| Json::s(*v)).collect()),
        ),
    ])
}

fn tool_def(name: &str, description: &str, properties: Vec<(&str, Json)>, required: &[&str]) -> Json {
    Json::obj(vec![
        ("name", Json::s(name)),
        ("description", Json::s(description)),
        (
            "inputSchema",
            Json::obj(vec![
                ("type", Json::s("object")),
                ("properties", Json::obj(properties)),
                (
                    "required",
                    Json::Array(required.iter().map(|r| Json::s(*r)).collect()),
                ),
            ]),
        ),
    ])
}

fn list_tools_payload() -> Json {
    let tools = vec![
        tool_def(
            "list_printers",
            "Search and filter FerriSlicer's built-in database of 114 3D printers by name, vendor, kinematics, G-code flavor, or enclosure.",
            vec![
                ("query", prop("string", "Substring filter on vendor + model name (e.g. 'Bambu', 'Voron', 'Prusa').")),
                ("vendor", prop("string", "Filter by printer manufacturer.")),
                ("kinematics", prop_enum("string", "Filter by mechanical kinematics.", &["CoreXY", "BedSlinger", "CoreXZ", "IDEX", "Delta"])),
                ("gcode_flavor", prop_enum("string", "Filter by firmware dialect.", &["Klipper", "Marlin", "Bambu"])),
                ("enclosed", prop("boolean", "Filter by enclosed chamber support.")),
                ("limit", prop("integer", "Maximum results to return (default 25, max 200).")),
            ],
            &[],
        ),
        tool_def(
            "list_filaments",
            "Search and filter FerriSlicer's built-in database of 155 filament profiles by name, vendor, material type, abrasiveness, or enclosure requirement.",
            vec![
                ("query", prop("string", "Substring filter on vendor, name, or material (e.g. 'PLA', 'PETG', 'Bambu', 'TPU').")),
                ("vendor", prop("string", "Filter by filament brand.")),
                ("material", prop("string", "Filter by polymer family (e.g. PLA, PETG, ABS, ASA, TPU, PA).")),
                ("abrasive", prop("boolean", "Filter for abrasive/fiber-filled filaments.")),
                ("needs_enclosure", prop("boolean", "Filter for materials requiring an enclosed chamber.")),
                ("limit", prop("integer", "Maximum results to return (default 25, max 200).")),
            ],
            &[],
        ),
        tool_def(
            "list_process_profiles",
            "List all built-in slicing process presets (0.08mm Extra Fine through 0.28mm Extra Draft) with layer height, walls, infill, speed, and support defaults.",
            vec![],
            &[],
        ),
        tool_def(
            "inspect_mesh",
            "Load a 3D mesh (.stl, .obj, .3mf) or built-in sample and run FerriSlicer's geometry and printability safety analysis (bounds, volume, surface area, watertightness, non-manifold edges, overhangs, build-plate fit).",
            vec![
                ("mesh_path", prop("string", "Absolute or relative path to an .stl, .obj, or .3mf file.")),
                ("sample", prop_enum("string", "Built-in procedural model to inspect instead of mesh_path.", &["boat", "cube", "bracket", "cylinder", "temp", "flow", "retraction", "pa", "volumetric", "overhang"])),
                ("printer", prop("string", "Printer preset name to check build-plate fit against (default: first preset).")),
                ("overhang_threshold_deg", prop("number", "Overhang threshold angle in degrees (default 45).")),
                ("scale", prop("number", "Uniform scale factor (default 1.0).")),
                ("rotation_deg", prop("array", "Optional [rx, ry, rz] rotation in degrees.")),
            ],
            &[],
        ),
        tool_def(
            "auto_orient_mesh",
            "Run FerriSlicer's Smart Auto-Orient heuristic to find the optimal face-down print orientation maximizing bed contact and stability while minimizing overhangs.",
            vec![
                ("mesh_path", prop("string", "Path to an .stl, .obj, or .3mf file.")),
                ("sample", prop_enum("string", "Built-in sample name.", &["boat", "cube", "bracket", "cylinder", "temp", "flow", "retraction", "pa", "volumetric", "overhang"])),
                ("printer", prop("string", "Printer preset name for build-plate bounds.")),
                ("overhang_threshold_deg", prop("number", "Overhang angle threshold in degrees (default 45).")),
                ("rotation_deg", prop("array", "Initial [rx, ry, rz] rotation in degrees before auto-orient.")),
            ],
            &[],
        ),
        tool_def(
            "analyze_supports",
            "Compute a Normal, Tree (Auto), or Tree (Organic) support plan for a mesh or sample and report overhang detection, grid cells, and tree branch statistics.",
            vec![
                ("mesh_path", prop("string", "Path to an .stl, .obj, or .3mf file.")),
                ("sample", prop_enum("string", "Built-in sample name.", &["boat", "cube", "bracket", "cylinder", "temp", "flow", "retraction", "pa", "volumetric", "overhang"])),
                ("process", prop("string", "Process preset name (default: '0.20mm Standard').")),
                ("support_type", prop_enum("string", "Support generation style.", &["tree_auto", "tree_organic", "normal_auto"])),
                ("overhang_threshold_deg", prop("number", "Overhang angle threshold in degrees.")),
                ("build_plate_only", prop("boolean", "Restrict support bases to the build plate.")),
            ],
            &[],
        ),
        tool_def(
            "slice_model",
            "Slice a 3D model (.stl/.obj/.3mf) or built-in sample in parallel using FerriSlicer's rayon slicing engine. Returns print time, filament usage, cost, peak flow/speed, per-feature breakdown, warnings, and optionally writes complete G-code with embedded PNG thumbnails.",
            vec![
                ("mesh_path", prop("string", "Path to an .stl, .obj, or .3mf file.")),
                ("sample", prop_enum("string", "Built-in sample name.", &["boat", "cube", "bracket", "cylinder", "temp", "flow", "retraction", "pa", "volumetric", "overhang"])),
                ("printer", prop("string", "Printer preset query (e.g. 'Bambu Lab X1C', 'Prusa MK4').")),
                ("filament", prop("string", "Filament preset query (e.g. 'Generic PLA', 'Bambu Lab PETG').")),
                ("process", prop("string", "Process preset name (e.g. '0.20mm Standard', '0.12mm Fine', '0.20mm Strength').")),
                ("layer_height", prop("number", "Override layer height in mm (0.04..0.80).")),
                ("wall_loops", prop("integer", "Override perimeter wall loop count.")),
                ("infill_density", prop("number", "Override sparse infill percentage (0..100).")),
                ("infill_pattern", prop_enum("string", "Override sparse infill pattern.", &["gyroid", "grid", "rectilinear", "honeycomb", "triangles", "lines", "cubic"])),
                ("enable_support", prop("boolean", "Enable or disable support generation.")),
                ("support_type", prop_enum("string", "Support style.", &["tree_auto", "tree_organic", "normal_auto"])),
                ("adhesion", prop_enum("string", "Bed adhesion type.", &["none", "skirt", "brim", "brim_inner_outer", "raft"])),
                ("nozzle_temp", prop("number", "Override nozzle temperature in Celsius.")),
                ("bed_temp", prop("number", "Override bed temperature in Celsius.")),
                ("scale", prop("number", "Uniform scale factor.")),
                ("rotation_deg", prop("array", "Optional [rx, ry, rz] rotation in degrees.")),
                ("auto_orient", prop("boolean", "Run Smart Auto-Orient before slicing.")),
                ("output_gcode_path", prop("string", "Optional file path to export complete G-code with embedded thumbnails.")),
            ],
            &[],
        ),
        tool_def(
            "generate_calibration",
            "Generate and slice one of FerriSlicer's 5 built-in calibration tests (Temperature Tower, Flow Chips, Pressure Advance, Retraction, or Max Volumetric Speed) with per-band G-code hooks and optional G-code export.",
            vec![
                ("test", prop_enum("string", "Calibration test to generate.", &["temp_tower", "flow_chips", "pressure_advance", "retraction", "volumetric_speed"])),
                ("printer", prop("string", "Printer preset query.")),
                ("filament", prop("string", "Filament preset query.")),
                ("process", prop("string", "Process preset query.")),
                ("start", prop("number", "Starting parameter value (e.g. 230 for temp_tower, 0.0 for PA/retraction, 5.0 for volumetric).")),
                ("end", prop("number", "Ending parameter value.")),
                ("step", prop("number", "Step increment per band.")),
                ("count", prop("integer", "Number of chips for flow_chips (default 9).")),
                ("output_gcode_path", prop("string", "Optional file path to write ready-to-print calibration G-code.")),
            ],
            &["test"],
        ),
        tool_def(
            "calculate_extrusion_physics",
            "Calculate exact OrcaSlicer-verified extrusion physics: rounded-rectangle bead cross-section (mm^2), center-to-center spacing, filament E per mm, volumetric flow rate (mm^3/s), and volumetric speed capping.",
            vec![
                ("line_width_mm", prop("number", "Extrusion line width in mm (default 0.42).")),
                ("layer_height_mm", prop("number", "Layer height in mm (default 0.20).")),
                ("speed_mm_s", prop("number", "Target print speed in mm/s (default 150).")),
                ("is_bridge", prop("boolean", "Use circular bridge cross-section & spacing formula (default false).")),
                ("filament_diameter_mm", prop("number", "Filament diameter in mm (default 1.75).")),
                ("flow_ratio", prop("number", "Material flow ratio multiplier (default 0.98).")),
                ("max_volumetric_speed_mm3_s", prop("number", "Maximum volumetric flow cap in mm^3/s (default 21.0).")),
            ],
            &[],
        ),
        tool_def(
            "launch_gui",
            "Launch the FerriSlicer desktop application (non-blocking) or capture an off-focus PNG screenshot (synchronous when screenshot_path is provided).",
            vec![
                ("mesh_path", prop("string", "Optional mesh file (.stl/.obj/.3mf) to open.")),
                ("sample", prop_enum("string", "Optional starter sample to load.", &["boat", "cube", "bracket", "temp", "retraction", "flow", "overhang"])),
                ("mode", prop_enum("string", "Initial workspace mode.", &["start", "prepare", "preview", "calibration", "device"])),
                ("theme", prop_enum("string", "Initial UI theme.", &["dark", "light"])),
                ("screenshot_path", prop("string", "Optional PNG output path; renders and saves a screenshot then exits.")),
            ],
            &[],
        ),
    ];

    Json::obj(vec![("tools", Json::Array(tools))])
}

fn dispatch_tool(name: &str, args: &Json) -> Result<Json, String> {
    match name {
        "list_printers" => tool_list_printers(args),
        "list_filaments" => tool_list_filaments(args),
        "list_process_profiles" => tool_list_process_profiles(),
        "inspect_mesh" => tool_inspect_mesh(args),
        "auto_orient_mesh" => tool_auto_orient_mesh(args),
        "analyze_supports" => tool_analyze_supports(args),
        "slice_model" => tool_slice_model(args),
        "generate_calibration" => tool_generate_calibration(args),
        "calculate_extrusion_physics" => tool_calculate_extrusion_physics(args),
        "launch_gui" => tool_launch_gui(args),
        other => Err(format!("Unknown tool '{other}'")),
    }
}

fn make_rpc_ok(id: Json, result: Json) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::s("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn make_rpc_err(id: Json, code: i32, message: impl Into<String>) -> Json {
    Json::obj(vec![
        ("jsonrpc", Json::s("2.0")),
        ("id", id),
        (
            "error",
            Json::obj(vec![
                ("code", Json::n(code as f64)),
                ("message", Json::s(message)),
            ]),
        ),
    ])
}

fn handle_request(req: &Json) -> Option<Json> {
    let method = req.get("method").and_then(Json::as_str);
    let id = req.get("id").cloned();

    // JSON-RPC notifications omit `id` and expect no response.
    let Some(method) = method else {
        return id.map(|req_id| make_rpc_err(req_id, -32600, "Missing 'method' field"));
    };

    let req_id = id?;
    let params = req
        .get("params")
        .cloned()
        .unwrap_or_else(|| Json::Object(Vec::new()));

    let response = match method {
        "initialize" => {
            let requested_version = params
                .get("protocolVersion")
                .and_then(Json::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            make_rpc_ok(
                req_id,
                Json::obj(vec![
                    ("protocolVersion", Json::s(requested_version)),
                    (
                        "capabilities",
                        Json::obj(vec![("tools", Json::Object(Vec::new()))]),
                    ),
                    (
                        "serverInfo",
                        Json::obj(vec![
                            ("name", Json::s(SERVER_NAME)),
                            ("version", Json::s(SERVER_VERSION)),
                        ]),
                    ),
                    (
                        "instructions",
                        Json::s("FerriSlicer MCP server for 3D mesh inspection, auto-orientation, support analysis, parallel slicing, calibration generation, and GUI/screenshot launching."),
                    ),
                ]),
            )
        }
        "ping" => make_rpc_ok(req_id, Json::Object(Vec::new())),
        "tools/list" => make_rpc_ok(req_id, list_tools_payload()),
        "resources/list" => make_rpc_ok(req_id, Json::obj(vec![("resources", Json::Array(vec![]))])),
        "prompts/list" => make_rpc_ok(req_id, Json::obj(vec![("prompts", Json::Array(vec![]))])),
        "tools/call" => {
            let Some(tool_name) = params.get("name").and_then(Json::as_str) else {
                return Some(make_rpc_err(req_id, -32602, "Missing 'name' in tools/call"));
            };
            let tool_args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| Json::Object(Vec::new()));
            match dispatch_tool(tool_name, &tool_args) {
                Ok(data) => make_rpc_ok(
                    req_id,
                    Json::obj(vec![
                        (
                            "content",
                            Json::Array(vec![Json::obj(vec![
                                ("type", Json::s("text")),
                                ("text", Json::s(data.to_pretty_string())),
                            ])]),
                        ),
                        ("isError", Json::Bool(false)),
                    ]),
                ),
                Err(msg) => make_rpc_ok(
                    req_id,
                    Json::obj(vec![
                        (
                            "content",
                            Json::Array(vec![Json::obj(vec![
                                ("type", Json::s("text")),
                                ("text", Json::s(msg)),
                            ])]),
                        ),
                        ("isError", Json::Bool(true)),
                    ]),
                ),
            }
        }
        other => make_rpc_err(req_id, -32601, format!("Method not found: '{other}'")),
    };

    Some(response)
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = match JsonParser::parse(trimmed) {
            Ok(req) => handle_request(&req),
            Err(err) => Some(make_rpc_err(
                Json::Null,
                -32700,
                format!("JSON parse error: {err}"),
            )),
        };
        if let Some(resp) = reply {
            let _ = writeln!(out, "{}", resp.to_compact_string());
            let _ = out.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_and_escapes() {
        let src = r#"{"id":1,"method":"initialize","params":{"note":"line1\n\"quoted\"\u0041","arr":[true,false,null,3.5]}}"#;
        let parsed = JsonParser::parse(src).expect("valid JSON");
        assert_eq!(parsed.get("id").and_then(Json::as_usize), Some(1));
        assert_eq!(
            parsed
                .get("params")
                .and_then(|p| p.get("note"))
                .and_then(Json::as_str),
            Some("line1\n\"quoted\"A")
        );
        let serialized = parsed.to_compact_string();
        let reparsed = JsonParser::parse(&serialized).expect("reparsed JSON");
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn mcp_initialize_and_tools_list() {
        let init_req = JsonParser::parse(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
        )
        .unwrap();
        let init_resp = handle_request(&init_req).expect("initialize response");
        assert_eq!(
            init_resp
                .get("result")
                .and_then(|r| r.get("serverInfo"))
                .and_then(|s| s.get("name"))
                .and_then(Json::as_str),
            Some("ferrislicer-mcp")
        );

        let list_req =
            JsonParser::parse(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        let list_resp = handle_request(&list_req).expect("tools/list response");
        let tools = list_resp
            .get("result")
            .and_then(|r| r.get("tools"))
            .and_then(Json::as_array)
            .expect("tools array");
        assert_eq!(tools.len(), 10);
    }

    #[test]
    fn mcp_core_tools_execute_cleanly() {
        let printers = tool_list_printers(&Json::obj(vec![("query", Json::s("Bambu"))])).unwrap();
        assert!(printers.get("total_matched").and_then(Json::as_usize).unwrap() > 0);

        let inspected = tool_inspect_mesh(&Json::obj(vec![("sample", Json::s("cube"))])).unwrap();
        assert_eq!(
            inspected.get("is_watertight").and_then(Json::as_bool),
            Some(true)
        );

        let oriented = tool_auto_orient_mesh(&Json::obj(vec![
            ("sample", Json::s("boat")),
            ("rotation_deg", Json::Array(vec![Json::n(180.0), Json::n(0.0), Json::n(0.0)])),
        ]))
        .unwrap();
        assert!(oriented
            .get("bed_contact_area_mm2")
            .and_then(Json::as_f64)
            .unwrap()
            > 0.0);

        let supports = tool_analyze_supports(&Json::obj(vec![
            ("sample", Json::s("overhang")),
            ("support_type", Json::s("tree_organic")),
        ]))
        .unwrap();
        assert_eq!(
            supports.get("has_overhangs").and_then(Json::as_bool),
            Some(true)
        );

        let sliced = tool_slice_model(&Json::obj(vec![
            ("sample", Json::s("cube")),
            ("printer", Json::s("Bambu Lab X1")),
            ("filament", Json::s("Generic PLA")),
            ("layer_height", Json::n(0.20)),
        ]))
        .unwrap();
        assert!(sliced.get("layers").and_then(Json::as_usize).unwrap() >= 90);

        let cal = tool_generate_calibration(&Json::obj(vec![
            ("test", Json::s("temp_tower")),
            ("start", Json::n(225.0)),
            ("end", Json::n(195.0)),
            ("step", Json::n(10.0)),
        ]))
        .unwrap();
        assert!(cal.get("layers").and_then(Json::as_usize).unwrap() > 50);

        let phys = tool_calculate_extrusion_physics(&Json::obj(vec![
            ("line_width_mm", Json::n(0.42)),
            ("layer_height_mm", Json::n(0.20)),
            ("speed_mm_s", Json::n(150.0)),
        ]))
        .unwrap();
        assert!(
            phys.get("volumetric_flow_mm3_s")
                .and_then(Json::as_f64)
                .unwrap()
                > 10.0
        );
    }
}
