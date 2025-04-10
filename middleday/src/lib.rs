use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: i32) -> Option<Weekday> {
    // First determine if the year has an odd number of days
    let is_leap_year = NaiveDate::from_ymd_opt(year, 2, 29).is_some();
    
    if is_leap_year {
        // Leap years have 366 days (even), so no middle day
        None
    } else {
        // Regular years have 365 days (odd), so find the middle day
        // Middle of 365 days is the 183rd day (0-indexed) or 184th day (1-indexed)
        let middle_day_of_year = 183;
        
        // Create a date for January 1st of the given year
        if let Some(jan_first) = NaiveDate::from_ymd_opt(year, 1, 1) {
            // Add the middle day offset
            if let Some(middle_date) = jan_first.with_ordinal(middle_day_of_year + 1) {
                // Return the weekday
                Some(middle_date.weekday())
            } else {
                None
            }
        } else {
            None
        }
    }
}