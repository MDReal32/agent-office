/// What the office wants of a running step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOrder {
    GoOn,
    /// Save and stop, within the grace period.
    Save,
    /// Stop at once: the owner cancelled it.
    Cancel,
}
