use chrono::{Duration, NaiveDate};

pub const ANCHOR_BS_YEAR: i32 = 1970;
pub const END_BS_YEAR: i32 = 2100;

pub const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

pub const BS_MONTHS: [&str; 12] = [
    "Baisakh", "Jestha", "Ashadh", "Shrawan", "Bhadra", "Ashwin", "Kartik", "Mangsir", "Poush",
    "Magh", "Falgun", "Chaitra",
];

// 131 years (1970..=2100 B.S.)
pub const YEAR_DATA: [[u8; 12]; 131] = [
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1970
    [31, 31, 32, 31, 32, 30, 30, 29, 30, 29, 30, 30], // 1971
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1972
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 1973
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1974
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 1975
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1976
    [30, 32, 31, 32, 31, 31, 29, 30, 29, 30, 29, 31], // 1977
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1978
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 1979
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1980
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 1981
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1982
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 1983
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1984
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 1985
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1986
    [31, 32, 31, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 1987
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1988
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 1989
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1990
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 1991
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 1992
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 1993
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1994
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 1995
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 1996
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1997
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 1998
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 1999
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2000
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2001
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2002
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2003
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2004
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2005
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2006
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2007
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 29, 31], // 2008
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2009
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2010
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2011
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 2012
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2013
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2014
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2015
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 2016
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2017
    [31, 32, 31, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2018
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2019
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2020
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2021
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2022
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2023
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2024
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2025
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2026
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2027
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2028
    [31, 31, 32, 31, 32, 30, 30, 29, 30, 29, 30, 30], // 2029
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2030
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2031
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2032
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2033
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2034
    [30, 32, 31, 32, 31, 31, 29, 30, 30, 29, 29, 31], // 2035
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2036
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2037
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2038
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 2039
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2040
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2041
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2042
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 2043
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2044
    [31, 32, 31, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2045
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2046
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2047
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2048
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2049
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2050
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2051
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2052
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2053
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2054
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2055
    [31, 31, 32, 31, 32, 30, 30, 29, 30, 29, 30, 30], // 2056
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2057
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2058
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2059
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2060
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2061
    [30, 32, 31, 32, 31, 31, 29, 30, 29, 30, 29, 31], // 2062
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2063
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2064
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2065
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 29, 31], // 2066
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2067
    [31, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2068
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2069
    [31, 31, 31, 32, 31, 31, 29, 30, 30, 29, 30, 30], // 2070
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2071
    [31, 32, 31, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2072
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 31], // 2073
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2074
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2075
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2076
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2077
    [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2078
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2079
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2080
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2081
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2082
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2083
    [31, 31, 32, 31, 31, 30, 30, 30, 29, 30, 30, 30], // 2084
    [31, 32, 31, 32, 30, 31, 30, 30, 29, 30, 30, 30], // 2085
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2086
    [31, 31, 32, 31, 31, 31, 30, 30, 29, 30, 30, 30], // 2087
    [30, 31, 32, 32, 30, 31, 30, 30, 29, 30, 30, 30], // 2088
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2089
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2090
    [31, 31, 32, 31, 31, 31, 30, 30, 29, 30, 30, 30], // 2091
    [30, 31, 32, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2092
    [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2093
    [31, 31, 32, 31, 31, 30, 30, 30, 29, 30, 30, 30], // 2094
    [31, 31, 32, 31, 31, 31, 30, 29, 30, 30, 30, 30], // 2095
    [30, 31, 32, 32, 31, 30, 30, 29, 30, 29, 30, 30], // 2096
    [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2097
    [31, 31, 32, 31, 31, 31, 29, 30, 29, 30, 29, 31], // 2098
    [31, 31, 32, 31, 31, 31, 30, 29, 29, 30, 30, 30], // 2099
    [31, 32, 31, 32, 30, 31, 30, 29, 30, 29, 30, 30], // 2100
];

fn anchor_ad() -> NaiveDate {
    NaiveDate::from_ymd_opt(1913, 4, 13).unwrap()
}

pub fn get_month_days(bs_year: i32, bs_month: u8) -> Result<u8, String> {
    if !(ANCHOR_BS_YEAR..=END_BS_YEAR).contains(&bs_year) {
        return Err(format!("Year {bs_year} out of range (1970..=2100)."));
    }
    if !(1..=12).contains(&bs_month) {
        return Err("Month must be between 1 and 12.".into());
    }
    Ok(YEAR_DATA[(bs_year - ANCHOR_BS_YEAR) as usize][(bs_month - 1) as usize])
}

pub fn bs_to_elapsed_days(bs_year: i32, bs_month: u8, bs_day: u8) -> Result<i64, String> {
    let max_day = get_month_days(bs_year, bs_month)?;
    if !(1..=max_day).contains(&bs_day) {
        return Err(format!(
            "Invalid day {bs_day} for {bs_year}-{bs_month:02} B.S."
        ));
    }

    let year_idx = (bs_year - ANCHOR_BS_YEAR) as usize;
    let mut total_days: i64 = 0;

    for y in &YEAR_DATA[..year_idx] {
        total_days += y.iter().map(|&d| d as i64).sum::<i64>();
    }
    for &d in &YEAR_DATA[year_idx][..(bs_month - 1) as usize] {
        total_days += d as i64;
    }
    total_days += (bs_day - 1) as i64;

    Ok(total_days)
}

pub fn elapsed_days_to_bs(elapsed_days: i64) -> Result<(i32, u8, u8), String> {
    if elapsed_days < 0 {
        return Err("Date precedes the 1970-01-01 B.S. anchor date.".into());
    }

    let mut remaining = elapsed_days;
    for (idx, months) in YEAR_DATA.iter().enumerate() {
        let days_in_year: i64 = months.iter().map(|&d| d as i64).sum();
        if remaining >= days_in_year {
            remaining -= days_in_year;
        } else {
            let year = ANCHOR_BS_YEAR + idx as i32;
            for (m_idx, &days_in_month) in months.iter().enumerate() {
                if remaining >= days_in_month as i64 {
                    remaining -= days_in_month as i64;
                } else {
                    return Ok((year, (m_idx + 1) as u8, (remaining + 1) as u8));
                }
            }
        }
    }
    Err("Date exceeds 2100-12-30 B.S. range.".into())
}

#[derive(Debug, Clone)]
pub struct ConvertedDate {
    pub bs: String,
    pub ad: String,
    pub weekday: &'static str,
    pub bs_year: i32,
    pub bs_month: u8,
    pub bs_day: u8,
}
pub fn bs_to_ad(bs_year: i32, bs_month: u8, bs_day: u8) -> Result<ConvertedDate, String> {
    let elapsed = bs_to_elapsed_days(bs_year, bs_month, bs_day)?;
    let ad = anchor_ad() + Duration::days(elapsed);
    Ok(ConvertedDate {
        bs: format!("{bs_year:04}-{bs_month:02}-{bs_day:02}"),
        ad: ad.format("%Y-%m-%d").to_string(),
        weekday: WEEKDAYS[(elapsed.rem_euclid(7)) as usize],
        bs_year,
        bs_month,
        bs_day,
    })
}

pub fn ad_to_bs(ad_year: i32, ad_month: u32, ad_day: u32) -> Result<ConvertedDate, String> {
    let target = NaiveDate::from_ymd_opt(ad_year, ad_month, ad_day)
        .ok_or_else(|| "Invalid A.D. date.".to_string())?;
    let elapsed = (target - anchor_ad()).num_days();
    let (bs_year, bs_month, bs_day) = elapsed_days_to_bs(elapsed)?;
    Ok(ConvertedDate {
        bs: format!("{bs_year:04}-{bs_month:02}-{bs_day:02}"),
        ad: target.format("%Y-%m-%d").to_string(),
        weekday: WEEKDAYS[(elapsed.rem_euclid(7)) as usize],
        bs_year,
        bs_month,
        bs_day,
    })
}

pub fn add_days_to_bs(
    bs_year: i32,
    bs_month: u8,
    bs_day: u8,
    delta_days: i64,
) -> Result<ConvertedDate, String> {
    let start_elapsed = bs_to_elapsed_days(bs_year, bs_month, bs_day)?;
    let new_elapsed = start_elapsed + delta_days;
    let (new_y, new_m, new_d) = elapsed_days_to_bs(new_elapsed)?;
    let new_ad = anchor_ad() + Duration::days(new_elapsed);
    Ok(ConvertedDate {
        bs: format!("{new_y:04}-{new_m:02}-{new_d:02}"),
        ad: new_ad.format("%Y-%m-%d").to_string(),
        weekday: WEEKDAYS[(new_elapsed.rem_euclid(7)) as usize],
        bs_year: new_y,
        bs_month: new_m,
        bs_day: new_d,
    })
}
/// Formats a B.S. month in a Linux cal-style grid (20 chars wide).
/// Formats a B.S. month in a Linux `cal`-style grid (20 chars wide).
pub fn bs_cal(
    bs_year: i32,
    bs_month: u8,
    highlight_day: Option<u8>,
    use_ansi: bool,
) -> Result<String, String> {
    let first_elapsed = bs_to_elapsed_days(bs_year, bs_month, 1)?;
    let start_weekday = (first_elapsed.rem_euclid(7)) as usize;
    let total_days = get_month_days(bs_year, bs_month)?;

    let title = format!("{} {}", BS_MONTHS[(bs_month - 1) as usize], bs_year);
    let header = format!("{title:^20}").trim_end().to_string();
    let days_header = "Su Mo Tu We Th Fr Sa";

    let mut cells: Vec<String> = vec!["   ".to_string(); start_weekday];

    for day in 1..=total_days {
        if Some(day) == highlight_day {
            if use_ansi {
                cells.push(format!("\x1b[1m\x1b[7m\x1b[39m{day:2}\x1b[0m "));
            } else {
                cells.push(format!("[{day:2}]"));
            }
        } else {
            cells.push(format!("{day:2} "));
        }
    }

    let mut lines: Vec<String> = vec![header, days_header.to_string()];
    for chunk in cells.chunks(7) {
        lines.push(chunk.join("").trim_end().to_string());
    }

    Ok(lines.join("\n"))
}

// ============================================================================
// WebAssembly Exports (compiled only when targeting wasm32)
// ============================================================================
#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use super::*;
    use chrono::Datelike;
    use serde::Serialize;
    use wasm_bindgen::prelude::*;

    #[derive(Serialize)]
    pub struct WasmDateResult {
        pub bs: String,
        pub ad: String,
        pub weekday: &'static str,
        pub bs_year: i32,
        pub bs_month: u8,
        pub bs_day: u8,
    }

    impl From<ConvertedDate> for WasmDateResult {
        fn from(res: ConvertedDate) -> Self {
            Self {
                bs: res.bs,
                ad: res.ad,
                weekday: res.weekday,
                bs_year: res.bs_year,
                bs_month: res.bs_month,
                bs_day: res.bs_day,
            }
        }
    }

    #[derive(Serialize)]
    pub struct CalendarCell {
        pub bs_day: u8,
        pub ad_date: String,
        pub ad_day: u32,
        pub weekday: usize, // 0 = Sun .. 6 = Sat
        pub is_today: bool,
    }

    #[derive(Serialize)]
    pub struct MonthGrid {
        pub bs_year: i32,
        pub bs_month: u8,
        pub month_name: &'static str,
        pub start_weekday: usize,
        pub total_days: u8,
        pub days: Vec<CalendarCell>,
    }

    fn to_js_val<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(value).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    fn today_ad_from_js() -> NaiveDate {
        let d = js_sys::Date::new_0();
        NaiveDate::from_ymd_opt(d.get_full_year() as i32, d.get_month() + 1, d.get_date())
            .unwrap_or_else(anchor_ad)
    }

    #[wasm_bindgen]
    pub fn wasm_bs_to_ad(bs_year: i32, bs_month: u8, bs_day: u8) -> Result<JsValue, JsValue> {
        let res = bs_to_ad(bs_year, bs_month, bs_day).map_err(|e| JsValue::from_str(&e))?;
        to_js_val(&WasmDateResult::from(res))
    }

    #[wasm_bindgen]
    pub fn wasm_ad_to_bs(ad_year: i32, ad_month: u32, ad_day: u32) -> Result<JsValue, JsValue> {
        let res = ad_to_bs(ad_year, ad_month, ad_day).map_err(|e| JsValue::from_str(&e))?;
        to_js_val(&WasmDateResult::from(res))
    }

    #[wasm_bindgen]
    pub fn wasm_add_days_to_bs(
        bs_year: i32,
        bs_month: u8,
        bs_day: u8,
        delta_days: i64,
    ) -> Result<JsValue, JsValue> {
        let res = add_days_to_bs(bs_year, bs_month, bs_day, delta_days)
            .map_err(|e| JsValue::from_str(&e))?;
        to_js_val(&WasmDateResult::from(res))
    }

    #[wasm_bindgen]
    pub fn wasm_today_bs() -> Result<JsValue, JsValue> {
        let today = today_ad_from_js();
        wasm_ad_to_bs(today.year(), today.month(), today.day())
    }

    /// Returns structured data for building an HTML/CSS calendar grid.
    #[wasm_bindgen]
    pub fn wasm_get_month_grid(bs_year: i32, bs_month: u8) -> Result<JsValue, JsValue> {
        let first_elapsed =
            bs_to_elapsed_days(bs_year, bs_month, 1).map_err(|e| JsValue::from_str(&e))?;
        let start_weekday = first_elapsed.rem_euclid(7) as usize;
        let total_days = get_month_days(bs_year, bs_month).map_err(|e| JsValue::from_str(&e))?;
        let today = today_ad_from_js();

        let mut days = Vec::with_capacity(total_days as usize);
        for d in 1..=total_days {
            let elapsed = first_elapsed + (d - 1) as i64;
            let ad = anchor_ad() + Duration::days(elapsed);
            days.push(CalendarCell {
                bs_day: d,
                ad_date: ad.format("%Y-%m-%d").to_string(),
                ad_day: ad.day(),
                weekday: elapsed.rem_euclid(7) as usize,
                is_today: ad == today,
            });
        }

        to_js_val(&MonthGrid {
            bs_year,
            bs_month,
            month_name: BS_MONTHS[(bs_month - 1) as usize],
            start_weekday,
            total_days,
            days,
        })
    }

    #[wasm_bindgen]
    pub fn wasm_bs_cal_text(bs_year: i32, bs_month: u8) -> Result<String, JsValue> {
        let today = today_ad_from_js();
        let highlight = ad_to_bs(today.year(), today.month(), today.day())
            .ok()
            .and_then(|t| (t.bs_year == bs_year && t.bs_month == bs_month).then_some(t.bs_day));

        bs_cal(bs_year, bs_month, highlight, false).map_err(|e| JsValue::from_str(&e))
    }
}
