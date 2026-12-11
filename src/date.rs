//! Tiny civil-date helpers - no chrono, no time crate.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn today() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0) as i64;
    date_from_days(secs.div_euclid(86_400))
}

/// Days since the Unix epoch -> `YYYY-MM-DD` (Howard Hinnant's algorithm).
pub fn date_from_days(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn days_from_date(date: &str) -> Option<i64> {
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn days_between(from: &str, to: &str) -> Option<i64> {
    Some(days_from_date(to)? - days_from_date(from)?)
}

pub fn add_days(date: &str, days: i64) -> String {
    match days_from_date(date) {
        Some(since_epoch) => date_from_days(since_epoch + days),
        None => date.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_roundtrip() {
        assert_eq!(date_from_days(0), "1970-01-01");
        assert_eq!(days_from_date("1970-01-01"), Some(0));
        assert_eq!(date_from_days(10_957), "2000-01-01");
    }

    #[test]
    fn roundtrips() {
        for date in ["2024-02-29", "2026-12-11", "1999-12-31", "2000-03-01"] {
            let days = days_from_date(date).unwrap();
            assert_eq!(date_from_days(days), date);
        }
    }

    #[test]
    fn arithmetic() {
        assert_eq!(add_days("2026-12-31", 1), "2027-01-01");
        assert_eq!(days_between("2026-12-10", "2026-12-11"), Some(1));
        assert_eq!(days_between("2026-12-11", "2026-12-11"), Some(0));
    }
}
