//! Totals, and the last month day by day.

use std::collections::BTreeMap;

use time::{Date, Duration};

/// How many days the chart shows, today included.
const SHOWN_DAYS: i64 = 30;

/// Totals of the whole platform.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DashboardStats {
    /// Users.
    pub signups: i64,
    /// Users with at least one active enrollment.
    pub customers: i64,
    /// Courses in every status.
    pub courses: i64,
    /// Lessons.
    pub lessons: i64,
}

/// New enrollments on one day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnrollmentDay {
    /// The day, in UTC.
    pub date: Date,
    /// How many began.
    pub enrollments: i64,
}

/// The first day of the chart.
#[must_use]
pub fn first_day(today: Date) -> Date {
    today.saturating_sub(Duration::days(SHOWN_DAYS - 1))
}

/// Every day of the chart, oldest first, with zero where nothing happened.
#[must_use]
pub fn fill_days(today: Date, counts: &BTreeMap<Date, i64>) -> Vec<EnrollmentDay> {
    let days =
        (0..SHOWN_DAYS).map(|number| first_day(today).saturating_add(Duration::days(number)));
    let filled = days.map(|date| EnrollmentDay {
        date,
        enrollments: counts.get(&date).copied().unwrap_or(0),
    });
    filled.collect()
}

#[cfg(test)]
mod tests {
    use time::Month;

    use super::*;

    #[test]
    fn shows_thirty_days_with_the_empty_ones() {
        let today = Date::from_calendar_date(2026, Month::March, 1).unwrap();
        let days = fill_days(today, &BTreeMap::from([(today, 3)]));
        assert_eq!(days.len(), 30);
        assert_eq!(days[0].date.to_string(), "2026-01-31");
        assert_eq!((days[29].date, days[29].enrollments), (today, 3));
        assert_eq!(days.iter().map(|day| day.enrollments).sum::<i64>(), 3);
    }
}
