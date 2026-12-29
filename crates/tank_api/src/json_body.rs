use axum::{
    async_trait,
    body::Bytes,
    extract::{FromRequest, Request},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct JsonBody<T>(pub T);

/// A body of any JSON, read once.
pub struct JsonValue(pub Value);

async fn read<S: Send + Sync>(request: Request, state: &S) -> Result<(Bytes, Value), Response> {
    let content_type = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<mime::Mime>().ok());
    if !content_type.is_some_and(|mime| {
        mime.type_() == mime::APPLICATION
            && (mime.subtype() == mime::JSON || mime.suffix() == Some(mime::JSON))
    }) {
        return Err((
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Expected a JSON Content-Type",
        )
            .into_response());
    }

    let bytes = Bytes::from_request(request, state)
        .await
        .map_err(IntoResponse::into_response)?;
    let value = serde_json::from_slice(&bytes)
        .map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()).into_response())?;
    Ok((bytes, value))
}

#[async_trait]
impl<S: Send + Sync> FromRequest<S> for JsonValue {
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        read(request, state).await.map(|(_, value)| Self(value))
    }
}

#[async_trait]
impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for JsonBody<T> {
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Validate the full JSON body, including numeric range, before
        // checking the request type. Decode from the original bytes so
        // the typed decoder still sees duplicate keys.
        let (bytes, _) = read(request, state).await?;
        serde_json::from_slice(&bytes)
            .map(Self)
            .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()).into_response())
    }
}
