use std::path::Path;

use super::constants::INSTRUCTIONS_FILE;
use super::cut_section::cut_section;
use super::format_paths::format_paths;
use super::has_import::has_import;
use super::is_rule_file::is_rule_file;
use super::is_within::is_within;
use super::move_links::move_links;
use super::rule_change::RuleChange;
use super::rules_report::RulesReport;

/// Puts the rules in the project at `root` in order as an agent answered. It only adds `paths` and
/// moves whole sections, so no rule is lost or said differently, and leaves alone what it can't do
/// safely.
pub fn arrange_rules(root: &Path, report: &RulesReport) -> RuleChange {
    let mut change = RuleChange::default();
    for rule in &report.scoped {
        if rule.paths.is_empty()
            || !is_rule_file(&rule.file)
            || !is_within(root, &rule.file)
            || is_written(&change, &rule.file)
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(&rule.file)) else {
            continue;
        };
        if text.trim_start_matches('\u{feff}').starts_with("---") {
            continue;
        }
        change
            .files
            .push((rule.file.clone(), format!("{}{text}", format_paths(&rule.paths))));
        change.scoped += 1;
    }

    let Ok(before) = std::fs::read_to_string(root.join(INSTRUCTIONS_FILE)) else {
        return change;
    };
    if !is_within(root, INSTRUCTIONS_FILE) {
        return change;
    }
    let mut instructions = before;
    for moved in &report.moved {
        let is_free = is_rule_file(&moved.file)
            && root.join(&moved.file).symlink_metadata().is_err()
            && is_within(root, &moved.file)
            && !is_written(&change, &moved.file);
        if !is_free {
            continue;
        }
        let Some((rest, section)) = cut_section(&instructions, &moved.heading) else {
            continue;
        };
        if section.contains("](#") || has_import(&section, root) {
            continue;
        }
        let paths = if moved.paths.is_empty() {
            String::new()
        } else {
            format_paths(&moved.paths)
        };
        let section = move_links(section.trim_end(), &moved.file, root);
        change.files.push((moved.file.clone(), format!("{paths}{section}\n")));
        change.moved += 1;
        instructions = rest;
    }
    if change.moved > 0 {
        change.files.push((INSTRUCTIONS_FILE.to_owned(), instructions));
    }

    change
}

fn is_written(change: &RuleChange, path: &str) -> bool {
    change.files.iter().any(|(file, _)| file == path)
}

#[cfg(test)]
mod tests {
    use super::arrange_rules;
    use crate::work::rules::moved_section::MovedSection;
    use crate::work::rules::rules_report::RulesReport;
    use crate::work::rules::scoped_rule::ScopedRule;

    #[test]
    fn keeps_every_word_and_loads_it_with_its_files() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".claude/rules")).unwrap();
        for (file, text) in [
            (".claude/rules/vite.md", "# Vite\n\n- Build to `build`.\n"),
            (".claude/rules/nx.md", "---\npaths:\n  - \"nx.json\"\n---\n\n# Nx\n"),
            (
                "CLAUDE.md",
                "# Shop\n\n## Database\n\nSee [it](CLAUDE.md).\n\n## Index\n\n[Up](#shop)\n",
            ),
        ] {
            std::fs::write(root.path().join(file), text).unwrap();
        }
        let scoped = |file: &str| ScopedRule {
            file: file.to_owned(),
            paths: vec!["**/vite.config.ts".to_owned()],
        };
        let moved = |heading: &str, file: &str| MovedSection {
            heading: heading.to_owned(),
            file: file.to_owned(),
            paths: vec!["db/**/*".to_owned()],
        };

        let change = arrange_rules(
            root.path(),
            &RulesReport {
                scoped: vec![
                    scoped(".claude/rules/vite.md"),
                    scoped(".claude/rules/nx.md"),
                    scoped(".claude/rules/gone.md"),
                    scoped("CLAUDE.md"),
                ],
                moved: vec![
                    moved("## Database", ".claude/rules/vite.md"),
                    moved("## Database", ".claude/rules/database.md"),
                    moved("## Index", ".claude/rules/index.md"),
                ],
            },
        );

        assert_eq!((change.scoped, change.moved), (1, 1));
        assert_eq!(
            change.files,
            [
                (
                    ".claude/rules/vite.md".to_owned(),
                    "---\npaths:\n  - \"**/vite.config.ts\"\n---\n\n# Vite\n\n- Build to `build`.\n".to_owned()
                ),
                (
                    ".claude/rules/database.md".to_owned(),
                    "---\npaths:\n  - \"db/**/*\"\n---\n\n## Database\n\nSee [it](../../CLAUDE.md).\n".to_owned()
                ),
                ("CLAUDE.md".to_owned(), "# Shop\n\n## Index\n\n[Up](#shop)\n".to_owned()),
            ]
        );
    }
}
