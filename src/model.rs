use std::time::{Duration, Instant};

pub const MAX_COUNTDOWN_SECS: u64 = 86_399;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Clock,
    Stopwatch,
    // Eski sürümlerdeki artan sayaç kaldırıldı; o ayar geri sayıma düşer.
    #[serde(alias = "counter")]
    Countdown,
    Pomodoro,
}

// ---------------------------------------------------------------- formatting

/// `01:05.43`, bir saati geçince `1:01:01.00`. Kırpar.
pub fn format_stopwatch(d: Duration) -> String {
    let total_cs = (d.as_millis() / 10).min(u64::MAX as u128) as u64;
    let cs = total_cs % 100;
    let total_secs = total_cs / 100;
    let s = total_secs % 60;
    let m = (total_secs / 60) % 60;
    let h = total_secs / 3_600;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{cs:02}")
    } else {
        format!("{m:02}:{s:02}.{cs:02}")
    }
}

/// `05:00`, bir saati geçince `1:00:00`. Yukarı yuvarlar, böylece 0'a inene
/// kadar 00:00 görünmez.
pub fn format_countdown(d: Duration) -> String {
    let secs = d
        .as_secs()
        .saturating_add(if d.subsec_nanos() > 0 { 1 } else { 0 });
    let s = secs % 60;
    let m = (secs / 60) % 60;
    let h = secs / 3_600;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Kullanıcının yazdığı süreyi saniyeye çevirir.
///
/// `12` → 12 dakika, `12:30` → 12 dakika 30 saniye, `1:02:03` → saat.
/// Değer 1 saniye ile [`MAX_COUNTDOWN_SECS`] arasına sıkıştırılır.
pub fn parse_countdown_input(input: &str) -> Option<u64> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    if text.contains(':') {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() > 3 {
            return None;
        }
        let mut total: u64 = 0;
        for (index, part) in parts.iter().enumerate() {
            let value: u64 = part.trim().parse().ok()?;
            let unit = match parts.len() - index {
                3 => 3_600,
                2 => 60,
                _ => 1,
            };
            total = total.checked_add(value.checked_mul(unit)?)?;
        }
        Some(total.clamp(1, MAX_COUNTDOWN_SECS))
    } else {
        let minutes: u64 = text.parse().ok()?;
        Some(minutes.saturating_mul(60).clamp(60, MAX_COUNTDOWN_SECS))
    }
}

// ----------------------------------------------------------------- stopwatch

#[derive(Debug, Clone)]
pub struct Stopwatch {
    accumulated: Duration,
    started: Option<Instant>,
    laps: Vec<(Duration, Duration)>,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self {
            accumulated: Duration::ZERO,
            started: None,
            laps: Vec::new(),
        }
    }

    pub fn toggle(&mut self) {
        self.toggle_at(Instant::now());
    }

    pub fn toggle_at(&mut self, now: Instant) {
        if let Some(start) = self.started.take() {
            self.accumulated = self
                .accumulated
                .saturating_add(now.saturating_duration_since(start));
        } else {
            self.started = Some(now);
        }
    }

    pub fn reset(&mut self) {
        self.accumulated = Duration::ZERO;
        self.started = None;
        self.laps.clear();
    }

    pub fn lap(&mut self) {
        self.lap_at(Instant::now());
    }

    pub fn lap_at(&mut self, now: Instant) {
        let total = self.elapsed_at(now);
        if total.is_zero() {
            return;
        }
        let last = self.laps.last().map(|(_, t)| *t).unwrap_or(Duration::ZERO);
        self.laps.push((total.saturating_sub(last), total));
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed_at(Instant::now())
    }

    pub fn elapsed_at(&self, now: Instant) -> Duration {
        match self.started {
            Some(start) => self
                .accumulated
                .saturating_add(now.saturating_duration_since(start)),
            None => self.accumulated,
        }
    }

    pub fn laps(&self) -> &[(Duration, Duration)] {
        &self.laps
    }

    pub fn best_lap(&self) -> Option<usize> {
        self.laps
            .iter()
            .enumerate()
            .min_by_key(|(_, (split, _))| *split)
            .map(|(i, _)| i)
    }

    pub fn worst_lap(&self) -> Option<usize> {
        self.laps
            .iter()
            .enumerate()
            .max_by_key(|(_, (split, _))| *split)
            .map(|(i, _)| i)
    }

    pub fn running(&self) -> bool {
        self.started.is_some()
    }
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self::new()
    }
}

// ----------------------------------------------------------------- countdown

#[derive(Debug, Clone)]
pub struct Countdown {
    duration: Duration,
    remaining_at_pause: Duration,
    started: Option<Instant>,
    finished: bool,
}

impl Countdown {
    pub fn new(secs: u64) -> Self {
        let duration = Duration::from_secs(secs.clamp(1, MAX_COUNTDOWN_SECS));
        Self {
            duration,
            remaining_at_pause: duration,
            started: None,
            finished: false,
        }
    }

    pub fn toggle(&mut self) {
        self.toggle_at(Instant::now());
    }

    pub fn toggle_at(&mut self, now: Instant) {
        if self.finished {
            self.started = Some(now);
            self.remaining_at_pause = self.duration;
            self.finished = false;
        } else if let Some(start) = self.started.take() {
            self.remaining_at_pause = self
                .remaining_at_pause
                .saturating_sub(now.saturating_duration_since(start));
        } else {
            self.started = Some(now);
        }
    }

    pub fn reset(&mut self) {
        self.remaining_at_pause = self.duration;
        self.started = None;
        self.finished = false;
    }

    pub fn set_duration(&mut self, secs: u64) {
        if self.running() {
            return;
        }
        self.duration = Duration::from_secs(secs.clamp(1, MAX_COUNTDOWN_SECS));
        self.remaining_at_pause = self.duration;
        self.finished = false;
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }

    pub fn remaining(&self) -> Duration {
        self.remaining_at(Instant::now())
    }

    pub fn remaining_at(&self, now: Instant) -> Duration {
        match self.started {
            Some(start) => self
                .remaining_at_pause
                .saturating_sub(now.saturating_duration_since(start)),
            None => self.remaining_at_pause,
        }
    }

    /// Kalan sürenin toplam süreye oranı: 1 dolu, 0 bitmiş.
    pub fn progress(&self) -> f32 {
        let total = self.duration.as_secs_f64();
        if total == 0.0 {
            return 0.0;
        }
        (self.remaining().as_secs_f64() / total).clamp(0.0, 1.0) as f32
    }

    pub fn running(&self) -> bool {
        self.started.is_some()
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Süre bu karede 0'a indiyse bir kez `true` döner.
    pub fn take_finished(&mut self) -> bool {
        self.update_at(Instant::now())
    }

    pub fn update_at(&mut self, now: Instant) -> bool {
        if !self.running() || self.finished {
            return false;
        }
        let remaining = self.remaining_at(now);
        if remaining.is_zero() {
            self.started = None;
            self.remaining_at_pause = Duration::ZERO;
            self.finished = true;
            return true;
        }
        self.remaining_at_pause = remaining;
        self.started = Some(now);
        false
    }
}

// ------------------------------------------------------------------ pomodoro

pub const POMODORO_WORK_SECS: u64 = 25 * 60;
pub const POMODORO_SHORT_SECS: u64 = 5 * 60;
pub const POMODORO_LONG_SECS: u64 = 15 * 60;
pub const POMODORO_ROUNDS: u32 = 4;
pub const POMODORO_MIN_SECS: u64 = 60;
pub const POMODORO_MAX_WORK_SECS: u64 = 120 * 60;
pub const POMODORO_MAX_SHORT_SECS: u64 = 60 * 60;
pub const POMODORO_MAX_LONG_SECS: u64 = 120 * 60;
pub const POMODORO_MIN_ROUNDS: u32 = 1;
pub const POMODORO_MAX_ROUNDS: u32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomoPhase {
    Work,
    ShortBreak,
    LongBreak,
}

impl PomoPhase {
    pub fn is_work(self) -> bool {
        matches!(self, PomoPhase::Work)
    }
}

/// Ayarlardan değiştirilebilen pomodoro süreleri (saniye) ve tur sayısı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PomoSettings {
    pub work_secs: u64,
    pub short_secs: u64,
    pub long_secs: u64,
    pub rounds: u32,
}

impl PomoSettings {
    pub fn new(work_secs: u64, short_secs: u64, long_secs: u64, rounds: u32) -> Self {
        Self {
            work_secs: work_secs.clamp(POMODORO_MIN_SECS, POMODORO_MAX_WORK_SECS),
            short_secs: short_secs.clamp(POMODORO_MIN_SECS, POMODORO_MAX_SHORT_SECS),
            long_secs: long_secs.clamp(POMODORO_MIN_SECS, POMODORO_MAX_LONG_SECS),
            rounds: rounds.clamp(POMODORO_MIN_ROUNDS, POMODORO_MAX_ROUNDS),
        }
    }

    pub fn duration(&self, phase: PomoPhase) -> Duration {
        let secs = match phase {
            PomoPhase::Work => self.work_secs,
            PomoPhase::ShortBreak => self.short_secs,
            PomoPhase::LongBreak => self.long_secs,
        };
        Duration::from_secs(secs)
    }
}

impl Default for PomoSettings {
    fn default() -> Self {
        Self::new(
            POMODORO_WORK_SECS,
            POMODORO_SHORT_SECS,
            POMODORO_LONG_SECS,
            POMODORO_ROUNDS,
        )
    }
}

#[derive(Debug, Clone)]
pub struct Pomodoro {
    settings: PomoSettings,
    phase: PomoPhase,
    completed: u32,
    duration: Duration,
    remaining_at_pause: Duration,
    started: Option<Instant>,
}

impl Pomodoro {
    pub fn new(settings: PomoSettings) -> Self {
        let phase = PomoPhase::Work;
        let duration = settings.duration(phase);
        Self {
            settings,
            phase,
            completed: 0,
            duration,
            remaining_at_pause: duration,
            started: None,
        }
    }

    pub fn settings(&self) -> PomoSettings {
        self.settings
    }

    /// Süreler değiştiyse döngüyü baştan başlatır.
    pub fn set_settings(&mut self, settings: PomoSettings) {
        if settings != self.settings {
            self.settings = settings;
            self.reset();
        }
    }

    pub fn phase(&self) -> PomoPhase {
        self.phase
    }

    /// Bu döngüde tamamlanan çalışma turu (0..=tur sayısı).
    pub fn completed(&self) -> u32 {
        self.completed
    }

    /// Çalışırken sıradaki tur, molada tamamlanan son tur.
    pub fn round(&self) -> u32 {
        if self.phase.is_work() {
            (self.completed + 1).min(self.settings.rounds)
        } else {
            self.completed.max(1)
        }
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }

    pub fn remaining(&self) -> Duration {
        self.remaining_at(Instant::now())
    }

    pub fn remaining_at(&self, now: Instant) -> Duration {
        match self.started {
            Some(start) => self
                .remaining_at_pause
                .saturating_sub(now.saturating_duration_since(start)),
            None => self.remaining_at_pause,
        }
    }

    /// Kalan sürenin toplam süreye oranı: 1 dolu, 0 bitmiş.
    pub fn progress(&self) -> f32 {
        let total = self.duration.as_secs_f64();
        if total == 0.0 {
            return 0.0;
        }
        (self.remaining().as_secs_f64() / total).clamp(0.0, 1.0) as f32
    }

    pub fn running(&self) -> bool {
        self.started.is_some()
    }

    pub fn toggle(&mut self) {
        self.toggle_at(Instant::now());
    }

    pub fn toggle_at(&mut self, now: Instant) {
        if let Some(start) = self.started.take() {
            self.remaining_at_pause = self
                .remaining_at_pause
                .saturating_sub(now.saturating_duration_since(start));
        } else {
            self.started = Some(now);
        }
    }

    pub fn reset(&mut self) {
        self.phase = PomoPhase::Work;
        self.completed = 0;
        self.duration = self.settings.duration(self.phase);
        self.remaining_at_pause = self.duration;
        self.started = None;
    }

    /// Aşamayı elle atlar; yeni aşama duraklatılmış olarak bekler.
    pub fn skip(&mut self) {
        self.advance(None);
    }

    /// Süre bu karede bittiyse yeni aşamaya geçer ve onu döndürür.
    pub fn update(&mut self) -> Option<PomoPhase> {
        self.update_at(Instant::now())
    }

    pub fn update_at(&mut self, now: Instant) -> Option<PomoPhase> {
        if self.started.is_none() {
            return None;
        }
        let remaining = self.remaining_at(now);
        if !remaining.is_zero() {
            self.remaining_at_pause = remaining;
            self.started = Some(now);
            return None;
        }
        // Çalışma bitince mola kendiliğinden başlar; moladan sonra çalışma bekler.
        let auto_start = if self.phase.is_work() {
            Some(now)
        } else {
            None
        };
        self.advance(auto_start);
        Some(self.phase)
    }

    fn advance(&mut self, auto_start: Option<Instant>) {
        let rounds = self.settings.rounds;
        match self.phase {
            PomoPhase::Work => {
                self.completed = (self.completed + 1).min(rounds);
                self.phase = if self.completed >= rounds {
                    PomoPhase::LongBreak
                } else {
                    PomoPhase::ShortBreak
                };
            }
            PomoPhase::ShortBreak => {
                self.phase = PomoPhase::Work;
            }
            PomoPhase::LongBreak => {
                self.completed = 0;
                self.phase = PomoPhase::Work;
            }
        }
        self.duration = self.settings.duration(self.phase);
        self.remaining_at_pause = self.duration;
        self.started = auto_start;
    }
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self::new(PomoSettings::default())
    }
}

// --------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    #[test]
    fn stopwatch_formats_centiseconds() {
        assert_eq!(format_stopwatch(Duration::ZERO), "00:00.00");
        assert_eq!(format_stopwatch(ms(65_430)), "01:05.43");
        assert_eq!(format_stopwatch(ms(59_999)), "00:59.99");
        assert_eq!(format_stopwatch(Duration::from_secs(3_661)), "1:01:01.00");
    }

    #[test]
    fn countdown_formats_rounded_up() {
        assert_eq!(format_countdown(Duration::from_secs(300)), "05:00");
        assert_eq!(format_countdown(ms(299_200)), "05:00");
        assert_eq!(format_countdown(ms(299_000)), "04:59");
        assert_eq!(format_countdown(Duration::ZERO), "00:00");
        assert_eq!(format_countdown(Duration::from_secs(3_600)), "1:00:00");
    }

    #[test]
    fn stopwatch_counts_laps_and_finds_best_and_worst() {
        let base = Instant::now();
        let mut s = Stopwatch::new();
        s.toggle_at(base);
        assert!(s.running());
        assert_eq!(s.elapsed_at(base + ms(1_500)), ms(1_500));
        s.lap_at(base + ms(1_500));
        s.lap_at(base + ms(2_000));
        let laps = s.laps();
        assert_eq!(laps.len(), 2);
        assert_eq!(laps[0], (ms(1_500), ms(1_500)));
        assert_eq!(laps[1], (ms(500), ms(2_000)));
        assert_eq!(s.best_lap(), Some(1));
        assert_eq!(s.worst_lap(), Some(0));

        s.toggle_at(base + ms(2_500));
        assert!(!s.running());
        assert_eq!(s.elapsed_at(base + ms(9_000)), ms(2_500));

        s.reset();
        assert_eq!(s.elapsed_at(base + ms(9_000)), Duration::ZERO);
        assert!(s.laps().is_empty());
    }

    #[test]
    fn countdown_runs_and_finishes_once() {
        let base = Instant::now();
        let mut c = Countdown::new(3);
        assert_eq!(c.remaining_at(base), Duration::from_secs(3));
        c.toggle_at(base);
        assert_eq!(c.remaining_at(base + ms(1_000)), Duration::from_secs(2));
        assert!((c.progress() - 1.0).abs() < 0.001);
        c.toggle_at(base + ms(1_000));
        assert!((c.progress() - 2.0 / 3.0).abs() < 0.001);
        c.toggle_at(base + ms(1_000));
        assert!(!c.update_at(base + ms(2_900)));
        assert!(c.update_at(base + ms(3_000)));
        assert!(!c.running());
        assert!(c.finished());
        assert_eq!(c.remaining_at(base + ms(4_000)), Duration::ZERO);
        assert!(!c.update_at(base + ms(4_100)));

        c.reset();
        assert!(!c.finished());
        assert_eq!(c.remaining_at(base), Duration::from_secs(3));
    }

    #[test]
    fn countdown_restarts_after_finishing() {
        let base = Instant::now();
        let mut c = Countdown::new(2);
        c.toggle_at(base);
        assert!(c.update_at(base + Duration::from_secs(2)));
        assert!(c.finished());
        c.toggle_at(base + Duration::from_secs(3));
        assert!(c.running());
        assert!(!c.finished());
        assert_eq!(
            c.remaining_at(base + Duration::from_secs(3)),
            Duration::from_secs(2)
        );
    }

    #[test]
    fn countdown_duration_is_ignored_while_running() {
        let base = Instant::now();
        let mut c = Countdown::new(10);
        c.toggle_at(base);
        c.set_duration(60);
        assert_eq!(c.duration(), Duration::from_secs(10));
        c.toggle_at(base + Duration::from_secs(1));
        c.set_duration(60);
        assert_eq!(c.duration(), Duration::from_secs(60));
        assert_eq!(
            c.remaining_at(base + Duration::from_secs(1)),
            Duration::from_secs(60)
        );
    }

    #[test]
    fn countdown_clamps_duration() {
        let mut c = Countdown::new(0);
        assert_eq!(c.duration(), Duration::from_secs(1));
        c.set_duration(999_999);
        assert_eq!(c.duration(), Duration::from_secs(MAX_COUNTDOWN_SECS));
    }

    #[test]
    fn countdown_input_accepts_minutes_and_colon_forms() {
        assert_eq!(parse_countdown_input("12"), Some(720));
        assert_eq!(parse_countdown_input(" 7 "), Some(420));
        assert_eq!(parse_countdown_input("12:30"), Some(750));
        assert_eq!(parse_countdown_input("1:02:03"), Some(3_723));
        assert_eq!(parse_countdown_input("0:45"), Some(45));
    }

    #[test]
    fn countdown_input_rejects_garbage_and_clamps() {
        assert_eq!(parse_countdown_input(""), None);
        assert_eq!(parse_countdown_input("abc"), None);
        assert_eq!(parse_countdown_input("1:2:3:4"), None);
        assert_eq!(parse_countdown_input("0"), Some(60));
        assert_eq!(parse_countdown_input("999999"), Some(MAX_COUNTDOWN_SECS));
        assert_eq!(parse_countdown_input("99:00:00"), Some(MAX_COUNTDOWN_SECS));
    }

    fn pomo() -> Pomodoro {
        // Testler hızlı koşsun diye kısa süreler.
        Pomodoro::new(PomoSettings::new(300, 60, 120, 4))
    }

    #[test]
    fn pomodoro_work_finishes_into_a_running_short_break() {
        let base = Instant::now();
        let mut p = pomo();
        assert_eq!(p.phase(), PomoPhase::Work);
        assert_eq!(p.round(), 1);
        assert!(!p.running());
        assert_eq!(p.update_at(base), None);

        p.toggle_at(base);
        assert_eq!(
            p.remaining_at(base + Duration::from_secs(60)),
            Duration::from_secs(240)
        );
        assert_eq!(
            p.update_at(base + Duration::from_secs(300)),
            Some(PomoPhase::ShortBreak)
        );
        assert!(p.running());
        assert_eq!(p.phase(), PomoPhase::ShortBreak);
        assert_eq!(p.completed(), 1);
        assert_eq!(p.round(), 1);
        assert_eq!(p.duration(), Duration::from_secs(60));
        assert_eq!(
            p.remaining_at(base + Duration::from_secs(300)),
            Duration::from_secs(60)
        );
    }

    #[test]
    fn pomodoro_long_break_after_four_rounds_then_new_cycle() {
        let base = Instant::now();
        let mut p = pomo();
        let mut t = base;
        for round in 1..=4 {
            assert_eq!(p.phase(), PomoPhase::Work);
            assert_eq!(p.round(), round);
            p.toggle_at(t);
            t += Duration::from_secs(300);
            let next = p.update_at(t).unwrap();
            if round < 4 {
                assert_eq!(next, PomoPhase::ShortBreak);
                t += Duration::from_secs(60);
                assert_eq!(p.update_at(t), Some(PomoPhase::Work));
                assert!(!p.running());
            } else {
                assert_eq!(next, PomoPhase::LongBreak);
            }
        }
        assert_eq!(p.phase(), PomoPhase::LongBreak);
        assert_eq!(p.completed(), 4);
        assert_eq!(p.round(), 4);
        assert!(p.running());

        t += Duration::from_secs(120);
        assert_eq!(p.update_at(t), Some(PomoPhase::Work));
        assert!(!p.running());
        assert_eq!(p.completed(), 0);
        assert_eq!(p.round(), 1);
        assert_eq!(p.duration(), Duration::from_secs(300));
    }

    #[test]
    fn pomodoro_skip_moves_paused_and_counts_work() {
        let mut p = pomo();
        p.skip();
        assert_eq!(p.phase(), PomoPhase::ShortBreak);
        assert!(!p.running());
        assert_eq!(p.completed(), 1);
        p.skip();
        assert_eq!(p.phase(), PomoPhase::Work);
        assert_eq!(p.completed(), 1);
        assert_eq!(p.round(), 2);
        assert!(!p.running());
    }

    #[test]
    fn pomodoro_pauses_resumes_and_resets() {
        let base = Instant::now();
        let mut p = pomo();
        p.toggle_at(base);
        assert!(p.running());
        p.toggle_at(base + Duration::from_secs(60));
        assert!(!p.running());
        assert_eq!(
            p.remaining_at(base + Duration::from_secs(600)),
            Duration::from_secs(240)
        );
        p.toggle_at(base + Duration::from_secs(600));
        assert_eq!(
            p.remaining_at(base + Duration::from_secs(660)),
            Duration::from_secs(180)
        );
        p.skip();
        p.reset();
        assert_eq!(p.phase(), PomoPhase::Work);
        assert_eq!(p.completed(), 0);
        assert!(!p.running());
        assert_eq!(p.duration(), Duration::from_secs(300));
    }

    #[test]
    fn pomodoro_settings_clamp_and_reset() {
        let base = Instant::now();
        let mut p = pomo();
        p.toggle_at(base);
        p.skip();
        assert_eq!(p.completed(), 1);

        p.set_settings(PomoSettings::new(0, 0, 0, 0));
        let s = p.settings();
        assert_eq!(s.work_secs, POMODORO_MIN_SECS);
        assert_eq!(s.short_secs, POMODORO_MIN_SECS);
        assert_eq!(s.long_secs, POMODORO_MIN_SECS);
        assert_eq!(s.rounds, POMODORO_MIN_ROUNDS);
        assert_eq!(p.phase(), PomoPhase::Work);
        assert_eq!(p.completed(), 0);
        assert!(!p.running());
        assert_eq!(p.duration(), Duration::from_secs(POMODORO_MIN_SECS));

        p.set_settings(PomoSettings::new(999_999, 999_999, 999_999, 99));
        assert_eq!(p.settings().work_secs, POMODORO_MAX_WORK_SECS);
        assert_eq!(p.settings().short_secs, POMODORO_MAX_SHORT_SECS);
        assert_eq!(p.settings().long_secs, POMODORO_MAX_LONG_SECS);
        assert_eq!(p.settings().rounds, POMODORO_MAX_ROUNDS);

        p.toggle_at(base);
        assert!(p.running());
        p.set_settings(p.settings());
        assert!(p.running(), "aynı ayar döngüyü sıfırlamamalı");
    }
}
