use super::is_repository_name::is_repository_name;
use super::read_repository_words::read_repository_words;

const DISCONNECT_WORDS: [&str; 4] = ["disconnect", "/disconnect", "отключи", "отключить"];

const REMOVE_WORDS: [&str; 2] = ["remove", "убери"];

const PLACE_WORDS: [&str; 5] = ["from", "office", "из", "от", "офиса"];

/// Azerbaijani names the repository first, with one of `NAME_ENDINGS` after a hyphen, and the verb last.
const TAKE_OUT_WORDS: [&str; 2] = ["ayır", "çıxar"];

const FROM_OFFICE: &str = "ofisdən";

const NAME_ENDINGS: [&str; 8] = ["u", "ü", "ı", "i", "nu", "nü", "nı", "ni"];

/// Whether a message only wants a repository out of the office, such as “disconnect shop”, “remove shop
/// from the office” or “shop-u çıxar”. “remove shop” alone may be any wish, so it isn't one.
pub fn is_disconnect_command(text: &str) -> bool {
    let words = read_repository_words(text);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let name = match words.as_slice() {
        [verb, name] if DISCONNECT_WORDS.contains(verb) => Some(*name),
        [verb, name, from, office]
            if (DISCONNECT_WORDS.contains(verb) || REMOVE_WORDS.contains(verb))
                && PLACE_WORDS.contains(from)
                && PLACE_WORDS.contains(office) =>
        {
            Some(*name)
        }
        [name, verb] | [name, FROM_OFFICE, verb] | [FROM_OFFICE, name, verb] if TAKE_OUT_WORDS.contains(verb) => name
            .rsplit_once('-')
            .filter(|(_, ending)| NAME_ENDINGS.contains(ending))
            .map(|(name, _)| name),
        _ => None,
    };

    name.is_some_and(is_repository_name)
}

#[cfg(test)]
mod tests {
    use super::is_disconnect_command;

    #[test]
    fn hears_that_the_owner_wants_a_repository_out() {
        for text in [
            "disconnect shop",
            "Disconnect shop.",
            "/disconnect shop",
            "pls disconnect the shop repo",
            "disconnect shop from the office",
            "remove shop from the office",
            "Remove “shop” from office, please.",
            "отключи shop",
            "отключить shop",
            "отключи shop от офиса",
            "убери shop из офиса",
            "shop-u ofisdən ayır",
            "shop-u çıxar",
            "Shop-u ofisdən çıxar.",
            "ofisdən shop-u ayır",
            "blog-ü çıxar",
            "docs-ı ayır",
            "web-i çıxar",
            "api-ni ofisdən çıxar",
            "agent-office-i çıxar",
        ] {
            assert!(is_disconnect_command(text), "{text}");
        }
    }

    #[test]
    fn leaves_every_other_wish_alone() {
        for text in [
            "connect shop",
            "disconnect",
            "/disconnect",
            "disconnect it",
            "remove shop",
            "убери shop",
            "please remove the old banner",
            "remove the wish list from the shop",
            "remove shop from the cart",
            "disconnect the shop from stripe",
            "what happens if I disconnect shop",
            "ayır",
            "shop çıxar",
            "-u çıxar",
            "shop-dan çıxar",
            "səhvi çıxar",
            "shop",
        ] {
            assert!(!is_disconnect_command(text), "{text}");
        }
    }

    #[test]
    fn hears_no_command_behind_a_projects_name() {
        for text in [
            "shop: disconnect blog",
            "shop - disconnect blog",
            "shop disconnect blog",
            "shop: remove blog from the office",
            "shop: отключи blog",
            "shop: blog-u ofisdən ayır",
            "shop blog-u çıxar",
        ] {
            assert!(!is_disconnect_command(text), "{text}");
        }
    }

    #[test]
    fn hears_no_command_with_a_second_name_anywhere_inside() {
        for phrase in [
            "disconnect blog",
            "remove blog from the office",
            "отключи blog",
            "убери blog из офиса",
            "blog-u ofisdən ayır",
            "blog-u çıxar",
        ] {
            let words: Vec<&str> = phrase.split(' ').collect();
            for place in 0..=words.len() {
                let mut words = words.clone();
                words.insert(place, "shop");
                let text = words.join(" ");

                assert!(!is_disconnect_command(&text), "{text}");
            }
        }
    }
}
