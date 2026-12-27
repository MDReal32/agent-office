use sha2::{Digest, Sha256};

use super::constants::{BOTTOM_COLORS, HAIR_COLORS, MEN_HAIR, SKIN_COLORS, TOP_COLORS, WOMEN_HAIR};
use crate::floor_plan::gender::Gender;
use crate::floor_plan::person_look::PersonLook;

/// A look for an agent the office ships. The same `seed` always gives the same look, so an agent
/// doesn't change each time it is offered, and another one looks different.
pub fn generate_look(seed: &str, gender: Gender) -> PersonLook {
    let drawn = Sha256::digest(seed.as_bytes());
    let color = |palette: &[&str], index: usize| palette[usize::from(drawn[index]) % palette.len()].to_owned();
    let hair = match gender {
        Gender::Female => WOMEN_HAIR.as_slice(),
        Gender::Male => MEN_HAIR.as_slice(),
    };

    PersonLook {
        skin: color(&SKIN_COLORS, 0),
        hair: hair[usize::from(drawn[1]) % hair.len()],
        hair_color: color(&HAIR_COLORS, 2),
        top: color(&TOP_COLORS, 3),
        bottom: color(&BOTTOM_COLORS, 4),
        glasses: drawn[5] % 3 == 0,
        beard: gender == Gender::Male && drawn[6] % 5 < 2,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::generate_look;
    use crate::floor_plan::gender::Gender;

    #[test]
    fn stays_the_same_for_one_seed_and_differs_between_seeds() {
        let looks = |gender| (0..40).map(move |seed| generate_look(&format!("agent {seed}"), gender));
        let written = |gender| {
            looks(gender)
                .map(|look| serde_json::to_string(&look).unwrap())
                .collect::<Vec<_>>()
        };

        assert_eq!(written(Gender::Male), written(Gender::Male));
        assert_eq!(written(Gender::Female).iter().collect::<HashSet<_>>().len(), 40);
        assert!(looks(Gender::Male).any(|look| look.beard));
        assert!(looks(Gender::Male).any(|look| !look.beard));
        assert!(looks(Gender::Female).all(|look| !look.beard));
    }
}
