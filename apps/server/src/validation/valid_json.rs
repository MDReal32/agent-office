use axum::Json;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use serde::de::DeserializeOwned;

use super::validate::Validate;
use crate::exceptions::http_exception::HttpException;

/// A JSON body read as `T` and checked, or 400, the status Nest's validation answered.
#[derive(Debug, Clone)]
pub struct ValidJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = HttpException;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state)
            .await
            .map_err(|rejection| HttpException::new(StatusCode::BAD_REQUEST, rejection.body_text()))?;
        value
            .validate()
            .map_err(|problem| HttpException::new(StatusCode::BAD_REQUEST, problem))?;

        Ok(Self(value))
    }
}
