use super::constants::SIMILAR_REPOSITORIES;
use super::found_repositories::FoundRepositories;
use super::github_repository::GithubRepository;

/// Finds the repository the owner means by its name, by `owner/name` or by its address.
pub fn find_repository(words: &str, repositories: Vec<GithubRepository>) -> FoundRepositories {
    let wanted = read_address(words);
    let mut same = Vec::new();
    let mut similar = Vec::new();
    for repository in repositories {
        let full_name = repository.full_name.to_lowercase();
        let name = repository.name().to_lowercase();
        let wanted_name = wanted.rsplit('/').next().unwrap_or_default();
        if full_name == wanted || name == wanted {
            same.push(repository);
        } else if !wanted_name.is_empty() && (name.contains(wanted_name) || wanted_name.contains(&name)) {
            similar.push(repository.full_name);
        }
    }
    match same.len() {
        0 => {
            similar.truncate(SIMILAR_REPOSITORIES);
            FoundRepositories::None(similar)
        }
        1 => FoundRepositories::One(Box::new(same.remove(0))),
        _ => FoundRepositories::Several(same.into_iter().map(|repository| repository.full_name).collect()),
    }
}

fn read_address(words: &str) -> String {
    let words = words.trim().trim_end_matches('/').to_lowercase();
    let words = words.strip_suffix(".git").unwrap_or(&words);
    let is_address = words.contains("://") || words.contains('@');
    if !is_address {
        return words.to_owned();
    }
    let parts: Vec<&str> = words.rsplit(['/', ':']).take(2).collect();

    parts.into_iter().rev().collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::{FoundRepositories, GithubRepository, find_repository};

    fn repositories() -> Vec<GithubRepository> {
        [
            "example-org/shop",
            "octocat/shop",
            "example-org/shop-admin",
            "example-org/Blog",
        ]
        .map(|full_name| GithubRepository {
            full_name: full_name.to_owned(),
            description: None,
            private: true,
            archived: false,
            default_branch: "main".to_owned(),
            pushed_at: None,
            html_url: format!("https://github.com/{full_name}"),
            can_push: Some(true),
        })
        .to_vec()
    }

    #[test]
    fn knows_a_repository_by_its_name_and_by_every_form_of_its_address() {
        for words in [
            "blog",
            " Example-Org/blog ",
            "https://github.com/example-org/blog",
            "https://github.com/example-org/blog.git/",
            "git@github.com:example-org/blog.git",
        ] {
            let FoundRepositories::One(found) = find_repository(words, repositories()) else {
                panic!("{words} wasn't found");
            };
            assert_eq!(found.full_name, "example-org/Blog");
        }
    }

    #[test]
    fn never_picks_one_of_several_or_a_similar_one_by_itself() {
        assert_eq!(
            find_repository("shop", repositories()),
            FoundRepositories::Several(vec!["example-org/shop".to_owned(), "octocat/shop".to_owned()])
        );
        assert_eq!(
            find_repository("admin", repositories()),
            FoundRepositories::None(vec!["example-org/shop-admin".to_owned()])
        );
        assert_eq!(find_repository("", repositories()), FoundRepositories::None(Vec::new()));
    }
}
