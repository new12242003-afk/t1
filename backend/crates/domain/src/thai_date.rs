use time::{Date, Month, OffsetDateTime, UtcOffset};

/// Years between the Gregorian calendar and the Buddhist era used in Thailand.
const BUDDHIST_ERA_OFFSET: i32 = 543;

/// Formats a date the way Thai documents do, such as `20 ธ.ค. 2569`.
#[must_use]
pub fn format_thai_date(date: Date) -> String {
    let month = match date.month() {
        Month::January => "ม.ค.",
        Month::February => "ก.พ.",
        Month::March => "มี.ค.",
        Month::April => "เม.ย.",
        Month::May => "พ.ค.",
        Month::June => "มิ.ย.",
        Month::July => "ก.ค.",
        Month::August => "ส.ค.",
        Month::September => "ก.ย.",
        Month::October => "ต.ค.",
        Month::November => "พ.ย.",
        Month::December => "ธ.ค.",
    };
    format!("{} {month} {}", date.day(), date.year() + BUDDHIST_ERA_OFFSET)
}

/// Converts an instant to Thai local time, which is UTC+7 all year.
#[must_use]
pub fn thai_time(instant: OffsetDateTime) -> OffsetDateTime {
    UtcOffset::from_hms(7, 0, 0).map_or(instant, |offset| instant.to_offset(offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_buddhist_year_and_thai_month() {
        let date = Date::from_calendar_date(2026, Month::December, 20).unwrap();
        assert_eq!(format_thai_date(date), "20 ธ.ค. 2569");
    }

    #[test]
    fn thai_time_can_fall_on_the_next_day() {
        let late = Date::from_calendar_date(2026, Month::December, 31).unwrap().with_hms(18, 30, 0).unwrap().assume_utc();
        let local = thai_time(late);
        assert_eq!((local.year(), local.day(), local.hour(), local.minute()), (2027, 1, 1, 30));
    }
}
