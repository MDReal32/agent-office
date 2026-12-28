use crate::work::reports::red_flag_subject::RedFlagSubject;

/// Notes for people, in which such a word is only talked about.
const NOTES_ENDING: &str = ".md";

const FLAGS: [(RedFlagSubject, &[&str]); 4] = [
    (
        RedFlagSubject::SigningIn,
        &[
            "auth",
            "login",
            "signin",
            "signup",
            "session",
            "password",
            "oauth",
            "token",
            "jwt",
            "credential",
        ],
    ),
    (
        RedFlagSubject::Payments,
        &[
            "payment",
            "billing",
            "checkout",
            "stripe",
            "invoice",
            "subscription",
            "refund",
        ],
    ),
    (
        RedFlagSubject::StoredData,
        &["migration", "migrations", "schema", "prisma", "sql"],
    ),
    (
        RedFlagSubject::Permissions,
        &["permission", "role", "roles", "policy", "acl", "access", "guard"],
    ),
];

/// What the owner must know of before anything else, judged by the names of the changed files, since an
/// agent may overlook it.
pub fn find_red_flags(files: &[String]) -> Vec<String> {
    FLAGS
        .iter()
        .filter_map(|(subject, words)| {
            let touched: Vec<&str> = files
                .iter()
                .filter(|file| !file.ends_with(NOTES_ENDING))
                .filter(|file| split_words(file).iter().any(|word| is_one_of(word, words)))
                .map(String::as_str)
                .collect();
            let first = touched.first()?;
            let others = match touched.len() - 1 {
                0 => String::new(),
                1 => " and 1 more file".to_owned(),
                count => format!(" and {count} more files"),
            };
            Some(format!("{}: `{first}`{others}", subject.heading()))
        })
        .collect()
}

fn is_one_of(word: &str, words: &[&str]) -> bool {
    words
        .iter()
        .any(|known| word == *known || word.strip_suffix('s') == Some(known))
}

fn split_words(path: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut was_lowercase = false;
    for letter in path.chars() {
        let starts_word = letter.is_uppercase() && was_lowercase;
        if !letter.is_alphanumeric() || starts_word {
            words.push(String::new());
        }
        if letter.is_alphanumeric()
            && let Some(word) = words.last_mut()
        {
            word.extend(letter.to_lowercase());
        }
        was_lowercase = letter.is_lowercase();
    }

    words
}

#[cfg(test)]
mod tests {
    use super::find_red_flags;

    #[test]
    fn flags_files_by_the_words_in_their_names() {
        let files = [
            "src/userAuth/form.ts",
            "src/payments/card.ts",
            "src/payments/list.ts",
            "db/schema.sql",
            "src/author.ts",
            "src/enrolment.ts",
            "docs/handoffs/2026-12-27-session-faq.md",
        ]
        .map(str::to_owned);

        assert_eq!(
            find_red_flags(&files),
            [
                "Touches signing in: `src/userAuth/form.ts`",
                "Touches payments: `src/payments/card.ts` and 1 more file",
                "Touches stored data: `db/schema.sql`",
            ]
        );
    }
}
