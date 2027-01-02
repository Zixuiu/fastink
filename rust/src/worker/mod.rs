//! The single browser worker: it launches fastink-engine (Obscura) over CDP
//! and serves one JSON request per stdin line with JSON replies and periodic
//! stats snapshots on stdout. No Camoufox, no Firefox, no Playwright.

pub mod cdp;
pub mod challenge;
pub mod engine;
pub mod error;
pub mod guard;
pub mod js;
pub mod page;
pub mod page_cookies;
pub mod page_dialogs;
pub mod page_ops;
pub mod redirects;
pub mod runtime;
pub mod snapshot;
pub mod turnstile;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

use error::WorkerError;
use runtime::{Runtime, Settings, TargetRequest};

const FIXTURES: &[&str] = &[
    "static",
    "changed",
    "dynamic",
    "denied",
    "challenge",
    "busy",
];

pub struct WorkerConfig {
    pub fixture_port: u16,
    pub contexts: usize,
    pub idle_seconds: u64,
    pub rss_mib: u64,
    pub restart_contexts: usize,
    pub restart_seconds: u64,
    pub engine_executable: Option<PathBuf>,
    pub chromium_executable: Option<PathBuf>,
    pub engine_stealth: bool,
    pub spoof: Option<String>,
    pub policy: crate::session::Policy,
}

#[derive(Deserialize)]
struct Request {
    id: u64,
    target: TargetSpec,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum TargetSpec {
    Warmup,
    Fixture {
        fixture: String,
    },
    Target {
        url: String,
        main_selector: String,
        #[serde(default)]
        token: Option<String>,
        #[serde(default)]
        actions: Option<Vec<crate::targets::Action>>,
        #[serde(default)]
        allow_images: bool,
        #[serde(default)]
        trace: bool,
    },
    Page {
        #[serde(default)]
        session: Option<String>,
        #[serde(flatten)]
        request: crate::control::PageRequest,
    },
    Actions {
        #[serde(default)]
        url: Option<String>,
        steps: Vec<crate::agent::Action>,
    },
    DomQuery {
        url: String,
        query: browser_core::LocatorQuery,
    },
}

pub async fn run(config: WorkerConfig) -> Result<(), Box<dyn std::error::Error>> {
    let runtime = Runtime::new(Settings {
        fixture_port: config.fixture_port,
        contexts: config.contexts,
        idle_seconds: config.idle_seconds,
        rss_mib: config.rss_mib,
        restart_contexts: config.restart_contexts,
        restart_seconds: config.restart_seconds,
        engine_executable: config.engine_executable,
        chromium_executable: config.chromium_executable,
        engine_stealth: config.engine_stealth,
        spoof: config.spoof,
        policy: config.policy,
    })?;
    let (sender, mut receiver) = mpsc::unbounded_channel::<String>();
    let writer = tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        while let Some(line) = receiver.recv().await {
            if stdout.write_all(line.as_bytes()).await.is_err() {
                break;
            }
            if stdout.write_all(b"\n").await.is_err() {
                break;
            }
            let _ = stdout.flush().await;
        }
    });
    let monitor_runtime = Arc::clone(&runtime);
    tokio::spawn(async move { monitor_runtime.monitor().await });
    let stats_sender = sender.clone();
    let stats_runtime = Arc::clone(&runtime);
    let stats_task = tokio::spawn(async move {
        let mut cadence = tokio::time::interval(Duration::from_millis(250));
        loop {
            cadence.tick().await;
            let stats = stats_runtime.stats().await;
            if stats_sender
                .send(json!({ "stats": stats }).to_string())
                .is_err()
            {
                break;
            }
        }
    });

    let mut tasks = tokio::task::JoinSet::new();
    let stdin = tokio::io::stdin();
    let mut lines = BufReader::new(stdin).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Request>(line) else {
            continue;
        };
        let runtime = Arc::clone(&runtime);
        let sender = sender.clone();
        tasks.spawn(async move {
            let reply = handle(runtime, request).await;
            let _ = sender.send(reply.to_string());
        });
    }
    while tasks.join_next().await.is_some() {}
    stats_task.abort();
    runtime.shutdown().await;
    drop(sender);
    let _ = writer.await;
    Ok(())
}

async fn handle(runtime: Arc<Runtime>, request: Request) -> Value {
    let id = request.id;
    let outcome: Result<Value, WorkerError> = match request.target {
        TargetSpec::Warmup => {
            match tokio::time::timeout(Duration::from_secs(40), runtime.warmup()).await {
                Ok(result) => result.map(|_| json!({"snapshot": "", "refs": {}})),
                Err(_) => Err(WorkerError::Timeout),
            }
        }
        TargetSpec::Fixture { fixture } => {
            if !FIXTURES.contains(&fixture.as_str()) {
                Err(WorkerError::Failure("ValueError".into()))
            } else {
                runtime.render_fixture(&fixture).await
            }
        }
        TargetSpec::DomQuery { url, query } => {
            match tokio::time::timeout(Duration::from_secs(30), runtime.dom_query(&url, &query))
                .await
            {
                Ok(result) => result,
                Err(_) => Err(WorkerError::Timeout),
            }
        }
        TargetSpec::Target {
            url,
            main_selector,
            token,
            actions,
            allow_images,
            trace,
        } => {
            runtime
                .render_target(&TargetRequest {
                    url,
                    main_selector,
                    token,
                    actions,
                    allow_images,
                    trace,
                })
                .await
        }
        TargetSpec::Page { session, request } => runtime.page_op(session, request).await,
        TargetSpec::Actions { url, steps } => {
            runtime
                .run_actions(&runtime::ActionScriptRequest { url, steps })
                .await
        }
    };
    match outcome {
        Ok(body) => {
            let stats = runtime.stats().await;
            json!({"id": id, "status": 200, "body": body, "stats": stats})
        }
        Err(WorkerError::Access(message)) => {
            json!({"id": id, "status": 422, "body": {"error": message}})
        }
        Err(WorkerError::Challenge) => {
            json!({
                "id": id,
                "status": 409,
                "body": {
                    "error": crate::challenge::CHALLENGE_DETECTED,
                    "challenge_detected": true,
                }
            })
        }
        Err(WorkerError::Timeout) => {
            json!({"id": id, "status": 504, "body": {"error": "Render timed out"}})
        }
        Err(WorkerError::Navigation {
            kind,
            status,
            detail,
        }) => {
            json!({"id": id, "status": 502, "body": {"error": kind.as_str(), "detail": detail, "status": status}})
        }
        Err(WorkerError::Failure(name)) => {
            json!({"id": id, "status": 502, "body": {"error": name}})
        }
    }
}
