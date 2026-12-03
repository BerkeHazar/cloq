//! Yerel saat. Windows'ta Win32 `GetLocalTime`, Linux/macOS'ta `localtime_r`.
//! Türkçe biçimlendirme.

#[cfg(windows)]
#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(time: *mut SystemTime);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    /// 0 = Pazar … 6 = Cumartesi (Win32 kuralı).
    pub weekday: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millisecond: u16,
}

/// Sistemin yerel saatini okur.
#[cfg(windows)]
pub fn local_time() -> ClockTime {
    let mut st = SystemTime {
        year: 0,
        month: 1,
        day_of_week: 0,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    ClockTime {
        year: st.year,
        month: st.month.clamp(1, 12),
        day: st.day.clamp(1, 31),
        weekday: st.day_of_week % 7,
        hour: st.hour,
        minute: st.minute,
        second: st.second,
        millisecond: st.milliseconds,
    }
}

/// Sistemin yerel saatini okur.
#[cfg(unix)]
pub fn local_time() -> ClockTime {
    use std::time::{SystemTime as StdSystemTime, UNIX_EPOCH};

    let now = StdSystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = now.as_secs() as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // localtime_r hata verirse tm sıfır kalır; alanlar aşağıda sınırlanır.
    unsafe { libc::localtime_r(&seconds, &mut tm) };
    ClockTime {
        year: (tm.tm_year + 1900).clamp(0, i32::from(u16::MAX)) as u16,
        month: (tm.tm_mon + 1).clamp(1, 12) as u16,
        day: tm.tm_mday.clamp(1, 31) as u16,
        weekday: tm.tm_wday.clamp(0, 6) as u16,
        hour: tm.tm_hour.clamp(0, 23) as u16,
        minute: tm.tm_min.clamp(0, 59) as u16,
        second: tm.tm_sec.clamp(0, 59) as u16,
        millisecond: now.subsec_millis() as u16,
    }
}

const MONTHS: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
    "Kasım", "Aralık",
];

const WEEKDAYS: [&str; 7] = [
    "Pazar",
    "Pazartesi",
    "Salı",
    "Çarşamba",
    "Perşembe",
    "Cuma",
    "Cumartesi",
];

/// `14:07:32`
pub fn format_time(t: &ClockTime) -> String {
    format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second)
}

/// `1 Aralık 2026, Salı`
pub fn format_date(t: &ClockTime) -> String {
    let month = MONTHS[(t.month as usize).saturating_sub(1).min(11)];
    let weekday = WEEKDAYS[(t.weekday as usize).min(6)];
    format!("{} {} {}, {}", t.day, month, t.year, weekday)
}

/// Bir dakika içindeki saniye konumu (0–1); saniye ibresi için.
pub fn second_fraction(t: &ClockTime) -> f32 {
    (f32::from(t.second) + f32::from(t.millisecond) / 1000.0) / 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(year: u16, month: u16, day: u16, weekday: u16, h: u16, m: u16, s: u16) -> ClockTime {
        ClockTime {
            year,
            month,
            day,
            weekday,
            hour: h,
            minute: m,
            second: s,
            millisecond: 0,
        }
    }

    #[test]
    fn time_is_zero_padded() {
        assert_eq!(format_time(&time(2026, 12, 1, 2, 9, 7, 5)), "09:07:05");
        assert_eq!(format_time(&time(2026, 12, 1, 2, 14, 7, 32)), "14:07:32");
    }

    #[test]
    fn date_uses_turkish_month_and_weekday() {
        assert_eq!(
            format_date(&time(2026, 12, 1, 2, 14, 7, 32)),
            "1 Aralık 2026, Salı"
        );
        assert_eq!(
            format_date(&time(2026, 5, 19, 0, 0, 0, 0)),
            "19 Mayıs 2026, Pazar"
        );
    }

    #[test]
    fn date_clamps_out_of_range_month() {
        assert_eq!(
            format_date(&time(2026, 13, 3, 9, 0, 0, 0)),
            "3 Aralık 2026, Cumartesi"
        );
    }

    #[test]
    fn second_fraction_spans_a_minute() {
        let mut t = time(2026, 12, 1, 2, 0, 0, 0);
        assert_eq!(second_fraction(&t), 0.0);
        t.second = 30;
        assert!((second_fraction(&t) - 0.5).abs() < 0.001);
        t.second = 60;
        assert!((second_fraction(&t) - 1.0).abs() < 0.001);
    }
}
