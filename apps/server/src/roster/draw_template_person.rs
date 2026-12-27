use super::generate_look::generate_look;
use crate::floor_plan::gender::Gender;

/// An agent file the office ships, whose person has a gender and no look yet, with a look generated
/// for `seed`, and the gender the person's name has to fit.
pub fn draw_template_person(template: &str, seed: &str) -> Result<(String, Gender), String> {
    let (line, gender) = [
        ("  gender: female\n", Gender::Female),
        ("  gender: male\n", Gender::Male),
    ]
    .into_iter()
    .find(|(line, _)| template.contains(line))
    .ok_or("person.gender: is required")?;
    let look = serde_norway::to_string(&generate_look(seed, gender)).map_err(|error| error.to_string())?;
    let look: String = look.lines().map(|line| format!("    {line}\n")).collect();

    Ok((template.replacen(line, &format!("{line}  look:\n{look}"), 1), gender))
}

#[cfg(test)]
mod tests {
    use super::draw_template_person;
    use crate::floor_plan::gender::Gender;
    use crate::roster::generate_look::generate_look;
    use crate::roster::parse_agent_markdown::parse_agent_markdown;

    #[test]
    fn writes_the_look_into_the_person() {
        let template = "---\nname: qa\nperson:\n  name: Alex\n  gender: female\n---\n\nTest it.\n";

        let (drawn, gender) = draw_template_person(template, "qa").unwrap();

        let (agent, _) = parse_agent_markdown(&drawn, "qa").unwrap();
        assert_eq!(gender, Gender::Female);
        assert_eq!(agent.person.unwrap().look, generate_look("qa", Gender::Female));
        assert!(draw_template_person("---\nname: qa\n---\n", "qa").is_err());
    }
}
