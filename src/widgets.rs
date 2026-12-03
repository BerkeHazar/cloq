use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontFamily, FontId, Response, Sense, Stroke, Ui, Vec2,
};

use crate::theme::{self, mix, Palette};

const R_BUTTON: f32 = 10.0;
const R_CHIP: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Primary,
    Secondary,
    Ghost,
}

/// Tam genişlikte birincil eylem.
pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let width = ui.available_width();
    button(ui, text, enabled, Kind::Primary, width, 52.0)
}

/// Belirli genişlikte ikincil eylem (yan yana butonlar için).
pub fn secondary_button_w(ui: &mut Ui, text: &str, enabled: bool, width: f32) -> Response {
    button(ui, text, enabled, Kind::Secondary, width, 44.0)
}

/// Sade, çerçevesiz eylem; genişliği metne göre.
pub fn ghost_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    button(ui, text, enabled, Kind::Ghost, 0.0, 30.0)
}

fn button(ui: &mut Ui, text: &str, enabled: bool, kind: Kind, width: f32, height: f32) -> Response {
    let p = theme::palette_of(ui);
    let font = theme::font_medium(15.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), p.text)
        .size()
        .x;
    let width = width.max(text_width + 30.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let hovered = enabled && response.hovered();
    let down = enabled && response.is_pointer_button_down_on();

    let (base, hover, pressed, fg, border) = if enabled {
        match kind {
            Kind::Primary => (
                p.accent,
                mix(p.accent, Color32::WHITE, 0.07),
                mix(p.accent, Color32::BLACK, 0.10),
                p.accent_text,
                None,
            ),
            Kind::Secondary => (
                p.surface,
                p.surface_hover,
                mix(p.surface, Color32::BLACK, 0.06),
                p.text,
                Some(p.border),
            ),
            Kind::Ghost => (
                p.bg,
                p.surface_hover,
                mix(p.surface_hover, Color32::BLACK, 0.06),
                p.muted,
                None,
            ),
        }
    } else {
        let fill = if kind == Kind::Ghost {
            p.bg
        } else {
            mix(p.bg, p.surface, 0.45)
        };
        (fill, fill, fill, mix(p.muted, p.bg, 0.35), None)
    };

    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.12);
    let mut fill = mix(base, hover, t);
    if down {
        fill = pressed;
    }
    ui.painter().rect_filled(rect, R_BUTTON, fill);
    if let Some(border) = border {
        let stroke_color = if hovered {
            mix(border, p.muted, 0.5)
        } else {
            border
        };
        ui.painter()
            .rect_stroke(rect, R_BUTTON, Stroke::new(1.0_f32, stroke_color));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            R_BUTTON + 2.0,
            Stroke::new(1.5_f32, p.text),
        );
    }
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, fg);

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Seçilebilir küçük etiket.
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    chip_state(ui, text, selected, true)
}

/// Kenarlıklı sayı alanı; tıklayıp yazarak veya sürükleyerek değiştirilir.
pub fn number_field(
    ui: &mut Ui,
    value: &mut u64,
    min: u64,
    max: u64,
    suffix: &str,
    enabled: bool,
    width: f32,
) -> Response {
    let p = theme::palette_of(ui);
    let mut style = ui.style().as_ref().clone();
    for w in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        w.rounding = egui::Rounding::same(6.0);
    }
    style.spacing.interact_size.y = 30.0;
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.muted);
    style.visuals.widgets.hovered.bg_fill = p.surface_hover;
    style.visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.muted);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    style.visuals.widgets.active.bg_fill = p.surface_hover;
    style.visuals.widgets.active.weak_bg_fill = p.surface_hover;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);

    ui.scope(|ui| {
        ui.set_style(style);
        ui.add_enabled_ui(enabled, |ui| {
            ui.add_sized(
                [width, 30.0],
                egui::DragValue::new(value)
                    .range(min..=max)
                    .speed(1.0)
                    .suffix(suffix),
            )
        })
        .inner
    })
    .inner
}

/// Etkinlik dışı çip (ör. geri sayım çalışırken).
pub fn chip_enabled(ui: &mut Ui, text: &str, selected: bool, enabled: bool) -> Response {
    chip_state(ui, text, selected, enabled)
}

fn chip_state(ui: &mut Ui, text: &str, selected: bool, enabled: bool) -> Response {
    let p = theme::palette_of(ui);
    let font = theme::font_medium(13.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), p.text)
        .size()
        .x;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(text_width + 22.0, 30.0), sense);
    let hovered = enabled && response.hovered();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.12);

    let (base, hover, fg) = if !enabled {
        (
            mix(p.bg, p.surface, 0.35),
            mix(p.bg, p.surface, 0.35),
            mix(p.muted, p.bg, 0.35),
        )
    } else if selected {
        (p.accent, mix(p.accent, Color32::WHITE, 0.07), p.accent_text)
    } else {
        (p.surface, p.surface_hover, p.muted)
    };
    let fill = if enabled && response.is_pointer_button_down_on() {
        mix(base, Color32::BLACK, 0.08)
    } else {
        mix(base, hover, t)
    };
    ui.painter().rect_filled(rect, R_CHIP, fill);
    if !selected {
        let border = if enabled {
            p.border
        } else {
            mix(p.border, p.bg, 0.5)
        };
        ui.painter()
            .rect_stroke(rect, R_CHIP, Stroke::new(1.0_f32, border));
    }
    if enabled && response.has_focus() {
        ui.painter()
            .rect_stroke(rect.expand(2.0), R_CHIP + 2.0, Stroke::new(1.5_f32, p.text));
    }
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Üst sekme. Alt çizgi uygulama katmanında kaydırılır.
pub fn tab(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let p = theme::palette_of(ui);
    let font = theme::font_medium(13.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), p.text)
        .size()
        .x;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(text_width + 10.0, 32.0), Sense::click());
    let hovered = response.hovered();
    let color = if selected || hovered { p.text } else { p.muted };
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect.shrink(2.0), R_CHIP, Stroke::new(1.5_f32, p.text));
    }
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Aç/kapa anahtarı. Tıklama değeri çevirir.
pub fn toggle(ui: &mut Ui, value: &mut bool) -> Response {
    let p = theme::palette_of(ui);
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(42.0, 24.0), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("on"), *value, 0.12);
    ui.painter()
        .rect_filled(rect, 12.0, mix(p.track, p.accent, t));
    let knob_x = rect.left() + 12.0 + 18.0 * t;
    let knob = if p.dark {
        Color32::from_rgb(236, 239, 243)
    } else {
        Color32::WHITE
    };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 8.0, knob);
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect.expand(2.0), 14.0, Stroke::new(1.5_f32, p.text));
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// 3 px ilerleme çizgisi; değer 0–1.
pub fn progress_line(ui: &mut Ui, value: f32, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 3.0), Sense::hover());
    ui.painter().rect_filled(rect, 1.5, palette.track);
    let value = value.clamp(0.0, 1.0);
    if value > 0.0 {
        let filled = egui::Rect::from_min_size(rect.min, Vec2::new(width * value, 3.0));
        ui.painter().rect_filled(filled, 1.5, palette.accent);
    }
}

/// İnce ayırıcı.
pub fn separator(ui: &mut Ui) {
    let p = theme::palette_of(ui);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
}

/// Metni `max_w` içine sığdıran en büyük punto; `min_size` altına inmez.
pub fn fit_font(
    ctx: &egui::Context,
    text: &str,
    max_w: f32,
    max_size: f32,
    min_size: f32,
    family: FontFamily,
) -> FontId {
    let mut size = max_size;
    while size > min_size {
        let font = FontId::new(size, family.clone());
        let width = ctx.fonts(|f| {
            f.layout_no_wrap(text.to_owned(), font, Color32::WHITE)
                .size()
                .x
        });
        if width <= max_w {
            return FontId::new(size, family);
        }
        size -= 2.0;
    }
    FontId::new(min_size, family)
}
