//
//! Defines [`Gregorian`].
//

use crate::is;

#[doc = crate::_tags!(time)]
/// The proleptic Gregorian calendar.
#[doc = crate::_doc_meta!{
    location("phys/time", struct Gregorian),
    test_size_of2(Gregorian = 0 align 1),
}]
#[must_use]
pub struct Gregorian;

impl Gregorian {
    /// Returns whether `year` is a leap year.
    ///
    /// Uses astronomical year numbering, including year 0.
    ///
    /// A leap year occurs every four years to help synchronize the calendar year
    /// with the solar year or the length of time it takes the Earth to complete
    /// its orbit around the Sun, which is about 365.25 days.
    ///
    /// A year is considered a leap year if it is divisible by 4 but not by 100,
    /// or if it is divisible by 400.
    #[must_use]
    pub const fn is_leap_year(year: i64) -> bool {
        // (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 // naive
        let d = is![year % 100 != 0, 4, 16];
        (year & (d - 1)) == 0
    }

    /// Converts days relative to the Unix epoch to a civil date.
    ///
    /// Returns `(year, month, day)`, with months and days numbered from 1.
    #[must_use]
    pub(crate) const fn civil_from_days(days: i64) -> (i64, u8, u8) {
        // Shift the epoch from 1970-01-01 to 0000-03-01.
        let z = days + 719_468;

        // 400-year era and day within era.
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);

        // Year within era and March-based year.
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;

        // Day within year.
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);

        // March-based month and day.
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };

        // Restore January-based year numbering.
        (y + (m <= 2) as i64, m as u8, d as u8)
    }
}
