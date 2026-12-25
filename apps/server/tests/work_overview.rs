mod support;

use agent_office::work::tasks::feature::Feature;
use axum::http::{Method, StatusCode};

use support::constants::API;
use support::roster_office::RosterOffice;

#[tokio::test]
async fn shows_the_work_to_everyone_signed_in_and_to_nobody_else() {
    let office = RosterOffice::start().await;
    let store = &office.office.state.work.tools.store;
    store.add_feature(Feature::new("shop", "Add a wish list")).unwrap();

    let path = format!("{API}/work");
    let seen = office.office.request(Method::GET, &path, &office.member, None).await;
    let refused = office.office.get(&path, None).await;

    assert_eq!(seen.status, StatusCode::OK, "{}", seen.text);
    assert_eq!(seen.body["isPaused"], false);
    assert_eq!(seen.body["features"][0]["request"], "Add a wish list");
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
}
