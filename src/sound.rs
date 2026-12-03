//! Tek seferlik sistem uyarı sesi.

use std::ffi::c_void;

#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut c_void, flags: u32) -> i32;
}

const SND_ASYNC: u32 = 0x0001;
const SND_ALIAS: u32 = 0x0001_0000;

pub fn alarm() {
    let alias: Vec<u16> = "SystemAsterisk\0".encode_utf16().collect();
    unsafe {
        PlaySoundW(alias.as_ptr(), std::ptr::null_mut(), SND_ALIAS | SND_ASYNC);
    }
}
