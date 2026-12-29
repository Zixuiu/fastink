use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::l1_http::{digest, CONTENT_TYPE};

const LAST_MODIFIED: &str = "Mon, 01 Jan 2024 00:00:00 GMT";

#[derive(Deserialize)]
pub struct Fixture {
    status: u16,
    html: String,
    #[serde(skip)]
    etag: String,
}

pub type Fixtures = BTreeMap<String, Fixture>;

pub fn load() -> Result<Fixtures, serde_json::Error> {
    let mut fixtures: Fixtures = serde_json::from_str(include_str!("../fixtures.json"))?;
    for fixture in fixtures.values_mut() {
        fixture.etag = format!("\"{}\"", digest(fixture.html.as_bytes()));
    }
    Ok(fixtures)
}

pub async fn serve(
    State(fixtures): State<Arc<Fixtures>>,
    uri: Uri,
    request: HeaderMap,
) -> Response {
    let path = uri
        .path_and_query()
        .map_or(uri.path(), |value| value.as_str());
    let Some(fixture) = fixtures.get(path.trim_start_matches('/')) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let status = StatusCode::from_u16(fixture.status).expect("valid embedded fixture status");
    let unchanged = request.get(header::IF_NONE_MATCH).map_or_else(
        || {
            request
                .get(header::IF_MODIFIED_SINCE)
                .is_some_and(|value| value == LAST_MODIFIED)
        },
        |value| value == fixture.etag.as_str(),
    );
    let headers = [
        (header::CONTENT_TYPE, CONTENT_TYPE),
        (header::CACHE_CONTROL, "no-store"),
        (header::ETAG, fixture.etag.as_str()),
        (header::LAST_MODIFIED, LAST_MODIFIED),
    ];
    if status == StatusCode::OK && unchanged {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    (status, headers, fixture.html.clone()).into_response()
}
