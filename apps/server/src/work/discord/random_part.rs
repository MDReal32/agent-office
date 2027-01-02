/// A random number from 0 to 1.
pub fn random_part() -> f64 {
    let mut byte = [0];
    if let Err(error) = getrandom::fill(&mut byte) {
        tracing::warn!(%error, "the system gives no random numbers");
    }

    f64::from(byte[0]) / f64::from(u8::MAX)
}
