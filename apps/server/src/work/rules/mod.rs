//! The rules a project brings for agents, `CLAUDE.md` and `.claude/rules`, put in order when the
//! office first loads it: every rule stays, word for word, and loads only with the files it is about.

pub mod arrange_rules;
pub mod constants;
pub mod cut_section;
pub mod format_paths;
pub mod has_import;
pub mod is_rule_file;
pub mod is_within;
pub mod list_unscoped_rules;
pub mod move_links;
pub mod moved_section;
pub mod rule_change;
pub mod rules_report;
pub mod scoped_rule;
