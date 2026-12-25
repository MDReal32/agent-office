use jiff::civil::Time;

/// Whether a time of day lies in the hours the owner isn't disturbed, which may go over midnight. The
/// same time twice means there are none.
pub fn is_quiet_time(time: Time, from: Time, to: Time) -> bool {
    if from <= to {
        return from <= time && time < to;
    }

    time >= from || time < to
}

#[cfg(test)]
mod tests {
    use jiff::civil::time;

    use super::is_quiet_time;

    #[test]
    fn knows_hours_within_a_day_and_over_midnight() {
        let (midnight, nine, ten) = (time(0, 0, 0, 0), time(9, 0, 0, 0), time(22, 0, 0, 0));

        assert!(is_quiet_time(midnight, midnight, nine));
        assert!(is_quiet_time(time(8, 59, 0, 0), midnight, nine));
        assert!(!is_quiet_time(nine, midnight, nine));
        assert!(is_quiet_time(time(23, 0, 0, 0), ten, nine));
        assert!(is_quiet_time(time(1, 0, 0, 0), ten, nine));
        assert!(!is_quiet_time(time(12, 0, 0, 0), ten, nine));
        assert!(!is_quiet_time(nine, nine, nine));
    }
}
