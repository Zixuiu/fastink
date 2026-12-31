//! Camoufox (Firefox) launched with WebDriver BiDi and driven over its session socket.

use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::process::{Child, Command};

use super::bidi::Bidi;
use super::engine::{free_port, TempDir};

pub struct Firefox {
    pub pid: u32,
    pub port: u16,
    child: Child,
    _temp: TempDir,
}

impl Firefox {
    pub async fn launch(executable: &Path) -> Result<Firefox, String> {
        let port = free_port()?;
        let temp = TempDir::new("fastink-camoufox").map_err(|error| error.to_string())?;
        let profile = temp.path().join("profile");
        std::fs::create_dir_all(&profile).map_err(|error| error.to_string())?;
        let mut command = Command::new(executable);
        command
            .arg("--headless")
            .arg(format!("--remote-debugging-port={port}"))
            .arg("-no-remote")
            .arg("-profile")
            .arg(&profile)
            .arg("about:blank")
            .env("MOZ_HEADLESS", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let pid = child.id().ok_or("camoufox has no process id")?;
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
                break;
            }
            if let Ok(Some(_)) = child.try_wait() {
                return Err("camoufox exited before opening its BiDi listener".into());
            }
            if Instant::now() >= deadline {
                let _ = child.kill().await;
                return Err("camoufox did not open its BiDi listener".into());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Ok(Firefox {
            pid,
            port,
            child,
            _temp: temp,
        })
    }

    pub fn rss(&self) -> u64 {
        crate::platform::process_tree_rss(Some(self.pid)).1
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub async fn close(mut self) {
        let _ = tokio::time::timeout(Duration::from_secs(2), self.child.kill()).await;
        let _ = tokio::time::timeout(Duration::from_secs(2), self.child.wait()).await;
    }
}

#[derive(Clone)]
pub struct BidiPage {
    pub bidi: Arc<Bidi>,
    pub context: String,
    pub user_context: Option<String>,
}

impl BidiPage {
    pub async fn open(bidi: Arc<Bidi>) -> Result<BidiPage, String> {
        let user_context = bidi
            .call("browser.createUserContext", json!({}))
            .await
            .ok()
            .and_then(|value| {
                value
                    .get("userContext")
                    .and_then(Value::as_str)
                    .map(String::from)
            });
        let mut params = json!({"type": "tab"});
        if let Some(user_context) = &user_context {
            params["userContext"] = json!(user_context);
        }
        let created = bidi
            .call("browsingContext.create", params)
            .await
            .map_err(|error| format!("browsingContext.create failed: {error}"))?;
        let context = created
            .get("context")
            .and_then(Value::as_str)
            .ok_or("browsingContext.create returned no context")?
            .to_string();
        Ok(BidiPage {
            bidi,
            context,
            user_context,
        })
    }

    pub async fn close(&self) {
        let _ = self
            .bidi
            .call("browsingContext.close", json!({"context": self.context}))
            .await;
        if let Some(user_context) = &self.user_context {
            let _ = self
                .bidi
                .call(
                    "browser.removeUserContext",
                    json!({"userContext": user_context}),
                )
                .await;
        }
    }
}
