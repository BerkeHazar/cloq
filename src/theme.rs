use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle, Visuals};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub track: Color32,
}

impl Theme {
    pub fn palette(self) -> Palette {
        match self {
            Theme::Dark => Palette {
                dark: true,
                bg: Color32::from_rgb(21, 23, 27),
                surface: Color32::from_rgb(29, 32, 37),
                surface_hover: Color32::from_rgb(38, 42, 49),
                border: Color32::from_rgb(44, 49, 58),
                text: Color32::from_rgb(236, 239, 243),
                muted: Color32::from_rgb(152, 161, 174),
                accent: Color32::from_rgb(232, 98, 44),
                accent_text: Color32::from_rgb(27, 18, 11),
                track: Color32::from_rgb(42, 47, 55),
            },
            Theme::Light => Palette {
                dark: false,
                bg: Color32::from_rgb(244, 245, 247),
                surface: Color32::from_rgb(255, 255, 255),
                surface_hover: Color32::from_rgb(236, 238, 241),
                border: Color32::from_rgb(216, 220, 226),
                text: Color32::from_rgb(23, 25, 29),
                muted: Color32::from_rgb(95, 103, 115),
                accent: Color32::from_rgb(194, 74, 23),
                accent_text: Color32::from_rgb(255, 255, 255),
                track: Color32::from_rgb(226, 229, 234),
            },
        }
    }
}

pub fn palette_of(ui: &egui::Ui) -> Palette {
    if ui.visuals().dark_mode {
        Theme::Dark.palette()
    } else {
        Theme::Light.palette()
    }
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn font_ui(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn font_mono_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("mono-semibold".into()))
}

pub fn apply(ctx: &egui::Context, theme: Theme) {
    let p = theme.palette();
    let mut style = (*ctx.style()).clone();
    style.visuals = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };

    style.visuals.panel_fill = p.bg;
    style.visuals.window_fill = p.surface;
    style.visuals.faint_bg_color = p.surface;
    style.visuals.extreme_bg_color = p.surface;
    style.visuals.override_text_color = Some(p.text);
    style.visuals.hyperlink_color = p.accent;
    style.visuals.selection.bg_fill = mix(p.surface, p.accent, 0.35);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    style.visuals.window_rounding = egui::Rounding::same(14.0);
    style.visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    style.visuals.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 12.0),
        blur: 32.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.dark { 110 } else { 28 }),
    };
    style.visuals.popup_shadow = style.visuals.window_shadow;

    let noninteractive = &mut style.visuals.widgets.noninteractive;
    noninteractive.bg_fill = p.surface;
    noninteractive.weak_bg_fill = p.surface;
    noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    noninteractive.rounding = egui::Rounding::same(10.0);

    for w in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        w.rounding = egui::Rounding::same(10.0);
        w.expansion = 0.0;
        w.fg_stroke = Stroke::new(1.0_f32, p.text);
    }
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface;
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.bg_fill = p.surface_hover;
    style.visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    style.visuals.widgets.active.bg_fill = p.track;
    style.visuals.widgets.active.weak_bg_fill = p.track;
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size.y = 34.0;
    style.spacing.menu_margin = egui::Margin::same(8.0);

    style.text_styles = BTreeMap::from([
        (TextStyle::Heading, font_medium(20.0)),
        (TextStyle::Body, font_ui(14.0)),
        (TextStyle::Button, font_medium(15.0)),
        (TextStyle::Small, font_ui(13.0)),
        (TextStyle::Monospace, font_mono(14.0)),
    ]);

    ctx.set_style(style);
}
