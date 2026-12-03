#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;

use crate::config::Store;

mod app;
mod clock;
mod config;
mod model;
mod sound;
mod theme;
mod widgets;
mod win;

fn main() -> eframe::Result {
    let store = Store::new();
    let cfg = store.load();

    let mut size = cfg.window;
    if size[0] < 400.0 || size[1] < 520.0 {
        size = [420.0, 640.0];
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([400.0, 520.0])
            .with_title("Cloq")
            .with_icon(win::icon_data()),
        ..Default::default()
    };

    eframe::run_native(
        "Cloq",
        options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc, store, cfg)))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "barlow".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/Barlow-Regular.ttf")),
    );
    fonts.font_data.insert(
        "barlow-medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/Barlow-Medium.ttf")),
    );
    fonts.font_data.insert(
        "barlow-semibold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/Barlow-SemiBold.ttf")),
    );
    fonts.font_data.insert(
        "plex-mono".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/IBMPlexMono-Medium.ttf")),
    );
    fonts.font_data.insert(
        "plex-mono-semibold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/IBMPlexMono-SemiBold.ttf")),
    );

    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "barlow".to_owned());
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .insert(0, "plex-mono".to_owned());

    fonts.families.insert(
        egui::FontFamily::Name("medium".into()),
        vec!["barlow-medium".to_owned(), "barlow".to_owned()],
    );
    fonts.families.insert(
        egui::FontFamily::Name("semibold".into()),
        vec!["barlow-semibold".to_owned(), "barlow".to_owned()],
    );
    fonts.families.insert(
        egui::FontFamily::Name("mono-semibold".into()),
        vec!["plex-mono-semibold".to_owned(), "plex-mono".to_owned()],
    );

    ctx.set_fonts(fonts);
}
