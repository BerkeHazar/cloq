//! Tek seferlik sistem uyarı sesi.

#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut c_void, flags: u32) -> i32;
}

#[cfg(windows)]
const SND_ASYNC: u32 = 0x0001;
#[cfg(windows)]
const SND_ALIAS: u32 = 0x0001_0000;

/// Windows'ta sistem uyarı sesini çalar; diğer platformlarda kurulu bir
/// masaüstü ses oynatıcısına devreder. Ses yoksa sessizce devam eder.
#[cfg(windows)]
pub fn alarm() {
    let alias: Vec<u16> = "SystemAsterisk\0".encode_utf16().collect();
    unsafe {
        PlaySoundW(alias.as_ptr(), std::ptr::null_mut(), SND_ALIAS | SND_ASYNC);
    }
}

#[cfg(unix)]
pub fn alarm() {
    use std::process::{Command, Stdio};

    let players: [(&str, &[&str]); 2] = [
        ("canberra-gtk-play", &["-i", "complete"]),
        (
            "paplay",
            &["/usr/share/sounds/freedesktop/stereo/complete.oga"],
        ),
    ];
    for (program, args) in players {
        let child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return;
        }
    }
}
