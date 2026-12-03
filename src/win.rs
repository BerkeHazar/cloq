//! Pencere ikonu ve (yalnızca Windows'ta) Win32 başlık çubuğu rengi.

use eframe::egui;

/// Pencere ikonu (64×64 RGBA, derlemeye gömülü).
pub fn icon_data() -> egui::IconData {
    egui::IconData {
        rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
        width: 64,
        height: 64,
    }
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
    }

    type DwmSetWindowAttributeFn = unsafe extern "system" fn(isize, u32, *const i32, u32) -> i32;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn dwm_set_window_attribute() -> Option<DwmSetWindowAttributeFn> {
        let library = wide("dwmapi.dll");
        unsafe {
            let module = LoadLibraryW(library.as_ptr());
            if module == 0 {
                return None;
            }
            let name = b"DwmSetWindowAttribute\0";
            let procedure = GetProcAddress(module, name.as_ptr());
            if procedure.is_null() {
                return None;
            }
            Some(std::mem::transmute::<*const c_void, DwmSetWindowAttributeFn>(procedure))
        }
    }

    /// Başlık çubuğunu koyu/açık moda çevirir. Pencere henüz yoksa `false`.
    pub fn set_titlebar_dark(dark: bool) -> bool {
        let title = wide("Cloq");
        let value: i32 = i32::from(dark);
        let Some(set_attribute) = dwm_set_window_attribute() else {
            return false;
        };
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if hwnd == 0 {
                return false;
            }
            // 20: Windows 10 20H1+ / 11, 19: eski Windows 10.
            if set_attribute(hwnd, 20, &value, 4) == 0 {
                return true;
            }
            set_attribute(hwnd, 19, &value, 4) == 0
        }
    }
}

#[cfg(windows)]
pub use platform::set_titlebar_dark;

/// Linux ve macOS'ta başlık çubuğu sistem temasını izler.
#[cfg(not(windows))]
pub fn set_titlebar_dark(_dark: bool) -> bool {
    false
}
