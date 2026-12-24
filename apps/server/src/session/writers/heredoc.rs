/// A heredoc opened by its marker, such as `<<'EOF'`, `<<EOF` or `<<-EOF`: the line that closes it,
/// whether its delimiter is quoted, which has the shell take its text as it is, and whether tabs may
/// stand before the closing line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heredoc {
    pub delimiter: String,
    pub quoted: bool,
    pub strips_tabs: bool,
}

impl Heredoc {
    pub fn is_closed_by(&self, line: &str) -> bool {
        let line = if self.strips_tabs {
            line.trim_start_matches('\t')
        } else {
            line
        };

        line == self.delimiter
    }
}
