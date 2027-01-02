mod support;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use support::constants::{FOREIGN_HOST, OFFICE_HOST};
use support::test_office::TestOffice;

const PAGE_HTML: &str = "<!doctype html><title>Agent office</title><div id=\"root\"></div>";
const PAGE_SCRIPT: &str = "console.info('office');";

fn start_office() -> (TestOffice, tempfile::TempDir) {
    let page = tempfile::tempdir().unwrap();
    std::fs::create_dir(page.path().join("assets")).unwrap();
    std::fs::write(page.path().join("index.html"), PAGE_HTML).unwrap();
    std::fs::write(page.path().join("assets/index.js"), PAGE_SCRIPT).unwrap();

    (TestOffice::start_serving_page(page.path().to_path_buf()), page)
}

#[tokio::test]
async fn serves_the_page_at_the_root_without_a_sign_in() {
    let (office, _page) = start_office();

    let response = office.get("/", None).await;

    assert_eq!((response.status, response.text.as_str()), (StatusCode::OK, PAGE_HTML));
}

#[tokio::test]
async fn serves_the_page_files() {
    let (office, _page) = start_office();

    let response = office.get("/assets/index.js", None).await;

    assert_eq!((response.status, response.text.as_str()), (StatusCode::OK, PAGE_SCRIPT));
}

#[tokio::test]
async fn answers_the_page_own_routes_such_as_the_github_callback_with_the_page() {
    let (office, _page) = start_office();

    let response = office.get("/ooauth2/callback/github?code=x&state=y", None).await;

    assert_eq!((response.status, response.text.as_str()), (StatusCode::OK, PAGE_HTML));
}

#[tokio::test]
async fn refuses_the_page_for_a_host_that_is_not_loopback() {
    let (office, _page) = start_office();

    assert_eq!(
        office.get_from("/", FOREIGN_HOST, None).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        office.get_from("/assets/index.js", FOREIGN_HOST, None).await.status,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn answers_404_for_a_file_the_page_does_not_have_or_one_outside_it() {
    let (office, _page) = start_office();

    for path in ["/assets/nope.js", "/favicon.ico", "/../Cargo.toml"] {
        let response = office.get(path, None).await;

        assert_eq!(response.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(response.body["message"], format!("Cannot GET {path}"));
    }
}

#[tokio::test]
async fn sends_the_request_id_and_the_security_headers() {
    let (office, _page) = start_office();
    let request = Request::get("/")
        .header(header::HOST, OFFICE_HOST)
        .header("x-request-id", "caller-request-1")
        .body(Body::empty())
        .unwrap();

    let response = office.send_raw(request).await;

    let headers = response.headers();
    assert_eq!(headers["x-request-id"], "caller-request-1");
    assert_eq!(headers["x-frame-options"], "DENY");
    let policy = headers["content-security-policy"].to_str().unwrap();
    assert!(policy.contains("connect-src 'self';"), "{policy}");
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert!(headers["x-response-time"].to_str().unwrap().ends_with("ms"));
}
