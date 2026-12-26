/// What a look at a product's page told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageState {
    Up,
    /// Down, and in which way.
    Down(String),
    /// This computer has no connection, so nothing is known about the product.
    Unknown,
}
