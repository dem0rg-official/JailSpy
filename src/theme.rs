use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Monochrome,
    Emerald,
    Catppuccin,
    TokyoNight,
    Nord,
    Gruvbox,
    RosePine,
    Dracula,
    Everforest,
    Vesper,
    Crimson,
    Oxocarbon,
}

impl ThemeId {
    pub const ALL: [ThemeId; 12] = [
        ThemeId::Monochrome,
        ThemeId::Emerald,
        ThemeId::Catppuccin,
        ThemeId::TokyoNight,
        ThemeId::Nord,
        ThemeId::Gruvbox,
        ThemeId::RosePine,
        ThemeId::Dracula,
        ThemeId::Everforest,
        ThemeId::Vesper,
        ThemeId::Crimson,
        ThemeId::Oxocarbon,
    ];

    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "monochrome" | "mono" => Self::Monochrome,
            "catppuccin" | "mocha" => Self::Catppuccin,
            "tokyo" | "tokyonight" | "tokyo_night" => Self::TokyoNight,
            "nord" => Self::Nord,
            "gruvbox" => Self::Gruvbox,
            "rosepine" | "rose_pine" | "rose" => Self::RosePine,
            "dracula" => Self::Dracula,
            "everforest" => Self::Everforest,
            "vesper" => Self::Vesper,
            "crimson" => Self::Crimson,
            "oxocarbon" => Self::Oxocarbon,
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
            Self::RosePine => "rosepine",
            Self::Dracula => "dracula",
            Self::Everforest => "everforest",
            Self::Vesper => "vesper",
            Self::Crimson => "crimson",
            Self::Oxocarbon => "oxocarbon",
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
            Self::RosePine => "Rosé Pine",
            Self::Dracula => "Dracula",
            Self::Everforest => "Everforest",
            Self::Vesper => "Vesper",
            Self::Crimson => "Crimson",
            Self::Oxocarbon => "Oxocarbon",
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
                primary_container: hex(0x2a2a2e),
                on_primary_container: hex(0xf3f4f6),
                ambient_top: hex(0x232329),
                ambient_secondary: hex(0x18181d),
                glass_surface: hex(0x141418),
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
                bg_canvas: hex(0x0b100e),
                bg_card: hex(0x131b18),
                bg_elevated: hex(0x1b2722),
                bg_hover: hex(0x22312b),
                bg_selected: hex(0x1d2d26),
                border: hex(0x21302a),
                border_strong: hex(0x30453c),
                text_primary: hex(0xedf4f0),
                text_secondary: hex(0x96aaa0),
                text_muted: hex(0x64776e),
                accent: hex(0x58dfa4),
                accent_hover: hex(0x70e8b3),
                accent_ink: hex(0x052216),
                accent_soft: hex(0x123124),
                accent_border: hex(0x24664a),
                primary_container: hex(0x005139),
                on_primary_container: hex(0xa7f3d0),
                ambient_top: hex(0x093a2a),
                ambient_secondary: hex(0x092433),
                glass_surface: hex(0x111a17),
                positive: hex(0x58dfa4),
                warning: hex(0xe8b44c),
                warning_soft: hex(0x2a2314),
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
                primary_container: hex(0x263861),
                on_primary_container: hex(0xdbe8ff),
                ambient_top: hex(0x242c52),
                ambient_secondary: hex(0x2f203d),
                glass_surface: hex(0x161724),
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
                accent_ink: hex(0x102247),
                accent_soft: hex(0x1d253d),
                accent_border: hex(0x3e548a),
                primary_container: hex(0x243b6b),
                on_primary_container: hex(0xdbe6ff),
                ambient_top: hex(0x1d2e54),
                ambient_secondary: hex(0x2b2047),
                glass_surface: hex(0x171a26),
                positive: hex(0x73daca),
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
                primary_container: hex(0x314a57),
                on_primary_container: hex(0xdff2f7),
                ambient_top: hex(0x283e4a),
                ambient_secondary: hex(0x253245),
                glass_surface: hex(0x252b36),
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
                bg_canvas: hex(0x181a1b),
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
                accent_ink: hex(0x2e1f00),
                accent_soft: hex(0x362d1a),
                accent_border: hex(0x785d22),
                primary_container: hex(0x5c4200),
                on_primary_container: hex(0xffe5a3),
                ambient_top: hex(0x453009),
                ambient_secondary: hex(0x213028),
                glass_surface: hex(0x211f1e),
                positive: hex(0xb8bb26),
                warning: hex(0xfe8019),
                warning_soft: hex(0x362417),
                danger: hex(0xfb4934),
                danger_soft: hex(0x361c1a),
                danger_hover: hex(0x44221f),
                danger_border: hex(0x78322a),
                danger_text: hex(0xf9998d),
            },
            Self::RosePine => Palette {
                bg_canvas: hex(0x12101a),
                bg_card: hex(0x191724),
                bg_elevated: hex(0x232033),
                bg_hover: hex(0x2c2840),
                bg_selected: hex(0x29243b),
                border: hex(0x2b273d),
                border_strong: hex(0x403b59),
                text_primary: hex(0xe0def4),
                text_secondary: hex(0x9d99b8),
                text_muted: hex(0x6e6a86),
                accent: hex(0xebbcba),
                accent_hover: hex(0xf2ccc9),
                accent_ink: hex(0x1f1519),
                accent_soft: hex(0x30232b),
                accent_border: hex(0x6e4e54),
                primary_container: hex(0x472f36),
                on_primary_container: hex(0xf9dedd),
                ambient_top: hex(0x472936),
                ambient_secondary: hex(0x252045),
                glass_surface: hex(0x171422),
                positive: hex(0x9ccfd8),
                warning: hex(0xf6c177),
                warning_soft: hex(0x30271d),
                danger: hex(0xeb6f92),
                danger_soft: hex(0x331c27),
                danger_hover: hex(0x422332),
                danger_border: hex(0x753850),
                danger_text: hex(0xf5a3ba),
            },
            Self::Dracula => Palette {
                bg_canvas: hex(0x14151f),
                bg_card: hex(0x1c1e2b),
                bg_elevated: hex(0x26293b),
                bg_hover: hex(0x30344a),
                bg_selected: hex(0x2b2d44),
                border: hex(0x2e3147),
                border_strong: hex(0x444866),
                text_primary: hex(0xf2f2f7),
                text_secondary: hex(0xa4a9c4),
                text_muted: hex(0x6c7291),
                accent: hex(0xbd93f9),
                accent_hover: hex(0xcba8fb),
                accent_ink: hex(0x1a1229),
                accent_soft: hex(0x2c2442),
                accent_border: hex(0x634b8f),
                primary_container: hex(0x3a2b5c),
                on_primary_container: hex(0xeadcff),
                ambient_top: hex(0x362459),
                ambient_secondary: hex(0x1f3645),
                glass_surface: hex(0x191b27),
                positive: hex(0x50fa7b),
                warning: hex(0xffb86c),
                warning_soft: hex(0x33281d),
                danger: hex(0xff5555),
                danger_soft: hex(0x361c20),
                danger_hover: hex(0x452228),
                danger_border: hex(0x7a323a),
                danger_text: hex(0xff9999),
            },
            Self::Everforest => Palette {
                bg_canvas: hex(0x161b18),
                bg_card: hex(0x1f2622),
                bg_elevated: hex(0x29332d),
                bg_hover: hex(0x323e37),
                bg_selected: hex(0x2c382f),
                border: hex(0x2f3b34),
                border_strong: hex(0x44544a),
                text_primary: hex(0xd3c6aa),
                text_secondary: hex(0x9da9a0),
                text_muted: hex(0x707d74),
                accent: hex(0xa7c080),
                accent_hover: hex(0xb7cd95),
                accent_ink: hex(0x1c2414),
                accent_soft: hex(0x283324),
                accent_border: hex(0x566b45),
                primary_container: hex(0x354729),
                on_primary_container: hex(0xdcebc5),
                ambient_top: hex(0x2b3d24),
                ambient_secondary: hex(0x1d3330),
                glass_surface: hex(0x1b221e),
                positive: hex(0xa7c080),
                warning: hex(0xdbbc7f),
                warning_soft: hex(0x332d1f),
                danger: hex(0xe67e80),
                danger_soft: hex(0x332022),
                danger_hover: hex(0x42282b),
                danger_border: hex(0x754245),
                danger_text: hex(0xf2abad),
            },
            Self::Vesper => Palette {
                bg_canvas: hex(0x0c0c0d),
                bg_card: hex(0x141416),
                bg_elevated: hex(0x1e1e21),
                bg_hover: hex(0x28282c),
                bg_selected: hex(0x26221e),
                border: hex(0x252529),
                border_strong: hex(0x3a3a40),
                text_primary: hex(0xf2f2f2),
                text_secondary: hex(0xa0a0a6),
                text_muted: hex(0x6b6b73),
                accent: hex(0xffc799),
                accent_hover: hex(0xffd5b2),
                accent_ink: hex(0x211408),
                accent_soft: hex(0x2e231a),
                accent_border: hex(0x6e4e35),
                primary_container: hex(0x47301d),
                on_primary_container: hex(0xffe6d1),
                ambient_top: hex(0x3d2817),
                ambient_secondary: hex(0x192b28),
                glass_surface: hex(0x121214),
                positive: hex(0x99ffe4),
                warning: hex(0xffc799),
                warning_soft: hex(0x2e231a),
                danger: hex(0xff8080),
                danger_soft: hex(0x301a1b),
                danger_hover: hex(0x3d2122),
                danger_border: hex(0x70383a),
                danger_text: hex(0xffb3b3),
            },
            Self::Crimson => Palette {
                bg_canvas: hex(0x100b0d),
                bg_card: hex(0x181114),
                bg_elevated: hex(0x241a1e),
                bg_hover: hex(0x2e2126),
                bg_selected: hex(0x2d1b21),
                border: hex(0x2d1f24),
                border_strong: hex(0x453038),
                text_primary: hex(0xf5ecef),
                text_secondary: hex(0xb099a1),
                text_muted: hex(0x78626a),
                accent: hex(0xf06478),
                accent_hover: hex(0xf57d8e),
                accent_ink: hex(0x26080d),
                accent_soft: hex(0x36171e),
                accent_border: hex(0x782f3f),
                primary_container: hex(0x521d29),
                on_primary_container: hex(0xffd6dc),
                ambient_top: hex(0x4a1622),
                ambient_secondary: hex(0x29172e),
                glass_surface: hex(0x160f12),
                positive: hex(0x7ad6a8),
                warning: hex(0xf0b265),
                warning_soft: hex(0x332517),
                danger: hex(0xff5c70),
                danger_soft: hex(0x36161b),
                danger_hover: hex(0x451c22),
                danger_border: hex(0x7a2c38),
                danger_text: hex(0xff9ea9),
            },
            Self::Oxocarbon => Palette {
                bg_canvas: hex(0x0f0f12),
                bg_card: hex(0x16161b),
                bg_elevated: hex(0x202028),
                bg_hover: hex(0x2a2a34),
                bg_selected: hex(0x1b292c),
                border: hex(0x262630),
                border_strong: hex(0x3b3b4a),
                text_primary: hex(0xf2f4f8),
                text_secondary: hex(0xa2a9b5),
                text_muted: hex(0x6b7280),
                accent: hex(0x3ddbd9),
                accent_hover: hex(0x5ee3e1),
                accent_ink: hex(0x062121),
                accent_soft: hex(0x142e30),
                accent_border: hex(0x27696b),
                primary_container: hex(0x164447),
                on_primary_container: hex(0xc7faf9),
                ambient_top: hex(0x123b3d),
                ambient_secondary: hex(0x261d42),
                glass_surface: hex(0x14151a),
                positive: hex(0x42be65),
                warning: hex(0xf1c21b),
                warning_soft: hex(0x302914),
                danger: hex(0xee5396),
                danger_soft: hex(0x331724),
                danger_hover: hex(0x421d2e),
                danger_border: hex(0x782c4e),
                danger_text: hex(0xff99c4),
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
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub ambient_top: Color32,
    pub ambient_secondary: Color32,
    pub glass_surface: Color32,
    pub positive: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub danger_hover: Color32,
    pub danger_border: Color32,
    pub danger_text: Color32,
}

#[derive(Debug, Clone, Copy)]
pub struct StyleMode {
    /// 0.0 = standard sleek slate, 1.0 = Material 3 Expressive (pill shapes, tonal containers, springs)
    pub m3: f32,
    /// 0.0 = opaque surfaces, 1.0 = Material 3 Frosted Glass chrome over ambient backdrop
    pub frosted: f32,
}

impl StyleMode {
    pub fn card_radius(self) -> f32 {
        lerp_f32(16.0, 26.0, self.m3)
    }

    pub fn modal_radius(self) -> f32 {
        lerp_f32(16.0, 30.0, self.m3)
    }

    pub fn control_radius(self) -> f32 {
        lerp_f32(10.0, 17.0, self.m3)
    }

    pub fn cta_radius(self, height: f32, pressed: bool) -> f32 {
        let base = lerp_f32(11.0, height * 0.5, self.m3);
        if pressed && self.m3 > 0.3 {
            // M3 Expressive shape morphing: stadium pill morphs toward squircle on press!
            lerp_f32(base, 14.0, self.m3)
        } else {
            base
        }
    }

    pub fn row_radius(self, selected: bool) -> f32 {
        let base = lerp_f32(10.0, 14.0, self.m3);
        if selected {
            lerp_f32(base, 18.0, self.m3)
        } else {
            base
        }
    }

    pub fn surface_fill(self, pal: Palette, opaque_base: Color32, frost_alpha: f32) -> Color32 {
        if self.frosted <= 0.01 {
            return opaque_base;
        }
        let target_a = (frost_alpha * 255.0).round() as u8;
        let glass = Color32::from_rgba_unmultiplied(
            pal.glass_surface.r(),
            pal.glass_surface.g(),
            pal.glass_surface.b(),
            target_a,
        );
        lerp_color(opaque_base, glass, self.frosted)
    }

    pub fn glass_stroke(self, pal: Palette, fallback: Color32) -> Color32 {
        if self.frosted <= 0.01 {
            return fallback;
        }
        let frost_edge = Color32::from_rgba_unmultiplied(
            pal.text_primary.r(),
            pal.text_primary.g(),
            pal.text_primary.b(),
            28,
        );
        lerp_color(fallback, frost_edge, self.frosted)
    }
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xff) as u8,
        ((rgb >> 8) & 0xff) as u8,
        (rgb & 0xff) as u8,
    )
}

pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    // egui::Color32 stores premultiplied RGBA; convex linear interpolation in
    // premultiplied space stays exact and avoids double-premultiplying alpha.
    Color32::from_rgba_premultiplied(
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

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let f = -2.0 * t + 2.0;
        1.0 - (f * f * f) * 0.5
    }
}

/// M3 Expressive underdamped spring-like overshoot curve (`MotionScheme.expressive()`)
/// for a forward `0.0 -> 1.0` progress parameter.
pub fn ease_expressive_spring(t: f32, m3_amount: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let cubic = ease_out_cubic(t);
    if m3_amount <= 0.01 {
        return cubic;
    }
    let c1 = 1.35_f32 * m3_amount;
    let c3 = c1 + 1.0;
    let x = t - 1.0;
    let back = 1.0 + c3 * x * x * x + c1 * x * x;
    lerp_f32(cubic, back, m3_amount)
}

/// Direction-aware expressive spring for two-way `ctx.animate_bool_with_time` values:
/// eases cleanly with gentle overshoot both when turning ON (`0 -> 1`) and OFF (`1 -> 0`).
pub fn spring_for_bool(raw: f32, target_on: bool, m3_amount: f32) -> f32 {
    let raw = raw.clamp(0.0, 1.0);
    if m3_amount <= 0.01 {
        return ease_in_out_cubic(raw);
    }
    if target_on {
        ease_expressive_spring(raw, m3_amount)
    } else {
        1.0 - ease_expressive_spring(1.0 - raw, m3_amount)
    }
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
            primary_container: lerp_color(a.primary_container, b.primary_container, t),
            on_primary_container: lerp_color(a.on_primary_container, b.on_primary_container, t),
            ambient_top: lerp_color(a.ambient_top, b.ambient_top, t),
            ambient_secondary: lerp_color(a.ambient_secondary, b.ambient_secondary, t),
            glass_surface: lerp_color(a.glass_surface, b.glass_surface, t),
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
