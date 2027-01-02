use std::sync::Arc;

use tokio::sync::Mutex;

use super::program_runner::ProgramRunner;

/// Runs one program at a time and lets each run to its end, even when whoever asked for it stops
/// waiting. So nothing still changes files once `finished` answers.
#[derive(Debug)]
pub struct FinishingPrograms {
    pub runner: ProgramRunner,
    running: Arc<Mutex<()>>,
}

impl FinishingPrograms {
    pub fn new(programs: &ProgramRunner) -> Self {
        let running = Arc::new(Mutex::new(()));
        let programs = programs.clone();
        let turn = running.clone();
        let runner = ProgramRunner::new(move |program, args, directory| {
            let programs = programs.clone();
            let turn = turn.clone();
            Box::pin(async move {
                let turn = turn.lock_owned().await;
                let ran = tokio::spawn(async move {
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    let ran = programs.run(program, &args, &directory).await;
                    drop(turn);
                    ran
                });

                ran.await
                    .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
            })
        });

        Self { runner, running }
    }

    pub async fn finished(&self) {
        drop(self.running.lock().await);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::FinishingPrograms;
    use crate::programs::program_runner::ProgramRunner;

    #[tokio::test]
    async fn lets_a_program_end_that_nobody_waits_for_any_more() {
        let has_ended = Arc::new(AtomicBool::new(false));
        let ended = has_ended.clone();
        let programs = FinishingPrograms::new(&ProgramRunner::new(move |_, _, _| {
            let ended = ended.clone();
            Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(100)).await;
                ended.store(true, Ordering::Relaxed);
                Ok(String::new())
            })
        }));
        let directory = std::env::temp_dir();

        let run = programs.runner.run("git", &[], &directory);
        assert!(tokio::time::timeout(Duration::from_millis(10), run).await.is_err());
        assert!(!has_ended.load(Ordering::Relaxed));

        programs.finished().await;
        assert!(has_ended.load(Ordering::Relaxed));
    }
}
