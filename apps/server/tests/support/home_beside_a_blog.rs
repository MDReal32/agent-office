use super::scripted_claude::Script;
use super::work_office::{WorkOffice, create_repository, git};

/// What the owner has on GitHub: the shop, a blog and three that can't be connected or aren't the one meant.
pub const REPOSITORIES: [&str; 5] = ["shop", "blog", "blog-admin", "old", "theirs"];

/// A home that is a git repository with a shop, and a blog the owner has on GitHub.
pub fn home_beside_a_blog(script: Script) -> WorkOffice {
    let office = WorkOffice::start_home_of(&["shop"], script);
    let root = office.root().canonicalize().unwrap();
    create_repository(&root, "blog");
    office.github.show_repositories(&REPOSITORIES, &root);
    let home = office.home();
    git(&home, &["init", "--quiet", "-b", "main"]);
    git(&home, &["config", "user.name", "Owner"]);
    git(&home, &["config", "user.email", "owner@example.com"]);
    git(&home, &["add", "office.yml"]);
    git(&home, &["commit", "--quiet", "-m", "home"]);

    office
}
