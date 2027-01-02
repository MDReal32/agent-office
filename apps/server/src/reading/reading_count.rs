/// What a builder run took in before its first file change, or in all of it when it changed nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadingCount {
    /// The distinct files it read.
    pub files: usize,
    /// Its calls of Read, Grep, Glob and Bash.
    pub calls: usize,
    /// The characters of its first prompt and of its tools' results.
    pub characters: usize,
    /// Whether it changed a file at all.
    pub changed: bool,
}
