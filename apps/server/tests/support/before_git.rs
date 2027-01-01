/// What a test has happen just before every git call that has `word`, as when someone changes the office's
/// folder while the office is at work in it.
pub struct BeforeGit {
    pub word: String,
    pub happen: Box<dyn Fn() + Send + Sync>,
}
