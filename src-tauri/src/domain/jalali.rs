use chrono::{DateTime, Datelike, Local, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JalaliDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

const JALALI_MONTH_NAMES: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

const GREGORIAN_MONTH_ACCUMULATED_DAYS: [i32; 12] =
    [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

pub fn convert_gregorian_to_jalali(date: NaiveDate) -> JalaliDate {
    let gregorian_year = date.year();
    let gregorian_month = date.month() as i32;
    let gregorian_day = date.day() as i32;

    let gregorian_year_adjusted = if gregorian_month > 2 {
        gregorian_year + 1
    } else {
        gregorian_year
    };

    let mut days = 355_666
        + (365 * gregorian_year)
        + ((gregorian_year_adjusted + 3) / 4)
        - ((gregorian_year_adjusted + 99) / 100)
        + ((gregorian_year_adjusted + 399) / 400)
        + gregorian_day
        + GREGORIAN_MONTH_ACCUMULATED_DAYS[(gregorian_month - 1) as usize];

    let mut jalali_year = -1595 + (33 * (days / 12053));
    days %= 12053;
    jalali_year += 4 * (days / 1461);
    days %= 1461;

    if days > 365 {
        jalali_year += (days - 1) / 365;
        days = (days - 1) % 365;
    }

    let (jalali_month, jalali_day) = if days < 186 {
        (1 + (days / 31), 1 + (days % 31))
    } else {
        (7 + ((days - 186) / 30), 1 + ((days - 186) % 30))
    };

    JalaliDate {
        year: jalali_year,
        month: jalali_month as u32,
        day: jalali_day as u32,
    }
}

pub fn format_jalali_date_slug(date: NaiveDate) -> String {
    let jalali = convert_gregorian_to_jalali(date);
    format!("{:04}-{:02}-{:02}", jalali.year, jalali.month, jalali.day)
}

pub fn format_jalali_week_key(date: NaiveDate) -> String {
    let jalali = convert_gregorian_to_jalali(date);
    let week_number = compute_jalali_week_number(jalali);
    format!("{:04}-W{:02}", jalali.year, week_number)
}

pub fn compute_jalali_week_number(jalali: JalaliDate) -> u32 {
    let day_of_jalali_year = if jalali.month <= 6 {
        (jalali.month - 1) * 31 + jalali.day
    } else {
        186 + (jalali.month - 7) * 30 + jalali.day
    };
    ((day_of_jalali_year - 1) / 7) + 1
}

pub fn jalali_month_name(month: u32) -> &'static str {
    let index = month.saturating_sub(1) as usize;
    JALALI_MONTH_NAMES.get(index).copied().unwrap_or("")
}

pub fn format_jalali_short_day_month(date: NaiveDate) -> String {
    let jalali = convert_gregorian_to_jalali(date);
    format!("{} {}", jalali.day, jalali_month_name(jalali.month))
}

pub fn format_jalali_month_year(date: NaiveDate) -> String {
    let jalali = convert_gregorian_to_jalali(date);
    format!("{} {}", jalali_month_name(jalali.month), jalali.year)
}

pub fn local_today_naive_date() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_timestamp_to_local_date(raw: &str) -> Option<NaiveDate> {
    if let Ok(parsed) = DateTime::parse_from_rfc3339(raw.trim()) {
        return Some(parsed.with_timezone(&Local).date_naive());
    }
    if raw.len() >= 10 {
        return NaiveDate::parse_from_str(&raw[..10], "%Y-%m-%d").ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_driven_gregorian_to_jalali_conversion() {
        let cases = [
            ((2026, 3, 21), JalaliDate { year: 1405, month: 1, day: 1 }),
            ((2026, 12, 2), JalaliDate { year: 1405, month: 9, day: 11 }),
            ((2025, 3, 20), JalaliDate { year: 1403, month: 12, day: 30 }),
        ];

        for ((year, month, day), expected) in cases {
            let date = NaiveDate::from_ymd_opt(year, month, day).expect("valid test date");
            assert_eq!(convert_gregorian_to_jalali(date), expected);
        }
    }
}
