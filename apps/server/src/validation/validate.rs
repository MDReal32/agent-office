/// What serde can't check about a request body, such as a field that must not be empty.
pub trait Validate {
    fn validate(&self) -> Result<(), String>;
}
