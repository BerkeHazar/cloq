use std::path::{Path, PathBuf};

use crate::model::{
    Mode, POMODORO_LONG_SECS, POMODORO_ROUNDS, POMODORO_SHORT_SECS, POMODORO_WORK_SECS,
};
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub theme: Theme,
    pub sound: bool,
    pub always_on_top: bool,
    pub countdown_secs: u64,
    pub pomodoro_work_secs: u64,
    pub pomodoro_short_secs: u64,
    pub pomodoro_long_secs: u64,
    pub pomodoro_rounds: u32,
    pub window: [f32; 2],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Clock,
            theme: Theme::Dark,
            sound: true,
            always_on_top: false,
            countdown_secs: 300,
            pomodoro_work_secs: POMODORO_WORK_SECS,
            pomodoro_short_secs: POMODORO_SHORT_SECS,
            pomodoro_long_secs: POMODORO_LONG_SECS,
            pomodoro_rounds: POMODORO_ROUNDS,
            window: [420.0, 640.0],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
    fallback: Option<PathBuf>,
}

impl Store {
    /// Exe'nin yanını dener; orası yazılamıyorsa kullanıcı yapılandırma
    /// klasörüne düşer (Windows: `%APPDATA%\Cloq`, Linux: `~/.config/Cloq`).
    pub fn new() -> Store {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        let user_config = user_config_path();

        match exe_dir {
            Some(dir) if is_writable(&dir) => Store {
                path: dir.join("cloq.json"),
                fallback: Some(user_config),
            },
            _ => Store {
                path: user_config,
                fallback: None,
            },
        }
    }

    #[cfg(test)]
    pub fn at(path: PathBuf) -> Store {
        Store {
            path,
            fallback: None,
        }
    }

    pub fn load(&self) -> Config {
        let mut candidates: Vec<&Path> = vec![self.path.as_path()];
        if let Some(fallback) = &self.fallback {
            candidates.push(fallback.as_path());
        }
        for path in candidates {
            if let Ok(raw) = std::fs::read_to_string(path) {
                if let Ok(config) = serde_json::from_str(&raw) {
                    return config;
                }
            }
        }
        Config::default()
    }

    pub fn save(&mut self, config: &Config) -> bool {
        if write_atomic(&self.path, config) {
            return true;
        }
        if let Some(fallback) = self.fallback.clone() {
            if write_atomic(&fallback, config) {
                self.path = fallback;
                return true;
            }
        }
        false
    }
}

fn user_config_path() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);

    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));

    base.unwrap_or_else(std::env::temp_dir)
        .join("Cloq")
        .join("cloq.json")
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".cloq-write-test");
    match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn write_atomic(path: &Path, config: &Config) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return false;
    }
    let Ok(json) = serde_json::to_string_pretty(config) else {
        return false;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("cloq-test-{}-{}-{}", std::process::id(), label, n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_match_the_design() {
        let c = Config::default();
        assert_eq!(c.mode, Mode::Clock);
        assert_eq!(c.theme, Theme::Dark);
        assert!(c.sound);
        assert!(!c.always_on_top);
        assert_eq!(c.countdown_secs, 300);
        assert_eq!(c.pomodoro_work_secs, 25 * 60);
        assert_eq!(c.pomodoro_short_secs, 5 * 60);
        assert_eq!(c.pomodoro_long_secs, 15 * 60);
        assert_eq!(c.pomodoro_rounds, 4);
        assert_eq!(c.window, [420.0, 640.0]);
    }

    #[test]
    fn save_then_load_roundtrips() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("cloq.json");
        let mut store = Store::at(path.clone());
        let mut c = Config::default();
        c.mode = Mode::Pomodoro;
        c.theme = Theme::Light;
        c.sound = false;
        c.always_on_top = true;
        c.countdown_secs = 600;
        c.pomodoro_work_secs = 40 * 60;
        c.pomodoro_short_secs = 8 * 60;
        c.pomodoro_long_secs = 20 * 60;
        c.pomodoro_rounds = 6;
        c.window = [500.0, 700.0];

        assert!(store.save(&c));
        assert_eq!(store.load(), c);
        assert!(path.exists());
        assert!(!dir.join("cloq.json.tmp").exists());
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = temp_dir("missing");
        let store = Store::at(dir.join("yok.json"));
        assert_eq!(store.load(), Config::default());
    }

    #[test]
    fn corrupt_json_returns_defaults() {
        let dir = temp_dir("corrupt");
        let path = dir.join("cloq.json");
        fs::write(&path, b"{ bu bir json degil").unwrap();
        let store = Store::at(path);
        assert_eq!(store.load(), Config::default());
    }

    #[test]
    fn missing_fields_are_filled_from_defaults() {
        let dir = temp_dir("partial");
        let path = dir.join("cloq.json");
        fs::write(&path, br#"{"sound": false, "countdown_secs": 45}"#).unwrap();
        let loaded = Store::at(path).load();
        assert!(!loaded.sound);
        assert_eq!(loaded.countdown_secs, 45);
        assert_eq!(loaded.mode, Mode::Clock);
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.pomodoro_work_secs, 25 * 60);
        assert_eq!(loaded.pomodoro_rounds, 4);
    }

    #[test]
    fn old_counter_config_loads_as_countdown() {
        let dir = temp_dir("legacy");
        let path = dir.join("cloq.json");
        fs::write(
            &path,
            br#"{"mode": "counter", "counter_value": 12, "counter_step": 5, "counter_target": 100}"#,
        )
        .unwrap();
        let loaded = Store::at(path).load();
        assert_eq!(loaded.mode, Mode::Countdown);
        assert_eq!(loaded.countdown_secs, 300);
    }

    #[test]
    fn save_creates_missing_parent_directory() {
        let dir = temp_dir("nested");
        let path = dir.join("alt").join("klasor").join("cloq.json");
        let mut store = Store::at(path.clone());
        assert!(store.save(&Config::default()));
        assert!(path.exists());
    }
}
