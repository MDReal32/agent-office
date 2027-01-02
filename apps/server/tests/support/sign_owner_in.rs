use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode, Url};

use super::serve_github_check::OWNER_CODE;

/// Does in the browser what the owner does when setup opens `link`: goes to GitHub and comes back.
/// Before that, somebody tries a link they made up, and GitHub sends the owner back with a code it
/// doesn't take.
pub async fn sign_owner_in(link: String) {
    let browser = Client::builder().redirect(Policy::none()).build().unwrap();
    let made_up = format!("{}/made-up", link.rsplit_once('/').unwrap().0);
    assert_eq!(
        browser.get(made_up).send().await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    assert_eq!(come_back(&browser, &link, "old-code").await, StatusCode::UNAUTHORIZED);
    assert_eq!(come_back(&browser, &link, OWNER_CODE).await, StatusCode::OK);
}

async fn come_back(browser: &Client, link: &str, code: &str) -> StatusCode {
    let sent = browser.get(link).send().await.unwrap();
    assert_eq!(sent.status(), StatusCode::SEE_OTHER);
    let github = Url::parse(sent.headers()["location"].to_str().unwrap()).unwrap();
    let asked = |name: &str| {
        let pair = github.query_pairs().find(|(known, _)| known == name);
        pair.unwrap().1.into_owned()
    };
    assert_eq!(asked("client_id"), "Iv1.right");
    let mut back = Url::parse(&asked("redirect_uri")).unwrap();
    assert_eq!(back.path(), "/ooauth2/callback/github");
    back.query_pairs_mut()
        .append_pair("code", code)
        .append_pair("state", &asked("state"));

    browser.get(back).send().await.unwrap().status()
}
