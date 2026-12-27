use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;
use crate::github::entrance::Entrance;

pub fn github_account_refused(entrance: &Entrance) -> HttpException {
    let message = match entrance {
        Entrance::Members(_) => "only members of the office's GitHub organization can enter the office",
        Entrance::Owner(_) => "only the office's owner can enter the office",
    };

    HttpException::new(StatusCode::FORBIDDEN, message)
}
