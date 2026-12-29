use axum::http::StatusCode;
use serde_json::{json, Value};

use crate::browser::{Browser, Reply};
use crate::l1_http::digest;
use crate::service::Service;

pub async fn compare(service: &Service, reference: &Browser) -> bool {
    let mut cases = Vec::new();
    let mut matches = true;
    for fixture in [
        "static",
        "changed",
        "dynamic",
        "denied",
        "challenge",
        "busy",
    ] {
        let actual = service.render(fixture).await;
        let expected = if ["denied", "challenge", "busy"].contains(&fixture) {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({"error": "The fixture denied access"}),
            )
        } else {
            reference.render(fixture).await
        };
        let case = diff(fixture, &expected, &actual);
        matches &= case["matched"] == true;
        cases.push(case);
    }
    let report = json!({"matched": matches, "cases": cases});
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("JSON report")
    );
    matches
}

fn diff(fixture: &str, expected: &Reply, actual: &Reply) -> Value {
    let mut fields = Vec::new();
    if expected.0 != actual.0 {
        fields.push("status");
    }
    for field in ["snapshot", "refs", "error"] {
        if expected.1.get(field) != actual.1.get(field) {
            fields.push(field);
        }
    }
    if expected.1 != actual.1 && fields.is_empty() {
        fields.push("body");
    }
    // Two identical browser failures do not demonstrate rendering parity.
    let matched = fields.is_empty() && !expected.0.is_server_error();
    json!({
        "fixture": fixture,
        "matched": matched,
        "different_fields": fields,
        "reference_status": expected.0.as_u16(),
        "rust_status": actual.0.as_u16(),
        "reference_sha256": digest(&serde_json::to_vec(&expected.1).expect("JSON value")),
        "rust_sha256": digest(&serde_json::to_vec(&actual.1).expect("JSON value")),
    })
}
