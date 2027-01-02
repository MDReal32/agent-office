mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agent_office::work::chat::post_due_notes::post_due_notes;
use agent_office::work::production::look_at_production::look_at_production;
use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use futures_util::FutureExt;

use support::play_good_agent::play_good_agent;
use support::work_office::WorkOffice;

const DOWN: &str = "🔴 shop is down in production: it answers with error 503. Bringing it back is yours, I can't \
                    touch production. Want us to look for the cause? Say “shop: find out why production is down”.";

const TEN_HOURS_AND_A_HALF: i64 = 37_800;

/// A product that breaks and recovers with the flag, and its address.
async fn serve_product(is_broken: &Arc<AtomicBool>) -> String {
    let is_broken = is_broken.clone();
    let page = move || async move {
        if is_broken.load(Ordering::Relaxed) {
            StatusCode::SERVICE_UNAVAILABLE
        } else {
            StatusCode::OK
        }
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let pages = Router::new().route("/", get(page));
    tokio::spawn(async move { axum::serve(listener, pages).await.unwrap() });

    format!("http://{address}")
}

async fn open_shop(url: &str) -> WorkOffice {
    let config = format!("\nwork:\n  projects:\n    shop:\n      production:\n        url: {url}\n");

    WorkOffice::start_with(&config, Arc::new(|turn| play_good_agent(turn).boxed()))
}

async fn look(office: &WorkOffice, url: &str) {
    look_at_production(&office.state.work.tools, url).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_the_owner_once_and_at_night_that_production_is_down() {
    let is_broken = Arc::new(AtomicBool::new(true));
    let url = serve_product(&is_broken).await;
    let mut office = open_shop(&url).await;
    office.pass_time(TEN_HOURS_AND_A_HALF + 7200);

    look(&office, &url).await;
    office.pass_time(120);
    look(&office, &url).await;
    post_due_notes(&office.state.work.tools).unwrap();
    assert!(office.chat().is_empty(), "a short break isn't an outage");

    office.pass_time(60);
    look(&office, &url).await;
    post_due_notes(&office.state.work.tools).unwrap();
    assert_eq!(office.chat(), [("pm-coordinator".to_owned(), DOWN.to_owned())]);

    office.restart().await;
    office.pass_time(540);
    look(&office, &url).await;
    is_broken.store(false, Ordering::Relaxed);
    look(&office, &url).await;
    look(&office, &url).await;
    assert_eq!(
        office.told(),
        ["shop is back up. It was down for about 12 minutes."],
        "one outage is told once, also after a restart"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn says_nothing_of_a_short_break() {
    let is_broken = Arc::new(AtomicBool::new(true));
    let url = serve_product(&is_broken).await;
    let office = open_shop(&url).await;

    look(&office, &url).await;
    is_broken.store(false, Ordering::Relaxed);
    office.pass_time(60);
    look(&office, &url).await;
    is_broken.store(true, Ordering::Relaxed);
    office.pass_time(180);
    look(&office, &url).await;

    assert!(office.told().is_empty());
}
