/// The files to write, by their path, and what they do for the project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleChange {
    pub files: Vec<(String, String)>,
    pub scoped: usize,
    pub moved: usize,
}

impl RuleChange {
    pub fn is_any(&self) -> bool {
        !self.files.is_empty()
    }

    pub fn describe(&self) -> String {
        if !self.is_any() {
            return "Its rules stay as they were.".to_owned();
        }

        let scoped = match self.scoped {
            0 => String::new(),
            1 => "One rules file now loads only with the files it is about. ".to_owned(),
            count => format!("{count} rules files now load only with the files they are about. "),
        };
        let moved = match self.moved {
            0 => String::new(),
            1 => "One section of CLAUDE.md is a rules file of its own. ".to_owned(),
            count => format!("{count} sections of CLAUDE.md are rules files of their own. "),
        };

        format!("Its rules are in order. {scoped}{moved}No rule was cut or changed.")
    }
}

#[cfg(test)]
mod tests {
    use super::RuleChange;

    #[test]
    fn tells_only_what_was_done() {
        let change = RuleChange {
            files: vec![("CLAUDE.md".to_owned(), String::new())],
            scoped: 5,
            moved: 0,
        };

        assert_eq!(
            change.describe(),
            "Its rules are in order. 5 rules files now load only with the files they are about. No rule was cut or changed."
        );
        assert_eq!(RuleChange::default().describe(), "Its rules stay as they were.");
    }
}
