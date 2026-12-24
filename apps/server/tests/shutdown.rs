mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_office::events::office_event_bus::OfficeEventBus;
use agent_office::launch::serve_office::serve_office;
use axum::Router;
use axum::routing::get;
use support::chat_office::ChatOffice;
use support::constants::API;
use tokio::net::TcpListener;
use tokio::sync::{Notify, oneshot};

const SOON: Duration = Duration::from_secs(2);

#[tokio::test]
async fn a_stop_ends_the_open_event_streams_and_the_office() {
    let office = ChatOffice::start().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let served = tokio::spawn(serve_office(
        listener,
        office.office.router(),
        office.office.events(),
        async move { stopped.await.unwrap() },
    ));
    let mut stream = reqwest::Client::new()
        .get(format!("http://{address}{API}/events"))
        .header("authorization", &office.authorization)
        .send()
        .await
        .unwrap();
    assert_eq!(stream.status(), 200);
    assert!(stream.chunk().await.unwrap().is_some());

    stop.send(()).unwrap();

    let ended = tokio::time::timeout(SOON, async { while stream.chunk().await.unwrap().is_some() {} }).await;
    assert!(ended.is_ok(), "the event stream stayed open");
    let finished = tokio::time::timeout(SOON, served).await;
    finished.expect("the office kept running").unwrap().unwrap();
}

#[tokio::test]
async fn a_request_that_never_ends_does_not_keep_a_stopped_office_running() {
    let reached = Arc::new(Notify::new());
    let handler_reached = reached.clone();
    let router = Router::new().route(
        "/",
        get(|| async move {
            handler_reached.notify_one();
            std::future::pending::<()>().await;
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let served = tokio::spawn(serve_office(
        listener,
        router,
        Arc::new(OfficeEventBus::default()),
        async move { stopped.await.unwrap() },
    ));
    let request = tokio::spawn(reqwest::get(format!("http://{address}/")));
    reached.notified().await;
    tokio::time::pause();

    stop.send(()).unwrap();

    served.await.unwrap().unwrap();
    request.abort();
}
