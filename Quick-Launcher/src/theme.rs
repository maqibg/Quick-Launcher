use crate::model::UiSettings;
use cpui::{
    Appearance, Color, FontSet, FontSpec, FontStack, Theme,
};

pub const ACCENT: Color = Color::hex(0x5687ff);
pub const ACCENT_STRONG: Color = Color::hex(0x2563eb);

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

pub fn parse_hex_color(value: &str) -> Option<Color> {
    let raw = value.trim().strip_prefix('#')?;
    if raw.len() != 6 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(raw, 16).ok().map(Color::hex)
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub is_dark: bool,
    pub text: Color,
    pub text_muted: Color,
    pub divider: Color,
    pub border: Color,
    pub border_soft: Color,
    pub surface_strong: Color,
    pub surface_panel: Color,
    pub input: Color,
    pub card: Color,
    pub empty: Color,
    pub hover: Color,
    pub hover_soft: Color,
    pub group_surface: Color,
    pub group_hover: Color,
    pub group_active: Color,
    pub group_active_border: Color,
    pub topbar_bg: Color,
    pub sidebar_bg: Color,
    pub title_bg: Color,
    pub danger: Color,
    pub accent: Color,
    pub accent_soft: Color,
}

pub fn compute_colors(settings: &UiSettings) -> Colors {
    let dark = !settings.is_light();
    let custom = settings.has_custom_background();
    let card_alpha = settings.card_mask_opacity as f32 / 100.0;
    let control_alpha = settings.control_mask_opacity as f32 / 100.0;

    let base_text = if dark {
        Color::hex(0xe9edf3)
    } else {
        Color::hex(0x0b1220)
    };
    let text = parse_hex_color(&settings.font_color).unwrap_or(base_text);
    let text_muted = if dark {
        base_text.alpha(0.68)
    } else {
        base_text.alpha(0.66)
    };
    let divider = if dark {
        rgba(255, 255, 255, 0.08)
    } else {
        rgba(0, 0, 0, 0.12)
    };
    let border = if dark {
        rgba(255, 255, 255, 0.14)
    } else {
        rgba(0, 0, 0, 0.14)
    };
    let border_soft = if dark {
        rgba(255, 255, 255, 0.12)
    } else {
        rgba(0, 0, 0, 0.12)
    };

    let mut c = if dark {
        Colors {
            is_dark: true,
            text,
            text_muted,
            divider,
            border,
            border_soft,
            surface_strong: rgba(8, 10, 14, 0.80),
            surface_panel: rgba(12, 14, 18, 0.94),
            input: rgba(255, 255, 255, (0.06 * control_alpha).clamp(0.0, 1.0)),
            card: rgba(255, 255, 255, (0.05 * card_alpha).clamp(0.0, 1.0)),
            empty: rgba(255, 255, 255, 0.03),
            hover: rgba(255, 255, 255, 0.09),
            hover_soft: rgba(255, 255, 255, 0.08),
            group_surface: rgba(0, 0, 0, 0.0),
            group_hover: rgba(255, 255, 255, (0.06 * control_alpha).clamp(0.0, 1.0)),
            group_active: rgba(86, 135, 255, 0.16),
            group_active_border: rgba(86, 135, 255, 0.30),
            topbar_bg: rgba(8, 10, 14, 0.80),
            sidebar_bg: rgba(8, 10, 14, 0.40),
            title_bg: rgba(0, 0, 0, 0.0),
            danger: Color::hex(0xff5a5a),
            accent: ACCENT,
            accent_soft: rgba(86, 135, 255, 0.20),
        }
    } else {
        Colors {
            is_dark: false,
            text,
            text_muted,
            divider,
            border,
            border_soft,
            surface_strong: rgba(255, 255, 255, 0.82),
            surface_panel: rgba(255, 255, 255, 0.94),
            input: rgba(0, 0, 0, (0.04 * control_alpha).clamp(0.0, 1.0)),
            card: rgba(255, 255, 255, (0.62 * card_alpha).clamp(0.0, 1.0)),
            empty: rgba(255, 255, 255, 0.58),
            hover: rgba(0, 0, 0, 0.07),
            hover_soft: rgba(0, 0, 0, 0.06),
            group_surface: rgba(0, 0, 0, 0.0),
            group_hover: rgba(0, 0, 0, (0.04 * control_alpha).clamp(0.0, 1.0)),
            group_active: rgba(86, 135, 255, 0.16),
            group_active_border: rgba(86, 135, 255, 0.30),
            topbar_bg: rgba(255, 255, 255, 0.82),
            sidebar_bg: rgba(255, 255, 255, 0.58),
            title_bg: rgba(0, 0, 0, 0.0),
            danger: Color::hex(0xdc2626),
            accent: ACCENT,
            accent_soft: rgba(86, 135, 255, 0.18),
        }
    };

    if custom {
        c.topbar_bg = rgba(0, 0, 0, 0.0);
        c.sidebar_bg = rgba(0, 0, 0, 0.0);
        if dark {
            c.input = rgba(8, 10, 14, (0.24 * control_alpha).clamp(0.0, 1.0));
            c.card = rgba(8, 10, 14, (0.34 * card_alpha).clamp(0.0, 1.0));
            c.hover = rgba(8, 10, 14, 0.42);
            c.hover_soft = rgba(8, 10, 14, 0.46);
            c.group_surface = rgba(8, 10, 14, 0.24);
            c.group_hover = rgba(8, 10, 14, (0.36 * control_alpha).clamp(0.0, 1.0));
            c.group_active = rgba(8, 10, 14, 0.62);
            c.group_active_border = rgba(86, 135, 255, 0.55);
            c.title_bg = rgba(8, 10, 14, 0.28);
            c.topbar_bg = rgba(8, 10, 14, 0.0);
            c.sidebar_bg = rgba(8, 10, 14, 0.0);
        } else {
            c.input = rgba(255, 255, 255, (0.40 * control_alpha).clamp(0.0, 1.0));
            c.card = rgba(255, 255, 255, (0.52 * card_alpha).clamp(0.0, 1.0));
            c.hover = rgba(255, 255, 255, 0.58);
            c.hover_soft = rgba(255, 255, 255, 0.68);
            c.group_surface = rgba(255, 255, 255, 0.26);
            c.group_hover = rgba(255, 255, 255, (0.42 * control_alpha).clamp(0.0, 1.0));
            c.group_active = rgba(86, 135, 255, 0.16);
            c.group_active_border = rgba(86, 135, 255, 0.30);
            c.title_bg = rgba(255, 255, 255, 0.42);
        }
    }
    c
}

fn make_theme(settings: &UiSettings, colors: &Colors, dark: bool) -> Theme {
    let base = if dark { Theme::dark() } else { Theme::light() };
    let mut t = base.with_font_size(settings.font_size as f32);
    t.background = if dark {
        Color::hex(0x0b0f14)
    } else {
        Color::hex(0xeef3fb)
    };
    t.foreground = if dark {
        Color::hex(0xe9edf3)
    } else {
        Color::hex(0x0b1220)
    };
    t.surface = colors.surface_panel;
    t.muted = if dark {
        rgba(255, 255, 255, 0.08)
    } else {
        rgba(0, 0, 0, 0.06)
    };
    t.muted_foreground = if dark {
        rgba(233, 237, 243, 0.85)
    } else {
        rgba(11, 18, 32, 0.62)
    };
    t.border = if dark {
        rgba(255, 255, 255, 0.14)
    } else {
        rgba(0, 0, 0, 0.14)
    };
    t.border_strong = if dark {
        rgba(255, 255, 255, 0.24)
    } else {
        rgba(0, 0, 0, 0.24)
    };
    t.accent = ACCENT_STRONG;
    t.accent_hover = Color::hex(0x3b76f6);
    t.accent_active = Color::hex(0x245bd6);
    t.accent_foreground = Color::hex(0xffffff);
    t.ring = ACCENT.alpha(0.38);
    t.selection = ACCENT.alpha(0.32);
    t.scrim = rgba(0, 0, 0, if dark { 0.55 } else { 0.32 });
    t.radius = 10.0;
    t.radius_lg = 14.0;
    t.radius_sm = 7.0;
    t.control_height = 34.0;
    t.control_height_lg = 38.0;
    t.control_height_sm = 28.0;
    t.row_height = 32.0;
    t.spacing = 8.0;
    t.motion = 0.12;
    t
}

pub fn build_themes(settings: &UiSettings) -> (Theme, Theme, Colors) {
    let colors = compute_colors(settings);
    (
        make_theme(settings, &colors, false),
        make_theme(settings, &colors, true),
        colors,
    )
}

pub fn appearance_for(settings: &UiSettings) -> Appearance {
    if settings.is_light() {
        Appearance::Light
    } else {
        Appearance::Dark
    }
}

pub fn build_fonts(settings: &UiSettings) -> FontSet {
    let mut fonts = FontSet::default();
    let family = settings.font_family.as_str();
    let names: &[&str] = match family {
        "maye" | "system" => &["Segoe UI", "Microsoft YaHei UI"],
        "segoe" => &["Segoe UI", "Microsoft YaHei UI"],
        "inter" => &["Inter", "Segoe UI", "Microsoft YaHei UI"],
        "mono" => &["Cascadia Mono", "Consolas", "Microsoft YaHei UI"],
        _ => &["Segoe UI", "Microsoft YaHei UI"],
    };
    if family != "system" {
        fonts.ui = names.iter().map(|n| FontSpec::Name((*n).into())).collect();
    }
    let mono: Vec<FontSpec> = ["Cascadia Mono", "Consolas", "Courier New"]
        .iter()
        .map(|n| FontSpec::Name((*n).into()))
        .collect();
    fonts.mono = mono;
    let _ = fonts.add(FontStack::proportional(
        names.iter().map(|n| FontSpec::Name((*n).into())).collect(),
    ));
    if settings.language.eq_ignore_ascii_case("zh-CN") {
        fonts.cjk_language = Some("zh-CN".into());
    }
    fonts
}
