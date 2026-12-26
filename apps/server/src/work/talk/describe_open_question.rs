use super::question::Question;

/// What an agent whose question is open is told about it when it goes on.
pub fn describe_open_question(question: &Question) -> String {
    let next = if question.has_answer {
        "Somebody answered, as the thread shows. When that settles it, close it with `decide`. When you disagree or need more, `say` so; if you can't go on without the answer, end with `waiting` again."
    } else {
        "Nobody has answered yet. Go on with what doesn't depend on it, decide it yourself with `decide`, or end with `waiting` again."
    };

    format!("You asked: {}\n\n{next}", question.text)
}
