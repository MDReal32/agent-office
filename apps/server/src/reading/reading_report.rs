use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::builder_run::BuilderRun;
use super::constants::NO_BUILDER_RUNS;
use super::describe_reading_day::describe_reading_day;

/// What the office's builders took in before their first change: one line for each project and day a run
/// began on in `zone`, with how many runs there were, how many of them ended without a change, and the
/// medians of the files, calls and characters of the others. A closing line counts the transcripts that
/// couldn't be read.
pub fn reading_report(runs: &[BuilderRun], unreadable: usize, zone: &TimeZone) -> String {
    let mut days: BTreeMap<(&str, Date), Vec<&BuilderRun>> = BTreeMap::new();
    for run in runs {
        let day = run.started.to_zoned_datetime(zone.clone()).date();
        days.entry((&run.project, day)).or_default().push(run);
    }
    let mut lines: Vec<String> = days
        .into_iter()
        .map(|((project, day), runs)| describe_reading_day(project, day, &runs))
        .collect();
    if lines.is_empty() {
        lines.push(NO_BUILDER_RUNS.to_owned());
    }
    match unreadable {
        0 => {}
        1 => lines.push("1 transcript couldn't be read and was skipped.".to_owned()),
        _ => lines.push(format!("{unreadable} transcripts couldn't be read and were skipped.")),
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use jiff::tz::{self, TimeZone};

    use super::reading_report;
    use crate::reading::builder_run::BuilderRun;
    use crate::reading::constants::NO_BUILDER_RUNS;
    use crate::reading::reading_count::ReadingCount;

    fn run(project: &str, started: &str, [files, calls, characters]: [usize; 3], changed: bool) -> BuilderRun {
        BuilderRun {
            project: project.to_owned(),
            started: started.parse().unwrap(),
            count: ReadingCount {
                files,
                calls,
                characters,
                changed,
            },
        }
    }

    #[test]
    fn gives_each_project_and_day_a_line_with_its_runs_and_their_medians() {
        let runs = [
            run("shop", "2026-12-20T09:00:00Z", [2, 5, 100], true),
            run("cart", "2026-12-20T10:00:00Z", [3, 7, 50], true),
            run("shop", "2026-12-21T09:00:00Z", [1, 1, 1], true),
            run("cart", "2026-12-20T11:00:00Z", [1, 2, 10], true),
            run("shop", "2026-12-20T15:00:00Z", [4, 8, 301], true),
            run("cart", "2026-12-20T12:00:00Z", [9, 9, 9000], true),
        ];

        assert_eq!(
            reading_report(&runs, 0, &TimeZone::UTC),
            "cart on 2026-12-20: 3 builder runs. Before the first change: a median of 3 files, 7 calls and 50 characters.\n\
             shop on 2026-12-20: 2 builder runs. Before the first change: a median of 3 files, 6.5 calls and 200.5 characters.\n\
             shop on 2026-12-21: 1 builder run. Before the first change: a median of 1 file, 1 call and 1 character."
        );
    }

    #[test]
    fn counts_the_runs_that_ended_without_a_change_apart_from_the_medians() {
        let runs = [
            run("shop", "2026-12-20T09:00:00Z", [2, 5, 100], true),
            run("shop", "2026-12-20T10:00:00Z", [30, 40, 5000], false),
            run("cart", "2026-12-20T10:00:00Z", [3, 4, 5], false),
        ];

        assert_eq!(
            reading_report(&runs, 0, &TimeZone::UTC),
            "cart on 2026-12-20: 1 builder run (1 ended without a change).\n\
             shop on 2026-12-20: 2 builder runs (1 ended without a change). Before the first change: a median of 2 files, 5 calls and 100 characters."
        );
    }

    #[test]
    fn says_no_builder_runs_are_kept_when_there_are_none() {
        assert_eq!(reading_report(&[], 0, &TimeZone::UTC), NO_BUILDER_RUNS);
        assert_eq!(
            reading_report(&[], 1, &TimeZone::UTC),
            format!("{NO_BUILDER_RUNS}\n1 transcript couldn't be read and was skipped.")
        );
    }

    #[test]
    fn closes_with_the_transcripts_that_couldnt_be_read() {
        let runs = [run("shop", "2026-12-20T09:00:00Z", [0, 0, 7], true)];

        assert_eq!(
            reading_report(&runs, 3, &TimeZone::UTC),
            "shop on 2026-12-20: 1 builder run. Before the first change: a median of 0 files, 0 calls and 7 characters.\n\
             3 transcripts couldn't be read and were skipped."
        );
    }

    #[test]
    fn counts_a_run_on_the_day_it_began_in_the_time_zone() {
        let runs = [run("shop", "2026-12-20T23:30:00Z", [1, 1, 1], false)];

        assert_eq!(
            reading_report(&runs, 0, &TimeZone::fixed(tz::offset(1))),
            "shop on 2026-12-21: 1 builder run (1 ended without a change)."
        );
    }
}
