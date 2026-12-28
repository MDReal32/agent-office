use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

/// A page of a title and one sentence, for the browser setup sent to GitHub. Neither may hold what
/// somebody sent: they go into the page as they are.
pub fn show_sign_in_page(status: StatusCode, title: &str, text: &str) -> Response {
    let page = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
:root {{ color-scheme: light dark; }}
body {{ min-height: 100dvh; margin: 0; display: grid; place-content: center; text-align: center; padding: 1.5rem; box-sizing: border-box; font: 1.0625rem/1.5 system-ui, sans-serif; }}
h1 {{ font-size: 1.5rem; margin: 0 0 .5rem; }}
p {{ margin: 0; }}
</style>
</head>
<body>
<h1>{title}</h1>
<p>{text}</p>
</body>
</html>
"#
    );

    (status, Html(page)).into_response()
}
