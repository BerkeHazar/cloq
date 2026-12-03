//! Yerel saat: Win32 `GetLocalTime` ile, ek crate yok. Türkçe biçimlendirme.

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

/// Sistemin yerel saatini okur. `GetLocalTime` asla başarısız olmaz.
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
