/// What a running step lets its caller know at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StepProgress<'a> {
    Session(&'a str),
    /// What the session cost so far, in dollars.
    Cost(f64),
}
