//! Launch and attach to a CDP-capable browser: fastink-engine (Obscura) or,
//! for benchmark/recording reference only, a Chromium binary.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::process::{Child, Command};

use super::cdp::Cdp;

/// Make the engine die with the process that launched it, so a launcher that
/// is killed outright cannot leave an orphaned browser holding memory and
/// inherited locks.
#[cfg(target_os = "linux")]
fn die_with_parent(command: &mut Command) {
    let parent = std::process::id() as i32;
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                std::process::exit(1);
            }
            Ok(())
        });
    }
}

#[cfg(not(target_os = "linux"))]
fn die_with_parent(_command: &mut Command) {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Obscura,
    /// Benchmark/recording reference only; never a runtime backend.
    Chromium,
}

pub struct TempDir(pub PathBuf);

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

impl TempDir {
    pub fn new(prefix: &str) -> std::io::Result<TempDir> {
        let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("{prefix}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&path)?;
        Ok(TempDir(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Launched {
    pub kind: Kind,
    pub pid: u32,
    pub cdps: Vec<Cdp>,
    child: Child,
    _temp: Option<TempDir>,
}

impl Launched {
    pub async fn launch_obscura(
        executable: &Path,
        connections: usize,
        stealth: bool,
    ) -> Result<Launched, String> {
        Self::launch_obscura_in(executable, connections, stealth, None).await
    }

    /// Launch the engine with a caller-owned persistent storage directory
    /// (one per session, so cookies / localStorage stay isolated and survive
    /// worker restarts). A `None` directory keeps the private temporary store.
    pub async fn launch_obscura_in(
        executable: &Path,
        connections: usize,
        stealth: bool,
        storage_dir: Option<&Path>,
    ) -> Result<Launched, String> {
        let connections = connections.max(1);
        let persistent = storage_dir.map(Path::to_path_buf);
        if let Some(dir) = &persistent {
            std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        }
        let temp = if persistent.is_none() {
            Some(TempDir::new("fastink-obscura").map_err(|error| error.to_string())?)
        } else {
            None
        };
        let storage = match (&persistent, &temp) {
            (Some(dir), _) => dir.clone(),
            (None, Some(temp)) => temp.path().join("storage"),
            (None, None) => unreachable!("temporary store or persistent store"),
        };
        let ready = temp
            .as_ref()
            .map(|temp| temp.path().join("ready.json"))
            .unwrap_or_else(|| storage.join(".ready.json"));
        let mut command = Command::new(executable);
        let arguments = engine_arguments(
            connections,
            stealth,
            crate::ssrf::process_allows_private_network(),
        );
        command
            .args(&arguments)
            .arg("--storage-dir")
            .arg(&storage)
            .arg("--quiet")
            .arg("--ready-file")
            .arg(&ready)
            // Give freed pages back to the OS as soon as they are trimmed
            // instead of keeping a multi-MiB arena resident for the lifetime
            // of the engine process.
            .env("MALLOC_TRIM_THRESHOLD_", "65536")
            .env("MALLOC_MMAP_THRESHOLD_", "131072")
            // After a large CDP reply (the snapshot/evaluate reads) the engine
            // collects garbage and trims the allocator, so the per-instance
            // PSS falls back right after the render instead of holding the
            // peak heap for the life of the worker.
            .env("OBSCURA_COMPACT_CDP", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        die_with_parent(&mut command);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let pid = child.id().ok_or("Obscura has no process id")?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let port = loop {
            if let Ok(text) = std::fs::read_to_string(&ready) {
                let value: Value =
                    serde_json::from_str(&text).map_err(|error| error.to_string())?;
                let port = value
                    .get("port")
                    .and_then(Value::as_u64)
                    .ok_or("Invalid Obscura listener port")?;
                if !(0 < port && port < 65_536) {
                    return Err("Invalid Obscura listener port".into());
                }
                break port as u16;
            }
            if let Ok(Some(_)) = child.try_wait() {
                return Err("Obscura exited before opening its CDP listener".into());
            }
            if Instant::now() >= deadline {
                let _ = child.kill().await;
                return Err("Obscura did not open its CDP listener".into());
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        };
        let endpoint = format!("http://127.0.0.1:{port}");
        let ws_url = browser_ws_url(&endpoint).await?;
        let mut cdps = Vec::with_capacity(connections);
        for _ in 0..connections {
            cdps.push(Cdp::connect(&ws_url).await?);
        }
        Ok(Launched {
            kind: Kind::Obscura,
            pid,
            cdps,
            child,
            _temp: temp,
        })
    }

    pub async fn launch_chromium(executable: &Path) -> Result<Launched, String> {
        let port = free_port()?;
        let temp = TempDir::new("fastink-chromium").map_err(|error| error.to_string())?;
        let profile = temp.path().join("profile");
        let mut command = Command::new(executable);
        command
            .arg("--headless=new")
            .arg(format!("--remote-debugging-port={port}"))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--disable-extensions")
            .arg("--remote-allow-origins=*")
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        die_with_parent(&mut command);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let pid = child.id().ok_or("Chromium has no process id")?;
        let endpoint = format!("http://127.0.0.1:{port}");
        let deadline = Instant::now() + Duration::from_secs(15);
        let ws_url = loop {
            match browser_ws_url(&endpoint).await {
                Ok(url) => break url,
                Err(error) => {
                    if let Ok(Some(_)) = child.try_wait() {
                        return Err(format!("Chromium exited before opening CDP: {error}"));
                    }
                    if Instant::now() >= deadline {
                        let _ = child.kill().await;
                        return Err(format!("Chromium did not open CDP: {error}"));
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        };
        let cdp = Cdp::connect(&ws_url).await?;
        Ok(Launched {
            kind: Kind::Chromium,
            pid,
            cdps: vec![cdp],
            child,
            _temp: Some(temp),
        })
    }

    pub fn rss(&self) -> u64 {
        crate::platform::process_tree_rss(Some(self.pid)).1
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub async fn close(mut self) {
        if let Some(cdp) = self.cdps.first() {
            let _ = tokio::time::timeout(
                Duration::from_secs(3),
                cdp.call("Browser.close", serde_json::json!({}), None),
            )
            .await;
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), self.child.kill()).await;
        let _ = tokio::time::timeout(Duration::from_secs(2), self.child.wait()).await;
    }
}

pub fn find_chromium() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FASTINK_CHROMIUM_EXECUTABLE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let path = std::env::var_os("PATH")?;
    let names: &[&str] = if cfg!(windows) {
        &[
            "chrome.exe",
            "chromium.exe",
            "msedge.exe",
            "google-chrome",
            "chromium",
        ]
    } else {
        &[
            "chromium",
            "chromium-browser",
            "google-chrome",
            "google-chrome-stable",
            "chrome",
        ]
    };
    std::env::split_paths(&path)
        .flat_map(|directory| names.iter().map(move |name| directory.join(name)))
        .find(|candidate| candidate.is_file())
}

/// Command-line arguments for `fastink-engine serve`. The engine's private
/// network guard stays on unless this process was explicitly opted out of it
/// (`OBSCURA_ALLOW_PRIVATE_NETWORK=1`); individual destinations are opened via
/// `OBSCURA_SSRF_ALLOWLIST`, which the engine inherits from this process.
pub fn engine_arguments(
    connections: usize,
    stealth: bool,
    allow_private_network: bool,
) -> Vec<String> {
    let mut arguments = vec![
        "serve".to_string(),
        "--host".into(),
        "127.0.0.1".into(),
        "--port".into(),
        "0".into(),
        "--max-connections".into(),
        connections.to_string(),
        // The page `upload` action reaches this engine only after
        // `control::file_transfer` has confined every path to
        // OBSCURA_UPLOAD_DIR; the engine refuses DOM.setFileInputFiles
        // without its file-access opt-in.
        "--allow-file-access".into(),
    ];
    if allow_private_network {
        arguments.push("--allow-private-network".into());
    }
    if stealth {
        arguments.push("--stealth".into());
    }
    arguments
}

pub fn free_port() -> Result<u16, String> {
    let listener =
        std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(|error| error.to_string())?;
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(|error| error.to_string())
}

async fn browser_ws_url(endpoint: &str) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .get(format!("{endpoint}/json/version"))
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "CDP version endpoint returned {}",
            response.status()
        ));
    }
    let text = response.text().await.map_err(|error| error.to_string())?;
    let value: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    value
        .get("webSocketDebuggerUrl")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| "CDP version endpoint has no webSocketDebuggerUrl".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_keeps_private_network_guard_on_by_default() {
        let arguments = engine_arguments(4, false, false);
        assert!(!arguments.iter().any(|arg| arg == "--allow-private-network"));
        assert!(arguments.iter().any(|arg| arg == "--max-connections"));
    }

    #[test]
    fn engine_only_gets_private_network_access_when_explicitly_opted_in() {
        let arguments = engine_arguments(2, true, true);
        assert!(arguments.iter().any(|arg| arg == "--allow-private-network"));
        assert!(arguments.iter().any(|arg| arg == "--stealth"));
    }

    #[test]
    fn process_private_network_opt_in_is_env_gated() {
        let _guard = crate::ssrf::ENV_LOCK.lock().unwrap();
        let previous = std::env::var(crate::ssrf::ALLOW_PRIVATE_ENV).ok();
        std::env::remove_var(crate::ssrf::ALLOW_PRIVATE_ENV);
        assert!(!crate::ssrf::process_allows_private_network());
        std::env::set_var(crate::ssrf::ALLOW_PRIVATE_ENV, "1");
        assert!(crate::ssrf::process_allows_private_network());
        match previous {
            Some(value) => std::env::set_var(crate::ssrf::ALLOW_PRIVATE_ENV, value),
            None => std::env::remove_var(crate::ssrf::ALLOW_PRIVATE_ENV),
        }
    }
}
