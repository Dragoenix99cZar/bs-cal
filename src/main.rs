use bs_cal_wasm::{ad_to_bs, add_days_to_bs, bs_cal, bs_to_ad};
use chrono::{Datelike, Local};
use std::env;
use std::process;

fn parse_ymd(s: &str) -> Result<(i32, u8, u8), String> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("Expected YYYY-MM-DD, got '{s}'"));
    }
    let y = parts[0].parse::<i32>().map_err(|_| "Invalid year")?;
    let m = parts[1].parse::<u8>().map_err(|_| "Invalid month")?;
    let d = parts[2].parse::<u8>().map_err(|_| "Invalid day")?;

    Ok((y, m, d))
}

fn print_usage() {
    eprintln!(
        "Usage:
  bs-cal                         Show current B.S. month calendar
  bs-cal <year> <month>          Show calendar for a specific B.S. year & month
  bs-cal bs2ad <YYYY-MM-DD>      Convert B.S. date to A.D.
  bs-cal ad2bs <YYYY-MM-DD>      Convert A.D. date to B.S.
  bs-cal add <YYYY-MM-DD> <days> Add or subtract days from a B.S. date"
    );
}

fn main() {
    let now = Local::now().date_naive();
    let today_bs = ad_to_bs(now.year(), now.month(), now.day()).ok();

    let args: Vec<String> = env::args().skip(1).collect();

    let result: Result<String, String> = match args.as_slice() {
        [] => {
            if let Some(t) = &today_bs {
                bs_cal(t.bs_year, t.bs_month, Some(t.bs_day), true)
            } else {
                bs_cal(2083, 8, None, true)
            }
        }

        [cmd, date_str] if cmd == "bs2ad" => parse_ymd(date_str)
            .and_then(|(y, m, d)| bs_to_ad(y, m, d))
            .map(|r| format!("{} B.S. -> {} A.D. ({})", r.bs, r.ad, r.weekday)),

        [cmd, date_str] if cmd == "ad2bs" => parse_ymd(date_str)
            .and_then(|(y, m, d)| ad_to_bs(y, m as u32, d as u32))
            .map(|r| format!("{} A.D. -> {} B.S. ({})", r.ad, r.bs, r.weekday)),

        [cmd, date_str, delta_str] if cmd == "add" => {
            let delta = delta_str
                .parse::<i64>()
                .map_err(|_| "Invalid day offset".to_string());
            parse_ymd(date_str)
                .and_then(|(y, m, d)| delta.and_then(|dt| add_days_to_bs(y, m, d, dt)))
                .map(|r| format!("{} B.S. | {} A.D. ({})", r.bs, r.ad, r.weekday))
        }

        [y_str, m_str] => {
            let y = y_str.parse::<i32>().map_err(|_| "Invalid year".to_string());
            let m = m_str.parse::<u8>().map_err(|_| "Invalid month".to_string());
            match (y, m) {
                (Ok(year), Ok(month)) => {
                    let highlight = today_bs.as_ref().and_then(|t| {
                        if t.bs_year == year && t.bs_month == month {
                            Some(t.bs_day)
                        } else {
                            None
                        }
                    });
                    bs_cal(year, month, highlight, true)
                }
                (Err(e), _) | (_, Err(e)) => Err(e),
            }
        }

        _ => {
            print_usage();
            process::exit(1);
        }
    };

    match result {
        Ok(output) => println!("{output}"),
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    }
}
