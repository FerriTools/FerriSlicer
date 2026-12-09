use egui::{Color32, Context, CornerRadius, Margin, Stroke, Style, Visuals};

/// Application UI shell theme (inspired by SolidCraft / ArtCraft design token architecture).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiTheme {
    SolidDark,
    ForgeDark,
    SolidLight,
}

impl UiTheme {
    pub fn label(self) -> &'static str {
        match self {
            Self::SolidDark => "Solid Dark",
            Self::ForgeDark => "Forge Dark (Orange)",
            Self::SolidLight => "Solid Light",
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::SolidDark | Self::ForgeDark)
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::SolidDark | Self::ForgeDark => Self::SolidLight,
            Self::SolidLight => Self::SolidDark,
        }
    }
}

/// Decoupled 3D viewport visual profile (matching SolidCraft's UI vs. Viewport decoupling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportTheme {
    FollowUi,
    StudioDark,
    DraftingLight,
    BlueprintSlate,
}

#[allow(dead_code)]
impl ViewportTheme {
    pub const ALL: [Self; 4] = [
        Self::FollowUi,
        Self::StudioDark,
        Self::DraftingLight,
        Self::BlueprintSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::FollowUi => "Follow UI",
            Self::StudioDark => "Studio Dark",
            Self::DraftingLight => "Drafting Light",
            Self::BlueprintSlate => "Blueprint",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::FollowUi => Self::StudioDark,
            Self::StudioDark => Self::DraftingLight,
            Self::DraftingLight => Self::BlueprintSlate,
            Self::BlueprintSlate => Self::FollowUi,
        }
    }
}

/// Complete design token contract for UI surfaces, borders, text, accents, and viewport colors.
#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    // Shell surfaces (deep charcoal/slate hierarchy — avoids pure #000)
    pub bg_app: Color32,
    pub bg_panel: Color32,
    pub bg_header: Color32,
    pub bg_card: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,

    // Typography
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // Semantic accents
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,

    // Viewport palette (decoupled)
    pub vp_bg_top: Color32,
    pub vp_bg_bottom: Color32,
    pub vp_plate_fill: Color32,
    pub vp_plate_border: Color32,
    pub vp_grid_minor: Color32,
    pub vp_grid_major: Color32,
    pub vp_hud_bg: Color32,
    pub vp_hud_text: Color32,
    pub vp_hud_muted: Color32,
}

impl ThemeTokens {
    pub fn build(ui: UiTheme, vp: ViewportTheme) -> Self {
        let mut t = match ui {
            UiTheme::SolidDark => Self {
                bg_app: Color32::from_rgb(20, 22, 27),
                bg_panel: Color32::from_rgb(26, 29, 36),
                bg_header: Color32::from_rgb(31, 35, 43),
                bg_card: Color32::from_rgb(35, 40, 50),
                bg_input: Color32::from_rgb(22, 25, 31),
                bg_hover: Color32::from_rgb(44, 50, 62),
                bg_active: Color32::from_rgb(52, 60, 75),
                border_subtle: Color32::from_rgb(46, 52, 64),
                border_strong: Color32::from_rgb(66, 74, 90),
                text_primary: Color32::from_rgb(232, 236, 244),
                text_secondary: Color32::from_rgb(176, 184, 200),
                text_muted: Color32::from_rgb(118, 127, 145),
                accent: Color32::from_rgb(68, 138, 255),
                accent_soft: Color32::from_rgba_unmultiplied(68, 138, 255, 36),
                accent_text: Color32::from_rgb(248, 250, 255),
                success: Color32::from_rgb(46, 204, 113),
                warning: Color32::from_rgb(245, 166, 35),
                danger: Color32::from_rgb(239, 83, 80),
                vp_bg_top: Color32::from_rgb(22, 25, 32),
                vp_bg_bottom: Color32::from_rgb(15, 17, 22),
                vp_plate_fill: Color32::from_rgb(30, 34, 43),
                vp_plate_border: Color32::from_rgb(82, 94, 116),
                vp_grid_minor: Color32::from_rgba_unmultiplied(120, 134, 160, 26),
                vp_grid_major: Color32::from_rgba_unmultiplied(145, 162, 194, 62),
                vp_hud_bg: Color32::from_rgba_unmultiplied(24, 27, 34, 226),
                vp_hud_text: Color32::from_rgb(232, 236, 244),
                vp_hud_muted: Color32::from_rgb(142, 152, 172),
            },
            UiTheme::ForgeDark => Self {
                bg_app: Color32::from_rgb(20, 18, 17),
                bg_panel: Color32::from_rgb(27, 24, 22),
                bg_header: Color32::from_rgb(33, 29, 27),
                bg_card: Color32::from_rgb(40, 35, 32),
                bg_input: Color32::from_rgb(22, 20, 18),
                bg_hover: Color32::from_rgb(52, 44, 39),
                bg_active: Color32::from_rgb(66, 52, 43),
                border_subtle: Color32::from_rgb(54, 46, 42),
                border_strong: Color32::from_rgb(80, 66, 58),
                text_primary: Color32::from_rgb(244, 238, 234),
                text_secondary: Color32::from_rgb(196, 184, 176),
                text_muted: Color32::from_rgb(138, 126, 118),
                accent: Color32::from_rgb(232, 106, 51), // #e86a33
                accent_soft: Color32::from_rgba_unmultiplied(232, 106, 51, 42),
                accent_text: Color32::from_rgb(255, 250, 247),
                success: Color32::from_rgb(46, 204, 113),
                warning: Color32::from_rgb(245, 166, 35),
                danger: Color32::from_rgb(239, 83, 80),
                vp_bg_top: Color32::from_rgb(26, 22, 20),
                vp_bg_bottom: Color32::from_rgb(16, 14, 13),
                vp_plate_fill: Color32::from_rgb(34, 29, 27),
                vp_plate_border: Color32::from_rgb(112, 84, 68),
                vp_grid_minor: Color32::from_rgba_unmultiplied(166, 134, 116, 26),
                vp_grid_major: Color32::from_rgba_unmultiplied(204, 152, 124, 62),
                vp_hud_bg: Color32::from_rgba_unmultiplied(26, 22, 20, 228),
                vp_hud_text: Color32::from_rgb(244, 238, 234),
                vp_hud_muted: Color32::from_rgb(164, 148, 138),
            },
            UiTheme::SolidLight => Self {
                bg_app: Color32::from_rgb(236, 239, 244),
                bg_panel: Color32::from_rgb(245, 247, 250),
                bg_header: Color32::from_rgb(238, 241, 246),
                bg_card: Color32::from_rgb(255, 255, 255),
                bg_input: Color32::from_rgb(255, 255, 255),
                bg_hover: Color32::from_rgb(226, 232, 240),
                bg_active: Color32::from_rgb(212, 222, 236),
                border_subtle: Color32::from_rgb(212, 218, 228),
                border_strong: Color32::from_rgb(176, 186, 202),
                text_primary: Color32::from_rgb(24, 30, 42),
                text_secondary: Color32::from_rgb(68, 78, 96),
                text_muted: Color32::from_rgb(112, 122, 140),
                accent: Color32::from_rgb(37, 99, 235),
                accent_soft: Color32::from_rgba_unmultiplied(37, 99, 235, 28),
                accent_text: Color32::from_rgb(255, 255, 255),
                success: Color32::from_rgb(22, 163, 74),
                warning: Color32::from_rgb(217, 119, 6),
                danger: Color32::from_rgb(220, 38, 38),
                vp_bg_top: Color32::from_rgb(234, 239, 246),
                vp_bg_bottom: Color32::from_rgb(214, 222, 234),
                vp_plate_fill: Color32::from_rgb(247, 249, 252),
                vp_plate_border: Color32::from_rgb(138, 152, 174),
                vp_grid_minor: Color32::from_rgba_unmultiplied(110, 125, 150, 36),
                vp_grid_major: Color32::from_rgba_unmultiplied(84, 100, 128, 78),
                vp_hud_bg: Color32::from_rgba_unmultiplied(248, 250, 252, 232),
                vp_hud_text: Color32::from_rgb(24, 30, 42),
                vp_hud_muted: Color32::from_rgb(96, 108, 128),
            },
        };

        // Apply decoupled viewport overrides if selected.
        let resolved_vp = match vp {
            ViewportTheme::FollowUi => match ui {
                UiTheme::SolidDark | UiTheme::ForgeDark => ViewportTheme::FollowUi,
                UiTheme::SolidLight => ViewportTheme::DraftingLight,
            },
            other => other,
        };

        match resolved_vp {
            ViewportTheme::FollowUi => {}
            ViewportTheme::StudioDark => {
                t.vp_bg_top = Color32::from_rgb(24, 27, 35);
                t.vp_bg_bottom = Color32::from_rgb(15, 17, 23);
                t.vp_plate_fill = Color32::from_rgb(31, 35, 45);
                t.vp_plate_border = Color32::from_rgb(86, 98, 122);
                t.vp_grid_minor = Color32::from_rgba_unmultiplied(128, 142, 170, 26);
                t.vp_grid_major = Color32::from_rgba_unmultiplied(154, 172, 204, 62);
                t.vp_hud_bg = Color32::from_rgba_unmultiplied(24, 27, 34, 228);
                t.vp_hud_text = Color32::from_rgb(232, 236, 244);
                t.vp_hud_muted = Color32::from_rgb(142, 152, 172);
            }
            ViewportTheme::DraftingLight => {
                t.vp_bg_top = Color32::from_rgb(236, 240, 247);
                t.vp_bg_bottom = Color32::from_rgb(214, 222, 234);
                t.vp_plate_fill = Color32::from_rgb(247, 249, 252);
                t.vp_plate_border = Color32::from_rgb(138, 152, 174);
                t.vp_grid_minor = Color32::from_rgba_unmultiplied(110, 125, 150, 38);
                t.vp_grid_major = Color32::from_rgba_unmultiplied(84, 100, 128, 82);
                t.vp_hud_bg = Color32::from_rgba_unmultiplied(248, 250, 252, 232);
                t.vp_hud_text = Color32::from_rgb(24, 30, 42);
                t.vp_hud_muted = Color32::from_rgb(96, 108, 128);
            }
            ViewportTheme::BlueprintSlate => {
                t.vp_bg_top = Color32::from_rgb(19, 34, 58);
                t.vp_bg_bottom = Color32::from_rgb(13, 24, 42);
                t.vp_plate_fill = Color32::from_rgb(24, 44, 74);
                t.vp_plate_border = Color32::from_rgb(96, 156, 236);
                t.vp_grid_minor = Color32::from_rgba_unmultiplied(110, 172, 248, 32);
                t.vp_grid_major = Color32::from_rgba_unmultiplied(140, 196, 255, 82);
                t.vp_hud_bg = Color32::from_rgba_unmultiplied(16, 29, 50, 232);
                t.vp_hud_text = Color32::from_rgb(226, 238, 255);
                t.vp_hud_muted = Color32::from_rgb(142, 174, 214);
            }
        }
        t
    }

    pub fn apply_to_egui(&self, ctx: &Context, ui_theme: UiTheme) {
        let mut visuals = if ui_theme.is_dark() {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = self.bg_panel;
        visuals.window_fill = self.bg_panel;
        visuals.extreme_bg_color = self.bg_input;
        visuals.faint_bg_color = self.bg_card;
        visuals.code_bg_color = self.bg_input;
        visuals.window_stroke = Stroke::new(1.0_f32, self.border_strong);
        visuals.window_corner_radius = CornerRadius::same(6);
        visuals.menu_corner_radius = CornerRadius::same(6);

        visuals.selection.bg_fill = self.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent_text);

        visuals.widgets.noninteractive.bg_fill = self.bg_panel;
        visuals.widgets.noninteractive.weak_bg_fill = self.bg_card;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);

        visuals.widgets.inactive.bg_fill = self.border_subtle;
        visuals.widgets.inactive.weak_bg_fill = self.bg_card;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border_subtle);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(4);

        visuals.widgets.hovered.bg_fill = self.bg_hover;
        visuals.widgets.hovered.weak_bg_fill = self.bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(4);

        visuals.widgets.active.bg_fill = self.bg_active;
        visuals.widgets.active.weak_bg_fill = self.bg_active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(4);

        visuals.widgets.open.bg_fill = self.bg_hover;
        visuals.widgets.open.weak_bg_fill = self.bg_hover;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.open.corner_radius = CornerRadius::same(4);

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        style.text_styles = [
            (
                egui::TextStyle::Small,
                egui::FontId::proportional(11.5),
            ),
            (
                egui::TextStyle::Body,
                egui::FontId::proportional(13.5),
            ),
            (
                egui::TextStyle::Button,
                egui::FontId::proportional(13.0),
            ),
            (
                egui::TextStyle::Monospace,
                egui::FontId::monospace(12.5),
            ),
            (
                egui::TextStyle::Heading,
                egui::FontId::proportional(19.0),
            ),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(6.0, 5.5);
        style.spacing.button_padding = egui::vec2(8.0, 4.5);
        style.spacing.window_margin = Margin::same(10);
        style.spacing.indent = 14.0;
        style.spacing.slider_width = 110.0;
        style.spacing.combo_width = 145.0;
        ctx.set_style(style);
    }
}
