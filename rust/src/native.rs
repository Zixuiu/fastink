//! In-process native backend adapter.
//!
//! Wraps `fastink_native::NativeBackend` (browser_oxide inside this process)
//! behind the same `Engine` trait the CDP worker implements, so the service
//! and session layers do not change.

use std::sync::{Arc, Mutex as StdMutex};

use axum::http::StatusCode;
use serde_json::json;

use crate::browser::{BoxFuture, BrowserStats, Config, Engine, Reply};
use crate::targets::Target;

pub struct NativeBrowser {
    backend: fastink_native::NativeBackend,
    stats: Arc<StdMutex<BrowserStats>>,
    fixture_port: u16,
}

impl NativeBrowser {
    pub fn new(config: Config) -> Result<Self, String> {
        let identity = config
            .identity
            .as_ref()
            .ok_or("native backend requires a session identity")?;
        let backend = fastink_native::NativeBackend::new(
            fastink_native::NativeConfig {
                contexts: config.contexts,
            },
            &identity.device,
            config.proxy.as_deref(),
        )?;
        let stats = BrowserStats {
            engine: "fastink-engine".into(),
            context_limit: config.contexts,
            memory_max_bytes: config.cgroup.as_ref().map(|limit| limit.bytes),
            running: true,
            ..BrowserStats::default()
        };
        Ok(Self {
            backend,
            stats: Arc::new(StdMutex::new(stats)),
            fixture_port: config.fixture_port,
        })
    }

    fn current_stats(&self) -> BrowserStats {
        let mut stats = self.stats.lock().unwrap().clone();
        let native = self.backend.stats();
        stats.launches = native.launches;
        stats.running = native.running;
        stats.active_contexts = native.active_contexts;
        stats.process_tree_rss_bytes = native.process_tree_rss_bytes;
        stats.peak_rss_bytes = native.peak_rss_bytes;
        stats
    }

    async fn render_request(&self, request: fastink_native::RenderRequest) -> Reply {
        let reply = self.backend.render(request).await;
        let status = StatusCode::from_u16(reply.status).unwrap_or(StatusCode::BAD_GATEWAY);
        (status, reply.body)
    }
}

impl Engine for NativeBrowser {
    fn stats(&self) -> BrowserStats {
        self.current_stats()
    }

    fn worker_pid(&self) -> Option<u32> {
        Some(std::process::id())
    }

    fn render<'a>(&'a self, fixture: &'a str) -> BoxFuture<'a, Reply> {
        Box::pin(async move {
            let url = format!("http://127.0.0.1:{}/{fixture}", self.fixture_port);
            self.render_request(fastink_native::RenderRequest {
                url,
                main_selector: None,
                trace: false,
            })
            .await
        })
    }

    fn render_target<'a>(
        &'a self,
        target: &'a Target,
        token: Option<String>,
    ) -> BoxFuture<'a, Reply> {
        Box::pin(async move {
            let mut url = target.url.to_string();
            if let Some(token) = token {
                let separator = if url.contains('?') { '&' } else { '?' };
                url = format!("{url}{separator}__fastink_token={token}");
            }
            self.render_request(fastink_native::RenderRequest {
                url,
                main_selector: Some(target.main_selector.clone()),
                trace: false,
            })
            .await
        })
    }

    fn warmup<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.backend.warmup().await;
        })
    }

    fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.backend.shutdown().await;
            let mut stats = self.stats.lock().unwrap();
            stats.running = false;
            stats.active_contexts = 0;
        })
    }
}

#[allow(dead_code)]
fn unavailable() -> Reply {
    (StatusCode::BAD_GATEWAY, json!({"error": "RuntimeError"}))
}
