/// What setup asks, with a hint on why or what for.
#[derive(Debug, Clone, Copy)]
pub struct Question<'a> {
    pub title: &'a str,
    pub hint: &'a str,
}
