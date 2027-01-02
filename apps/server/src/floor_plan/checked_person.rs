use super::checked_text::checked_text;
use super::is_hex_color::is_hex_color;
use super::person::Person;

/// The person with their name trimmed, or why they can't be drawn: an empty name or a colour that
/// is no `#rrggbb` hex.
pub fn checked_person(person: Person) -> Result<Person, String> {
    let look = &person.look;
    let colors = [
        ("person.look.skin", &look.skin),
        ("person.look.hairColor", &look.hair_color),
        ("person.look.top", &look.top),
        ("person.look.bottom", &look.bottom),
    ];
    if let Some((field, _)) = colors.iter().find(|(_, color)| !is_hex_color(color)) {
        return Err(format!("{field}: must be a #rrggbb colour"));
    }

    Ok(Person {
        name: checked_text("person.name", person.name)?,
        ..person
    })
}
