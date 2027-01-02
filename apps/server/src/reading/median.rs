/// The middle one of `values`, or halfway between the middle two, and 0 when there are none.
pub fn median(mut values: Vec<usize>) -> f64 {
    values.sort_unstable();
    let upper = values.len() / 2;
    let lower = if values.len().is_multiple_of(2) {
        upper.saturating_sub(1)
    } else {
        upper
    };
    let (Some(&lower), Some(&upper)) = (values.get(lower), values.get(upper)) else {
        return 0.0;
    };

    (lower as f64 + upper as f64) / 2.0
}

#[cfg(test)]
mod tests {
    use super::median;

    #[test]
    fn takes_the_middle_value_or_halfway_between_the_middle_two() {
        assert_eq!(median(vec![9, 1, 5]), 5.0);
        assert_eq!(median(vec![4, 1, 9, 3]), 3.5);
        assert_eq!(median(vec![7]), 7.0);
        assert_eq!(median(Vec::new()), 0.0);
    }
}
