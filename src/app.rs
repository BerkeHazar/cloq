use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, Key, Layout, Rect, RichText, Sense, Stroke, Vec2,
};

use crate::clock;
use crate::config::{Config, Store};
use crate::model::{
    format_countdown, format_stopwatch, Countdown, Mode, PomoPhase, PomoSettings, Pomodoro,
    Stopwatch, POMODORO_MAX_ROUNDS, POMODORO_MAX_SHORT_SECS, POMODORO_MAX_WORK_SECS,
};
use crate::sound;
use crate::theme::{self, Palette, Theme};
use crate::widgets;
use crate::win;

const MAX_COLUMN: f32 = 720.0;
const MAX_COLUMN_FULLSCREEN: f32 = 1200.0;
const MARGIN: f32 = 24.0;

pub struct App {
    store: Store,
    cfg: Config,
    stopwatch: Stopwatch,
    countdown: Countdown,
    pomodoro: Pomodoro,
    settings_open: bool,
    countdown_edit: Option<String>,
    countdown_edit_focus: bool,
    titlebar_dark: Option<bool>,
    applied_on_top: Option<bool>,
    toast: Option<(String, Instant)>,
    window_pending: Option<Instant>,
    save_ok: bool,
    save_attempted: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, store: Store, mut cfg: Config) -> Self {
        let countdown = Countdown::new(cfg.countdown_secs);
        cfg.countdown_secs = countdown.duration().as_secs();

        let pomodoro_settings = PomoSettings::new(
            cfg.pomodoro_work_secs,
            cfg.pomodoro_short_secs,
            cfg.pomodoro_long_secs,
            cfg.pomodoro_rounds,
        );
        cfg.pomodoro_work_secs = pomodoro_settings.work_secs;
        cfg.pomodoro_short_secs = pomodoro_settings.short_secs;
        cfg.pomodoro_long_secs = pomodoro_settings.long_secs;
        cfg.pomodoro_rounds = pomodoro_settings.rounds;

        theme::apply(&cc.egui_ctx, cfg.theme);

        Self {
            store,
            cfg,
            stopwatch: Stopwatch::new(),
            countdown,
            pomodoro: Pomodoro::new(pomodoro_settings),
            settings_open: false,
            countdown_edit: None,
            countdown_edit_focus: false,
            titlebar_dark: None,
            applied_on_top: None,
            toast: None,
            window_pending: None,
            save_ok: true,
            save_attempted: false,
        }
    }

    // ------------------------------------------------------------- durum

    fn persist(&mut self) {
        self.save_ok = self.store.save(&self.cfg);
        self.save_attempted = true;
    }

    fn set_mode(&mut self, mode: Mode) {
        self.countdown_edit = None;
        self.countdown_edit_focus = false;
        if self.cfg.mode != mode {
            self.cfg.mode = mode;
            self.persist();
        }
    }

    fn set_theme(&mut self, theme: Theme, ctx: &egui::Context) {
        if self.cfg.theme != theme {
            self.cfg.theme = theme;
            theme::apply(ctx, theme);
            ctx.request_repaint();
            self.persist();
        }
    }

    fn toast(&mut self, message: &str) {
        self.toast = Some((message.to_owned(), Instant::now()));
    }

    fn toast_message(&self) -> Option<String> {
        self.toast
            .as_ref()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(2))
            .map(|(message, _)| message.clone())
    }

    fn reset_current(&mut self) {
        match self.cfg.mode {
            Mode::Stopwatch => self.stopwatch.reset(),
            Mode::Countdown => {
                self.countdown.reset();
                self.toast = None;
            }
            Mode::Pomodoro => {
                self.pomodoro.reset();
                self.toast = None;
            }
            Mode::Clock => {}
        }
    }

    fn copy_laps(&mut self, ctx: &egui::Context) {
        if self.stopwatch.laps().is_empty() {
            return;
        }
        let mut out = String::from("tur\ttur süresi\ttoplam\n");
        for (i, (split, total)) in self.stopwatch.laps().iter().enumerate() {
            out.push_str(&format!(
                "{}\t{}\t{}\n",
                i + 1,
                format_stopwatch(*split),
                format_stopwatch(*total)
            ));
        }
        ctx.copy_text(out);
        self.toast("turlar kopyalandı");
    }

    fn copy_first_lap(&mut self, ctx: &egui::Context) {
        if let Some((split, _)) = self.stopwatch.laps().last() {
            ctx.copy_text(format_stopwatch(*split));
            self.toast("tur süresi kopyalandı");
        }
    }

    // ------------------------------------------------------------ klavye

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        let fullscreen = is_fullscreen(ctx);

        if ctx.input(|i| i.key_pressed(Key::F11)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            ctx.request_repaint();
            return;
        }
        if self.countdown_edit.is_some() {
            if escape {
                self.countdown_edit = None;
                self.countdown_edit_focus = false;
            }
            return;
        }
        if self.settings_open {
            if escape {
                self.settings_open = false;
            }
            return;
        }
        if escape {
            if fullscreen {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                ctx.request_repaint();
            }
            return;
        }
        if ctx.wants_keyboard_input() {
            return;
        }

        let (k1, k2, k3, k4, space, r, l, c, a) = ctx.input(|i| {
            (
                i.key_pressed(Key::Num1),
                i.key_pressed(Key::Num2),
                i.key_pressed(Key::Num3),
                i.key_pressed(Key::Num4),
                i.key_pressed(Key::Space),
                i.key_pressed(Key::R),
                i.key_pressed(Key::L),
                i.key_pressed(Key::C),
                i.key_pressed(Key::A),
            )
        });

        if k1 {
            self.set_mode(Mode::Clock);
        }
        if k2 {
            self.set_mode(Mode::Stopwatch);
        }
        if k3 {
            self.set_mode(Mode::Countdown);
        }
        if k4 {
            self.set_mode(Mode::Pomodoro);
        }

        match self.cfg.mode {
            Mode::Clock => {}
            Mode::Stopwatch => {
                if space {
                    self.stopwatch.toggle();
                }
                if l {
                    self.stopwatch.lap();
                }
                if c {
                    self.copy_first_lap(ctx);
                }
            }
            Mode::Countdown => {
                if space {
                    self.countdown.toggle();
                }
            }
            Mode::Pomodoro => {
                if space {
                    self.pomodoro.toggle();
                }
                if a {
                    self.pomodoro.skip();
                }
            }
        }

        if r {
            self.reset_current();
        }
    }

    // ----------------------------------------------------------- pencere

    fn sync_window(&mut self, ctx: &egui::Context) {
        let dark = self.cfg.theme == Theme::Dark;
        if self.titlebar_dark != Some(dark) && win::set_titlebar_dark(dark) {
            self.titlebar_dark = Some(dark);
        }

        if self.applied_on_top != Some(self.cfg.always_on_top) {
            let level = if self.cfg.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            self.applied_on_top = Some(self.cfg.always_on_top);
        }
    }

    fn track_window_size(&mut self, ctx: &egui::Context) {
        let fullscreen = is_fullscreen(ctx);
        let maximized = ctx.input(|i| i.viewport().maximized) == Some(true);
        let monitor = ctx.input(|i| i.viewport().monitor_size);
        if let Some(rect) = ctx.input(|i| i.viewport().inner_rect) {
            let size = rect.size();
            let sane = size.x >= 300.0 && size.y >= 420.0 && size.x <= 6000.0 && size.y <= 6000.0;
            // Tam ekrana geçiş karesinde bayrak henüz gelmemiş olabilir; ekranı
            // kaplayan boyutu hiçbir durumda pencere boyu olarak kaydetme.
            let covers_monitor = monitor
                .map(|m| size.x + 4.0 >= m.x && size.y + 4.0 >= m.y)
                .unwrap_or(false);
            if sane
                && !maximized
                && !fullscreen
                && !covers_monitor
                && ((size.x - self.cfg.window[0]).abs() > 0.5
                    || (size.y - self.cfg.window[1]).abs() > 0.5)
            {
                self.cfg.window = [size.x, size.y];
                self.window_pending = Some(Instant::now());
            }
        }
        if let Some(started) = self.window_pending {
            if started.elapsed() >= Duration::from_secs(2) {
                self.window_pending = None;
                self.persist();
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if self.countdown.take_finished() {
            if self.cfg.sound {
                sound::alarm();
            }
            self.toast("süre doldu");
        }
        if let Some(phase) = self.pomodoro.update() {
            if self.cfg.sound {
                sound::alarm();
            }
            let message = match phase {
                PomoPhase::Work => "mola bitti · yeni tura hazır".to_owned(),
                PomoPhase::ShortBreak => "çalışma bitti · kısa mola".to_owned(),
                PomoPhase::LongBreak => {
                    format!("{} tur bitti · uzun mola", self.pomodoro.settings().rounds)
                }
            };
            self.toast(&message);
        }
        if self.stopwatch.running() || self.countdown.running() || self.pomodoro.running() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        if self.cfg.mode == Mode::Clock {
            let wait = 1000_u64
                .saturating_sub(u64::from(clock::local_time().millisecond))
                .max(1);
            ctx.request_repaint_after(Duration::from_millis(wait));
        }
    }

    // ---------------------------------------------------------- çizim

    fn column(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        if self.settings_open {
            self.countdown_edit = None;
            self.countdown_edit_focus = false;
            self.settings_ui(ui, p, ctx);
            return;
        }
        self.header(ui, p, ctx);
        ui.add_space(10.0);
        match self.cfg.mode {
            Mode::Clock => self.clock_ui(ui, p, ctx),
            Mode::Stopwatch => self.stopwatch_ui(ui, p, ctx),
            Mode::Countdown => self.countdown_ui(ui, p, ctx),
            Mode::Pomodoro => self.pomodoro_ui(ui, p, ctx),
        }
    }

    fn header(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let tabs = [
                (Mode::Clock, "Saat"),
                (Mode::Stopwatch, "Kronometre"),
                (Mode::Countdown, "Geri sayım"),
                (Mode::Pomodoro, "Pomodoro"),
            ];
            let mut rects: Vec<Rect> = Vec::with_capacity(4);
            for (mode, label) in tabs {
                let response = widgets::tab(ui, label, self.cfg.mode == mode);
                rects.push(response.rect);
                if response.clicked() {
                    self.set_mode(mode);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::ghost_button(ui, "Ayarlar", true).clicked() {
                    self.settings_open = true;
                }
            });

            let index = match self.cfg.mode {
                Mode::Clock => 0,
                Mode::Stopwatch => 1,
                Mode::Countdown => 2,
                Mode::Pomodoro => 3,
            };
            let target = rects[index];
            let x =
                ctx.animate_value_with_time(egui::Id::new("tab_underline_x"), target.left(), 0.16);
            let width =
                ctx.animate_value_with_time(egui::Id::new("tab_underline_w"), target.width(), 0.16);
            let line =
                Rect::from_min_size(egui::pos2(x, target.bottom() - 1.0), Vec2::new(width, 2.0));
            ui.painter().rect_filled(line, 1.0, p.accent);
        });
    }

    fn hero(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        text: &str,
        color: Color32,
    ) -> egui::Response {
        let max_w = ui.available_width() - 4.0;
        // Geniş pencerede sayı da büyüsün; tam ekranda üst sınır yükselir.
        let cap = if is_fullscreen(ctx) { 240.0 } else { 168.0 };
        let max_size = (max_w * 0.20).clamp(88.0, cap);
        let font = widgets::fit_font(
            ctx,
            text,
            max_w,
            max_size,
            40.0,
            FontFamily::Name("mono-semibold".into()),
        );
        ui.add(egui::Label::new(RichText::new(text).font(font).color(color)).sense(Sense::click()))
    }

    /// Geri sayım dururken büyük süreye tıklanınca açılan büyük düzenleme alanı.
    fn countdown_edit_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let max_w = (ui.available_width() - 4.0).max(120.0);
        let cap = if is_fullscreen(ctx) { 240.0 } else { 168.0 };
        let max_size = (max_w * 0.20).clamp(88.0, cap);
        let reference = format_countdown(self.countdown.duration());
        let font = widgets::fit_font(
            ctx,
            &reference,
            max_w,
            max_size,
            40.0,
            FontFamily::Name("mono-semibold".into()),
        );

        let id = egui::Id::new("countdown_edit_field");
        let mut buffer = self
            .countdown_edit
            .take()
            .unwrap_or_else(|| reference.clone());
        let mut focus = self.countdown_edit_focus;
        let mut commit = false;
        let mut cancel = false;

        let mut style = ui.style().as_ref().clone();
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
        ] {
            widget.rounding = egui::Rounding::same(10.0);
        }
        style.visuals.extreme_bg_color = p.surface;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.muted);
        style.visuals.selection.bg_fill = p.accent.gamma_multiply(0.30);
        style.visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

        ui.vertical_centered(|ui| {
            ui.set_style(style);
            let response = ui.add(
                egui::TextEdit::singleline(&mut buffer)
                    .id(id)
                    .font(font)
                    .text_color(p.text)
                    .horizontal_align(Align::Center)
                    .vertical_align(Align::Center)
                    .desired_width(max_w)
                    .margin(egui::Margin::symmetric(20.0, 0.0))
                    .frame(true),
            );

            if focus {
                response.request_focus();
                if let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), id) {
                    let end = egui::text::CCursor::new(buffer.chars().count());
                    state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            end,
                        )));
                    state.store(ui.ctx(), id);
                }
                focus = false;
            }

            if ui.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            } else if response.lost_focus()
                || (response.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
            {
                commit = true;
            }
        });

        self.countdown_edit_focus = false;
        if cancel {
            self.countdown_edit = None;
            return;
        }
        if commit {
            self.countdown_edit = None;
            match crate::model::parse_countdown_input(&buffer) {
                Some(secs) => {
                    self.countdown.set_duration(secs);
                    self.cfg.countdown_secs = self.countdown.duration().as_secs();
                    self.persist();
                    self.toast = None;
                }
                None => self.toast("geçersiz süre"),
            }
            return;
        }
        self.countdown_edit = Some(buffer);
    }

    /// Yalnızca olay bildirimi (ör. süre doldu) varsa alt satırı çizer.
    fn footer(ui: &mut egui::Ui, p: &Palette, toast: Option<&str>) {
        let Some(message) = toast else {
            return;
        };
        ui.add_space((ui.available_height() - 30.0).max(8.0));
        widgets::separator(ui);
        ui.add_space(8.0);
        ui.label(RichText::new(message).size(13.0).color(p.accent));
    }

    fn cell(ui: &mut egui::Ui, text: &str, width: f32, font: egui::FontId, color: Color32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
        ui.painter().text(
            egui::pos2(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            text,
            font,
            color,
        );
    }

    // ------------------------------------------------------ kronometre

    fn stopwatch_ui(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        ui.add_space((ui.available_height() * 0.05).clamp(16.0, 56.0));
        let elapsed = self.stopwatch.elapsed();
        let text = format_stopwatch(elapsed);
        ui.vertical_centered(|ui| self.hero(ui, ctx, &text, p.text));
        ui.add_space(20.0);
        let laps = self.stopwatch.laps().len();

        let primary = if self.stopwatch.running() {
            "Duraklat"
        } else if elapsed.is_zero() {
            "Başlat"
        } else {
            "Devam et"
        };
        if widgets::primary_button(ui, primary, true).clicked() {
            self.stopwatch.toggle();
        }

        ui.add_space(8.0);
        let gap = ui.spacing().item_spacing.x;
        let button_w = ((ui.available_width() - gap) * 0.5).max(60.0);
        ui.horizontal(|ui| {
            let lap_enabled = !elapsed.is_zero();
            if widgets::secondary_button_w(ui, "Tur", lap_enabled, button_w).clicked() {
                self.stopwatch.lap();
            }
            let reset_enabled = !elapsed.is_zero() || laps > 0;
            if widgets::secondary_button_w(ui, "Sıfırla", reset_enabled, button_w).clicked() {
                self.stopwatch.reset();
            }
        });

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("turlar").size(13.0).color(p.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::ghost_button(ui, "kopyala", laps > 0).clicked() {
                    self.copy_laps(ctx);
                }
            });
        });

        let avail = ui.available_width();
        let index_w = 34.0;
        let column_w = ((avail - index_w - 16.0) * 0.5).max(50.0);
        ui.horizontal(|ui| {
            Self::cell(ui, "tur", index_w, theme::font_mono(13.0), p.muted);
            Self::cell(ui, "tur süresi", column_w, theme::font_mono(13.0), p.muted);
            Self::cell(ui, "toplam", column_w, theme::font_mono(13.0), p.muted);
        });
        widgets::separator(ui);

        let list_height = (ui.available_height() - 44.0).max(80.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(list_height)
            .show(ui, |ui| {
                if self.stopwatch.laps().is_empty() {
                    ui.add_space(10.0);
                    ui.label(RichText::new("henüz tur yok").size(13.0).color(p.muted));
                    return;
                }
                let best = self.stopwatch.best_lap();
                let worst = self.stopwatch.worst_lap();
                for (i, (split, total)) in self.stopwatch.laps().iter().enumerate().rev() {
                    let split_color = if Some(i) == best {
                        p.accent
                    } else if Some(i) == worst {
                        p.muted
                    } else {
                        p.text
                    };
                    let index_color = if Some(i) == best { p.accent } else { p.muted };
                    ui.horizontal(|ui| {
                        Self::cell(
                            ui,
                            &format!("{:02}", i + 1),
                            index_w,
                            theme::font_mono(13.0),
                            index_color,
                        );
                        Self::cell(
                            ui,
                            &format_stopwatch(*split),
                            column_w,
                            theme::font_mono_semibold(14.0),
                            split_color,
                        );
                        Self::cell(
                            ui,
                            &format_stopwatch(*total),
                            column_w,
                            theme::font_mono(13.0),
                            p.muted,
                        );
                    });
                }
            });

        let toast = self.toast_message();
        Self::footer(ui, p, toast.as_deref());
    }

    // ------------------------------------------------------- geri sayım

    fn countdown_ui(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        ui.add_space((ui.available_height() * 0.05).clamp(16.0, 56.0));
        let remaining = self.countdown.remaining();
        let finished = self.countdown.finished();
        let running = self.countdown.running();
        let urgent = running && remaining <= Duration::from_secs(10);
        let text = format_countdown(remaining);
        let color = if finished || urgent { p.accent } else { p.text };
        if self.countdown_edit.is_some() && !running {
            self.countdown_edit_ui(ui, ctx, p);
        } else {
            self.countdown_edit = None;
            self.countdown_edit_focus = false;
            let response = ui
                .vertical_centered(|ui| self.hero(ui, ctx, &text, color))
                .inner;
            if !running {
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked() {
                    self.countdown_edit = Some(format_countdown(self.countdown.duration()));
                    self.countdown_edit_focus = true;
                    self.toast = None;
                    ctx.request_repaint();
                }
            }
        }

        ui.add_space(12.0);
        widgets::progress_line(ui, self.countdown.progress(), p);

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for minutes in [1_u64, 3, 5, 10, 25] {
                let secs = minutes * 60;
                let selected = self.countdown.duration() == Duration::from_secs(secs);
                let label = format!("{minutes} dk");
                if widgets::chip_enabled(ui, &label, selected, !running).clicked() {
                    self.countdown.set_duration(secs);
                    self.cfg.countdown_secs = secs;
                    self.persist();
                }
            }
        });

        ui.add_space(18.0);
        let primary = if finished {
            "Yeniden başlat"
        } else if running {
            "Duraklat"
        } else if remaining < self.countdown.duration() {
            "Devam et"
        } else {
            "Başlat"
        };
        if widgets::primary_button(ui, primary, true).clicked() {
            self.countdown.toggle();
        }

        ui.add_space(8.0);
        let gap = ui.spacing().item_spacing.x;
        let button_w = ((ui.available_width() - gap * 2.0) / 3.0).max(54.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button_w(
                ui,
                "Sıfırla",
                !remaining.is_zero() || finished,
                button_w,
            )
            .clicked()
            {
                self.countdown.reset();
                self.toast = None;
            }
            if widgets::secondary_button_w(ui, "−1 dk", !running, button_w).clicked() {
                let secs = self
                    .countdown
                    .duration()
                    .as_secs()
                    .saturating_sub(60)
                    .max(60);
                self.countdown.set_duration(secs);
                self.cfg.countdown_secs = self.countdown.duration().as_secs();
                self.persist();
            }
            if widgets::secondary_button_w(ui, "+1 dk", !running, button_w).clicked() {
                let secs = (self.countdown.duration().as_secs() + 60)
                    .min(crate::model::MAX_COUNTDOWN_SECS);
                self.countdown.set_duration(secs);
                self.cfg.countdown_secs = self.countdown.duration().as_secs();
                self.persist();
            }
        });

        let toast = self.toast_message();
        Self::footer(ui, p, toast.as_deref());
    }

    // ------------------------------------------------------------- saat

    fn clock_ui(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        let now = clock::local_time();

        ui.add_space((ui.available_height() * 0.10).clamp(24.0, 110.0));
        let time = clock::format_time(&now);
        ui.vertical_centered(|ui| self.hero(ui, ctx, &time, p.text));

        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(clock::format_date(&now))
                    .size(13.0)
                    .color(p.muted),
            );
        });

        ui.add_space(14.0);
        widgets::progress_line(ui, clock::second_fraction(&now), p);

        let toast = self.toast_message();
        Self::footer(ui, p, toast.as_deref());
    }

    // ----------------------------------------------------------- pomodoro

    fn pomodoro_ui(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        ui.add_space((ui.available_height() * 0.05).clamp(16.0, 56.0));
        let phase = self.pomodoro.phase();
        let running = self.pomodoro.running();
        let remaining = self.pomodoro.remaining();
        let rounds = self.pomodoro.settings().rounds;
        let text = format_countdown(remaining);
        let color = if phase.is_work() { p.text } else { p.accent };
        ui.vertical_centered(|ui| self.hero(ui, ctx, &text, color));

        let (status, status_color) = match phase {
            PomoPhase::Work => (
                format!("çalışma · tur {}/{}", self.pomodoro.round(), rounds),
                p.muted,
            ),
            PomoPhase::ShortBreak => (
                format!("kısa mola · {}/{} tur bitti", self.pomodoro.round(), rounds),
                p.accent,
            ),
            PomoPhase::LongBreak => (format!("uzun mola · {rounds}/{rounds} tur bitti"), p.accent),
        };
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(status).size(13.0).color(status_color));
        });

        ui.add_space(8.0);
        widgets::progress_line(ui, self.pomodoro.progress(), p);

        ui.add_space(20.0);
        let primary = if running {
            "Duraklat"
        } else if remaining < self.pomodoro.duration() {
            "Devam et"
        } else {
            "Başlat"
        };
        if widgets::primary_button(ui, primary, true).clicked() {
            self.pomodoro.toggle();
        }

        ui.add_space(8.0);
        let gap = ui.spacing().item_spacing.x;
        let button_w = ((ui.available_width() - gap) * 0.5).max(60.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button_w(ui, "Atla", true, button_w).clicked() {
                self.pomodoro.skip();
            }
            let reset_enabled =
                running || self.pomodoro.completed() > 0 || remaining < self.pomodoro.duration();
            if widgets::secondary_button_w(ui, "Sıfırla", reset_enabled, button_w).clicked() {
                self.pomodoro.reset();
                self.toast = None;
            }
        });

        let toast = self.toast_message();
        Self::footer(ui, p, toast.as_deref());
    }

    // ---------------------------------------------------------- ayarlar

    fn settings_ui(&mut self, ui: &mut egui::Ui, p: &Palette, ctx: &egui::Context) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Ayarlar")
                    .font(theme::font_semibold(20.0))
                    .color(p.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::ghost_button(ui, "kapat", true).clicked() {
                    self.settings_open = false;
                }
            });
        });
        ui.add_space(12.0);
        widgets::separator(ui);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(16.0);
                section(ui, p, "Görünüm");
                setting_row(ui, p, "Tema", |ui| {
                    if widgets::chip(ui, "Koyu", self.cfg.theme == Theme::Dark).clicked() {
                        self.set_theme(Theme::Dark, ctx);
                    }
                    if widgets::chip(ui, "Açık", self.cfg.theme == Theme::Light).clicked() {
                        self.set_theme(Theme::Light, ctx);
                    }
                });

                divider(ui);
                section(ui, p, "Davranış");

                let mut sound_on = self.cfg.sound;
                setting_row(ui, p, "Ses", |ui| {
                    widgets::toggle(ui, &mut sound_on);
                });
                if sound_on != self.cfg.sound {
                    self.cfg.sound = sound_on;
                    self.persist();
                }

                let mut on_top = self.cfg.always_on_top;
                setting_row(ui, p, "Her zaman üstte", |ui| {
                    widgets::toggle(ui, &mut on_top);
                });
                if on_top != self.cfg.always_on_top {
                    self.cfg.always_on_top = on_top;
                    self.persist();
                }

                let mut fullscreen = is_fullscreen(ctx);
                setting_row(ui, p, "Tam ekran", |ui| {
                    widgets::toggle(ui, &mut fullscreen);
                });
                if fullscreen != is_fullscreen(ctx) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fullscreen));
                    ctx.request_repaint();
                }

                divider(ui);
                section(ui, p, "Geri sayım");

                let running = self.countdown.running();
                let mut minutes = (self.countdown.duration().as_secs() / 60).max(1);
                let mut minutes_changed = false;
                setting_row(ui, p, "Süre", |ui| {
                    minutes_changed =
                        widgets::number_field(ui, &mut minutes, 1, 120, " dk", !running, 120.0)
                            .changed();
                });
                if minutes_changed {
                    let secs = minutes * 60;
                    self.cfg.countdown_secs = secs;
                    if !running {
                        self.countdown.set_duration(secs);
                    }
                    self.persist();
                }

                divider(ui);
                section(ui, p, "Pomodoro");

                let mut work_min = self.cfg.pomodoro_work_secs / 60;
                let mut short_min = self.cfg.pomodoro_short_secs / 60;
                let mut long_min = self.cfg.pomodoro_long_secs / 60;
                let mut rounds = u64::from(self.cfg.pomodoro_rounds);
                let mut pomo_changed = false;

                setting_row(ui, p, "Çalışma", |ui| {
                    pomo_changed |= widgets::number_field(
                        ui,
                        &mut work_min,
                        1,
                        POMODORO_MAX_WORK_SECS / 60,
                        " dk",
                        true,
                        120.0,
                    )
                    .changed();
                });
                setting_row(ui, p, "Kısa mola", |ui| {
                    pomo_changed |= widgets::number_field(
                        ui,
                        &mut short_min,
                        1,
                        POMODORO_MAX_SHORT_SECS / 60,
                        " dk",
                        true,
                        120.0,
                    )
                    .changed();
                });
                setting_row(ui, p, "Uzun mola", |ui| {
                    pomo_changed |= widgets::number_field(
                        ui,
                        &mut long_min,
                        1,
                        POMODORO_MAX_WORK_SECS / 60,
                        " dk",
                        true,
                        120.0,
                    )
                    .changed();
                });
                setting_row(ui, p, "Tur sayısı", |ui| {
                    pomo_changed |= widgets::number_field(
                        ui,
                        &mut rounds,
                        1,
                        u64::from(POMODORO_MAX_ROUNDS),
                        "",
                        true,
                        120.0,
                    )
                    .changed();
                });

                if pomo_changed {
                    let settings = PomoSettings::new(
                        work_min * 60,
                        short_min * 60,
                        long_min * 60,
                        rounds as u32,
                    );
                    self.cfg.pomodoro_work_secs = settings.work_secs;
                    self.cfg.pomodoro_short_secs = settings.short_secs;
                    self.cfg.pomodoro_long_secs = settings.long_secs;
                    self.cfg.pomodoro_rounds = settings.rounds;
                    self.pomodoro.set_settings(settings);
                    self.toast = None;
                    self.persist();
                }

                ui.add_space(16.0);
                if self.save_attempted && !self.save_ok {
                    ui.label(
                        RichText::new("Ayarlar kaydedilemedi.")
                            .size(13.0)
                            .color(p.accent),
                    );
                }
                ui.add_space(20.0);
            });
    }
}

fn section(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::font_medium(13.0))
            .color(p.muted),
    );
    ui.add_space(4.0);
}

/// Etiket solda, kontrol sağda; 38 px yüksekliğinde ferah satır.
fn setting_row(ui: &mut egui::Ui, p: &Palette, label: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(38.0);
        ui.label(RichText::new(label).size(14.0).color(p.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| control(ui));
    });
    ui.add_space(8.0);
}

fn divider(ui: &mut egui::Ui) {
    ui.add_space(12.0);
    widgets::separator(ui);
    ui.add_space(14.0);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keys(ctx);
        self.tick(ctx);
        self.sync_window(ctx);
        self.track_window_size(ctx);

        let p = self.cfg.theme.palette();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::same(MARGIN)),
            )
            .show(ctx, |ui| {
                let full_width = ui.available_width();
                let max_column = if is_fullscreen(ctx) {
                    MAX_COLUMN_FULLSCREEN
                } else {
                    MAX_COLUMN
                };
                let column_width = full_width.min(max_column);
                let pad = ((full_width - column_width) * 0.5).max(0.0);
                // `horizontal_top` alt ui'ya tam yüksekliği verir; `horizontal`
                // yalnızca etkileşim yüksekliği (34 px) kadar yer ayırırdı.
                ui.horizontal_top(|ui| {
                    ui.add_space(pad);
                    ui.allocate_ui_with_layout(
                        Vec2::new(column_width, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(column_width);
                            self.column(ui, &p, ctx);
                        },
                    );
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist();
    }
}

fn is_fullscreen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen).unwrap_or(false)
}
