use super::running_program::RunningProgram;

/// Whether `office` started the program, itself or through others that still run. A program whose starter
/// has ended belongs to nobody any more.
pub fn is_started_by(office: u32, program: &RunningProgram, programs: &[RunningProgram]) -> bool {
    let mut parent = program.parent_id;
    for _ in programs {
        let Some(process_id) = parent else {
            return false;
        };
        if process_id == office {
            return true;
        }
        parent = programs
            .iter()
            .find(|other| other.process_id == process_id)
            .and_then(|other| other.parent_id);
    }

    false
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::is_started_by;
    use crate::work::steps::running_program::RunningProgram;

    #[test]
    fn follows_the_starters_up_to_the_office() {
        let program = |process_id, parent_id| RunningProgram {
            process_id,
            parent_id,
            folder: PathBuf::new(),
        };
        let programs = [
            program(10, Some(1)),
            program(20, Some(10)),
            program(30, Some(20)),
            program(40, Some(1)),
            program(50, None),
            program(60, Some(70)),
            program(70, Some(60)),
        ];
        let started: Vec<u32> = programs
            .iter()
            .filter(|program| is_started_by(10, program, &programs))
            .map(|program| program.process_id)
            .collect();

        assert_eq!(started, [20, 30]);
    }
}
