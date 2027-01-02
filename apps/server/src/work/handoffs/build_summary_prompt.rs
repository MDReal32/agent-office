use super::describe_handoff::describe_handoff;
use super::handoff::Handoff;

pub fn build_summary_prompt(title: &str, first_run: usize, handoffs: &[Handoff]) -> String {
    let handoffs: Vec<String> = handoffs
        .iter()
        .enumerate()
        .map(|(index, handoff)| describe_handoff(first_run + index, handoff))
        .collect();

    format!(
        "Sum up these {} handoffs on the task “{title}”, oldest first.\n\n{}",
        handoffs.len(),
        handoffs.join("\n\n")
    )
}
