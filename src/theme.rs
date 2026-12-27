use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Monochrome,
    Emerald,
    Catppuccin,
    TokyoNight,
    Nord,
    Gruvbox,
}

impl ThemeId {
    pub const ALL: [ThemeId; 6] = [
        ThemeId::Monochrome,
        ThemeId::Emerald,
        ThemeId::Catppuccin,
        ThemeId::TokyoNight,
        ThemeId::Nord,
        ThemeId::Gruvbox,
    ];

    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "monochrome" | "mono" => Self::Monochrome,
            "catppuccin" | "mocha" => Self::Catppuccin,
            "tokyo" | "tokyonight" | "tokyo_night" => Self::TokyoNight,
            "nord" => Self::Nord,
            "gruvbox" => Self::Gruvbox,
            _ => Self::Emerald,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Monochrome => "monochrome",
            Self::Emerald => "emerald",
            Self::Catppuccin => "catppuccin",
            Self::TokyoNight => "tokyo",
            Self::Nord => "nord",
            Self::Gruvbox => "gruvbox",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Monochrome => "Monochrome",
            Self::Emerald => "Emerald",
            Self::Catppuccin => "Catppuccin",
            Self::TokyoNight => "Tokyo Night",
            Self::Nord => "Nord",
            Self::Gruvbox => "Gruvbox",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Monochrome => Palette {
                bg_canvas: hex(0x0b0b0c),
                bg_card: hex(0x141416),
                bg_elevated: hex(0x1e1e21),
                bg_hover: hex(0x27272b),
                bg_selected: hex(0x242428),
                border: hex(0x26262a),
                border_strong: hex(0x3a3a40),
                text_primary: hex(0xf2f2f4),
                text_secondary: hex(0x9e9ea6),
                text_muted: hex(0x6b6b73),
                accent: hex(0xededf0),
                accent_hover: hex(0xffffff),
                accent_ink: hex(0x0c0c0e),
                accent_soft: hex(0x242428),
                accent_border: hex(0x52525a),
                positive: hex(0xdcdce0),
                warning: hex(0x9e9ea6),
                warning_soft: hex(0x222226),
                danger: hex(0xd46a6e),
                danger_soft: hex(0x291819),
                danger_hover: hex(0x361f21),
                danger_border: hex(0x5c2e31),
                danger_text: hex(0xf0a3a6),
            },
            Self::Emerald => Palette {
                bg_canvas: hex(0x0e1013),
                bg_card: hex(0x16191f),
                bg_elevated: hex(0x1e222a),
                bg_hover: hex(0x252a34),
                bg_selected: hex(0x222934),
                border: hex(0x232831),
                border_strong: hex(0x323946),
                text_primary: hex(0xf0f2f6),
                text_secondary: hex(0x9aa2b1),
                text_muted: hex(0x666f7f),
                accent: hex(0x34c274),
                accent_hover: hex(0x41d182),
                accent_ink: hex(0x081a10),
                accent_soft: hex(0x14281e),
                accent_border: hex(0x245c3f),
                positive: hex(0x34c274),
                warning: hex(0xe0a23b),
                warning_soft: hex(0x2a2214),
                danger: hex(0xe2555a),
                danger_soft: hex(0x2a1719),
                danger_hover: hex(0x381e21),
                danger_border: hex(0x632b2f),
                danger_text: hex(0xf59b9e),
            },
            Self::Catppuccin => Palette {
                bg_canvas: hex(0x11111b),
                bg_card: hex(0x181825),
                bg_elevated: hex(0x232334),
                bg_hover: hex(0x2b2b40),
                bg_selected: hex(0x282a3e),
                border: hex(0x2a2b3d),
                border_strong: hex(0x3d3f58),
                text_primary: hex(0xcdd6f4),
                text_secondary: hex(0xa6adc8),
                text_muted: hex(0x6c7086),
                accent: hex(0x89b4fa),
                accent_hover: hex(0x9cc0fb),
                accent_ink: hex(0x11111b),
                accent_soft: hex(0x1e263c),
                accent_border: hex(0x435b8a),
                positive: hex(0xa6e3a1),
                warning: hex(0xfab387),
                warning_soft: hex(0x302521),
                danger: hex(0xf38ba8),
                danger_soft: hex(0x311d26),
                danger_hover: hex(0x3e2430),
                danger_border: hex(0x6e3a4d),
                danger_text: hex(0xf7acc0),
            },
            Self::TokyoNight => Palette {
                bg_canvas: hex(0x13141c),
                bg_card: hex(0x1a1b26),
                bg_elevated: hex(0x24283b),
                bg_hover: hex(0x2c3148),
                bg_selected: hex(0x282e45),
                border: hex(0x292e42),
                border_strong: hex(0x3b4261),
                text_primary: hex(0xc0caf5),
                text_secondary: hex(0x9aa5ce),
                text_muted: hex(0x626b8c),
                accent: hex(0x7aa2f7),
                accent_hover: hex(0x8fb2fa),
                accent_ink: hex(0x13141c),
                accent_soft: hex(0x1d253d),
                accent_border: hex(0x3e548a),
                positive: hex(0x9ece6a),
                warning: hex(0xe0af68),
                warning_soft: hex(0x2d261b),
                danger: hex(0xf7768e),
                danger_soft: hex(0x311a23),
                danger_hover: hex(0x3e212c),
                danger_border: hex(0x6e3244),
                danger_text: hex(0xfaa1b1),
            },
            Self::Nord => Palette {
                bg_canvas: hex(0x212630),
                bg_card: hex(0x2a303c),
                bg_elevated: hex(0x343b49),
                bg_hover: hex(0x3d4656),
                bg_selected: hex(0x384252),
                border: hex(0x3b4252),
                border_strong: hex(0x4c566a),
                text_primary: hex(0xeceff4),
                text_secondary: hex(0xb8c0d0),
                text_muted: hex(0x7d879b),
                accent: hex(0x88c0d0),
                accent_hover: hex(0x98cbd9),
                accent_ink: hex(0x1c222b),
                accent_soft: hex(0x2b3c46),
                accent_border: hex(0x4e7685),
                positive: hex(0xa3be8c),
                warning: hex(0xebcb8b),
                warning_soft: hex(0x3b362b),
                danger: hex(0xbf616a),
                danger_soft: hex(0x3a282c),
                danger_hover: hex(0x473035),
                danger_border: hex(0x733f45),
                danger_text: hex(0xdca0a6),
            },
            Self::Gruvbox => Palette {
                bg_canvas: hex(0x1a1c1d),
                bg_card: hex(0x242322),
                bg_elevated: hex(0x302e2c),
                bg_hover: hex(0x3a3734),
                bg_selected: hex(0x38332e),
                border: hex(0x383431),
                border_strong: hex(0x504945),
                text_primary: hex(0xebdbb2),
                text_secondary: hex(0xbdae93),
                text_muted: hex(0x83786a),
                accent: hex(0xfabd2f),
                accent_hover: hex(0xfcc94d),
                accent_ink: hex(0x1d2021),
                accent_soft: hex(0x362d1a),
                accent_border: hex(0x785d22),
                positive: hex(0xb8bb26),
                warning: hex(0xfe8019),
                warning_soft: hex(0x362417),
                danger: hex(0xfb4934),
                danger_soft: hex(0x361c1a),
                danger_hover: hex(0x44221f),
                danger_border: hex(0x78322a),
                danger_text: hex(0xf9998d),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_canvas: Color32,
    pub bg_card: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_ink: Color32,
    pub accent_soft: Color32,
    pub accent_border: Color32,
    pub positive: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub danger_hover: Color32,
    pub danger_border: Color32,
    pub danger_text: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xff) as u8,
        ((rgb >> 8) & 0xff) as u8,
        (rgb & 0xff) as u8,
    )
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

impl Palette {
    pub fn lerp(a: Palette, b: Palette, t: f32) -> Palette {
        let t = t.clamp(0.0, 1.0);
        Palette {
            bg_canvas: lerp_color(a.bg_canvas, b.bg_canvas, t),
            bg_card: lerp_color(a.bg_card, b.bg_card, t),
            bg_elevated: lerp_color(a.bg_elevated, b.bg_elevated, t),
            bg_hover: lerp_color(a.bg_hover, b.bg_hover, t),
            bg_selected: lerp_color(a.bg_selected, b.bg_selected, t),
            border: lerp_color(a.border, b.border, t),
            border_strong: lerp_color(a.border_strong, b.border_strong, t),
            text_primary: lerp_color(a.text_primary, b.text_primary, t),
            text_secondary: lerp_color(a.text_secondary, b.text_secondary, t),
            text_muted: lerp_color(a.text_muted, b.text_muted, t),
            accent: lerp_color(a.accent, b.accent, t),
            accent_hover: lerp_color(a.accent_hover, b.accent_hover, t),
            accent_ink: lerp_color(a.accent_ink, b.accent_ink, t),
            accent_soft: lerp_color(a.accent_soft, b.accent_soft, t),
            accent_border: lerp_color(a.accent_border, b.accent_border, t),
            positive: lerp_color(a.positive, b.positive, t),
            warning: lerp_color(a.warning, b.warning, t),
            warning_soft: lerp_color(a.warning_soft, b.warning_soft, t),
            danger: lerp_color(a.danger, b.danger, t),
            danger_soft: lerp_color(a.danger_soft, b.danger_soft, t),
            danger_hover: lerp_color(a.danger_hover, b.danger_hover, t),
            danger_border: lerp_color(a.danger_border, b.danger_border, t),
            danger_text: lerp_color(a.danger_text, b.danger_text, t),
        }
    }
}
