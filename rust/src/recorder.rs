use axum::http::StatusCode;
use serde_json::{json, Value};

use crate::browser::{Browser, Reply};
use crate::l1_http::{digest, main_digest};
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
        let expected = if fixture == "challenge" {
            (
                StatusCode::CONFLICT,
                json!({
                    "error": crate::challenge::CHALLENGE_DETECTED,
                    "challenge_detected": true,
                }),
            )
        } else if ["denied", "busy"].contains(&fixture) {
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
    for field in ["snapshot", "refs", "error", "main_sha256"] {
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

pub async fn record_target(
    service: &Service,
    name: &str,
    target: &crate::targets::Target,
    chromium_reference: Option<&Browser>,
) -> bool {
    let mut report = json!({"target": name, "matched": false});
    match crate::l1_http::fetch(&service.client, target.url.as_str(), None).await {
        Ok(http) => {
            report["http_status"] = json!(http.status.as_u16());
            if http.blocked() {
                report["different_fields"] = json!(["access_denied"]);
            } else if http.status != StatusCode::OK || !http.is_html() {
                report["different_fields"] = json!(["http_response"]);
            } else {
                let http_main = main_digest(&http.body, &target.main_selector);
                let rendered = service.render_target_raw(target).await;
                let mut fields = Vec::new();
                let (browser_status, browser) = if let Some(reference) = chromium_reference {
                    let expected = reference.render_target(target).await;
                    let comparison = diff(name, &expected, &rendered);
                    if comparison["matched"] != true {
                        fields.push("renderer_output");
                    }
                    report["renderer"] = comparison;
                    expected
                } else {
                    rendered
                };
                let browser_main = browser["main_sha256"].as_str();
                if browser_status != StatusCode::OK {
                    fields.push("browser_status");
                }
                if http_main.is_none() || http_main.as_deref() != browser_main {
                    fields.push("main_region");
                }
                let body_hash = digest(&http.body);
                let mut output = browser.clone();
                if let Some(fields) = output.as_object_mut() {
                    fields.remove("main_sha256");
                }
                if let Some(approved) = &target.approved {
                    if approved.sha256 != body_hash {
                        fields.push("approved_sha256");
                    }
                    if approved
                        .main_sha256
                        .as_deref()
                        .is_some_and(|main| Some(main) != browser_main)
                    {
                        fields.push("approved_main_sha256");
                    }
                    if !approved.matches(&output) {
                        fields.push("approved_output");
                    }
                }
                if let Some(source) = &target.transform {
                    report["transform"] = match service.extract(source, &http.body).await {
                        Some(candidate) => {
                            let comparison = diff(
                                name,
                                &(browser_status, output),
                                &(StatusCode::OK, candidate),
                            );
                            if comparison["matched"] != true {
                                fields.push("transform_output");
                            }
                            comparison
                        }
                        None => json!({"matched": false, "different_fields": ["no_candidate"]}),
                    };
                }
                report["http_body_sha256"] = json!(body_hash);
                report["http_main_sha256"] = json!(http_main);
                report["browser_status"] = json!(browser_status.as_u16());
                report["browser_main_sha256"] = json!(browser_main);
                report["different_fields"] = json!(fields);
                report["matched"] = json!(fields.is_empty());
            }
        }
        Err(_) => report["different_fields"] = json!(["http_fetch"]),
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("JSON report")
    );
    report["matched"] == true
}
