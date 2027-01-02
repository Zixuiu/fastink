//! L2: protocol-level Cloudflare challenge solving through the `challenge`
//! binary from cfsolve.
//!
//! The solver runs as a short-lived subprocess so its memory is released as
//! soon as the challenge is cleared. Clearance cookies are cached per host and
//! egress IP, because Cloudflare binds `cf_clearance` to both. Turnstile
//! tokens are single-use and are never cached.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::process::Command;

use crate::browser::BoxFuture;
use tokio::sync::Semaphore;
use tokio::time::timeout;

static SERIAL: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub struct Config {
    pub binary: PathBuf,
    pub profiles: PathBuf,
    pub timeout: Duration,
    pub clearance_ttl: Duration,
    /// Consecutive unsolved attempts before a profile is withdrawn for
    /// re-recording.
    pub unsolved_limit: u32,
    pub concurrency: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clearance {
    pub cookie: String,
    pub user_agent: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Clearance(Clearance),
    Token(String),
    Unsolved,
    TimedOut,
    Unavailable,
}

struct Profile {
    path: PathBuf,
    name: String,
    user_agent: Option<String>,
    attempts: u64,
    solved: u64,
    consecutive_unsolved: u32,
    flagged: bool,
}

struct Inner {
    profiles: Vec<Profile>,
    cursor: usize,
    clearances: HashMap<(String, String), CachedClearance>,
}

struct CachedClearance {
    clearance: Clearance,
    solved_at: Instant,
}

pub struct Stage {
    config: Config,
    inner: StdMutex<Inner>,
    slots: Arc<Semaphore>,
    attempts: AtomicU64,
    solved: AtomicU64,
    unsolved: AtomicU64,
    timeouts: AtomicU64,
}

/// The challenge-solving tier as seen by the service, mockable in tests.
pub trait Solver: Send + Sync {
    fn cached_clearance(&self, host: &str) -> Option<Clearance>;

    fn solve<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Outcome>;

    fn report(&self) -> Value;
}

impl Solver for Stage {
    fn cached_clearance(&self, host: &str) -> Option<Clearance> {
        Stage::cached_clearance(self, host)
    }

    fn solve<'a>(&'a self, url: &'a str) -> BoxFuture<'a, Outcome> {
        Box::pin(async move { Stage::solve(self, url).await })
    }

    fn report(&self) -> Value {
        Stage::report(self)
    }
}

impl Stage {
    pub fn new(config: Config) -> Result<Self, String> {
        if !config.binary.is_file() {
            return Err(format!(
                "cfsolve binary does not exist: {}",
                config.binary.display()
            ));
        }
        let profiles = load_profiles(&config.profiles)?;
        if profiles.is_empty() {
            return Err(format!(
                "no cfsolve profiles found under {}",
                config.profiles.display()
            ));
        }
        Ok(Self {
            slots: Arc::new(Semaphore::new(config.concurrency.max(1))),
            config,
            inner: StdMutex::new(Inner {
                profiles,
                cursor: 0,
                clearances: HashMap::new(),
            }),
            attempts: AtomicU64::new(0),
            solved: AtomicU64::new(0),
            unsolved: AtomicU64::new(0),
            timeouts: AtomicU64::new(0),
        })
    }

    pub fn cached_clearance(&self, host: &str) -> Option<Clearance> {
        let mut inner = self.inner.lock().unwrap();
        let key = (host.to_owned(), egress_ip().to_owned());
        let expired = inner
            .clearances
            .get(&key)
            .is_some_and(|entry| entry.solved_at.elapsed() >= self.config.clearance_ttl);
        if expired {
            inner.clearances.remove(&key);
            return None;
        }
        inner
            .clearances
            .get(&key)
            .map(|entry| entry.clearance.clone())
    }

    pub async fn solve(&self, url: &str) -> Outcome {
        let Ok(_permit) = self.slots.clone().acquire_owned().await else {
            return Outcome::Unavailable;
        };
        let Some(profile) = self.next_profile() else {
            return Outcome::Unavailable;
        };
        self.attempts.fetch_add(1, Ordering::Relaxed);
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let work =
            std::env::temp_dir().join(format!("fastink-cfsolve-{}-{serial}", std::process::id()));
        // cfsolve requires the directory argument to be absent or empty.
        let _ = fs::remove_dir_all(&work);
        let mut command = Command::new(&self.config.binary);
        command
            .arg("--page")
            .arg(url)
            .arg(&work)
            .arg("--solve")
            .arg("--fingerprint")
            .arg(&profile.path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        let output = match timeout(self.config.timeout, command.output()).await {
            Ok(Ok(output)) => Some(output),
            Ok(Err(error)) => {
                eprintln!("cfsolve spawn failed: {error}");
                None
            }
            Err(_) => {
                // Dropping the future drops the child, and kill_on_drop
                // terminates it; the kernel releases all solver memory.
                self.timeouts.fetch_add(1, Ordering::Relaxed);
                self.unsolved.fetch_add(1, Ordering::Relaxed);
                self.record_unsolved(&profile.name);
                let _ = fs::remove_dir_all(&work);
                return Outcome::TimedOut;
            }
        };
        let _ = fs::remove_dir_all(&work);
        let Some(output) = output else {
            self.unsolved.fetch_add(1, Ordering::Relaxed);
            self.record_unsolved(&profile.name);
            return Outcome::Unavailable;
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        match parse_solver_output(&stdout) {
            Some(Parsed::Clearance(cookie)) => {
                let clearance = Clearance {
                    cookie,
                    user_agent: profile.user_agent.clone(),
                };
                if let Some(host) = host_of(url) {
                    self.store_clearance(&host, clearance.clone());
                }
                self.solved.fetch_add(1, Ordering::Relaxed);
                self.record_solved(&profile.name);
                Outcome::Clearance(clearance)
            }
            Some(Parsed::Token(token)) => {
                self.solved.fetch_add(1, Ordering::Relaxed);
                self.record_solved(&profile.name);
                Outcome::Token(token)
            }
            None => {
                if output.status.success() {
                    eprintln!(
                        "cfsolve exited without a token or clearance for {}",
                        profile.name
                    );
                }
                self.unsolved.fetch_add(1, Ordering::Relaxed);
                self.record_unsolved(&profile.name);
                Outcome::Unsolved
            }
        }
    }

    /// Solve a Turnstile/reCAPTCHA page and return only the token that can be
    /// injected into the browser page. Missing tokens degrade to `None`.
    pub async fn solve_token(&self, url: &str) -> Option<String> {
        match self.solve(url).await {
            Outcome::Token(token) => Some(token),
            Outcome::Clearance(_)
            | Outcome::Unsolved
            | Outcome::TimedOut
            | Outcome::Unavailable => None,
        }
    }

    fn next_profile(&self) -> Option<ProfileRef> {
        let mut inner = self.inner.lock().unwrap();
        let count = inner.profiles.len();
        let start = inner.cursor % count;
        let mut picked = None;
        // Prefer a profile that has not crossed the unsolved threshold.
        for offset in 0..count {
            let index = (start + offset) % count;
            if !inner.profiles[index].flagged {
                picked = Some(index);
                break;
            }
        }
        let index = picked?;
        inner.cursor = (index + 1) % count;
        let profile = &inner.profiles[index];
        Some(ProfileRef {
            path: profile.path.clone(),
            name: profile.name.clone(),
            user_agent: profile.user_agent.clone(),
        })
    }

    fn record_solved(&self, name: &str) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(profile) = inner.profiles.iter_mut().find(|p| p.name == name) {
            profile.attempts += 1;
            profile.solved += 1;
            profile.consecutive_unsolved = 0;
        }
    }

    fn record_unsolved(&self, name: &str) {
        let mut inner = self.inner.lock().unwrap();
        let limit = self.config.unsolved_limit;
        if let Some(profile) = inner.profiles.iter_mut().find(|p| p.name == name) {
            profile.attempts += 1;
            profile.consecutive_unsolved += 1;
            if limit > 0 && profile.consecutive_unsolved >= limit && !profile.flagged {
                profile.flagged = true;
                eprintln!(
                    "cfsolve profile {} reached {} consecutive unsolved challenges; re-record it (see docs/profile-recording.md)",
                    profile.name, profile.consecutive_unsolved
                );
            }
        }
    }

    fn store_clearance(&self, host: &str, clearance: Clearance) {
        let mut inner = self.inner.lock().unwrap();
        inner.clearances.insert(
            (host.to_owned(), egress_ip().to_owned()),
            CachedClearance {
                clearance,
                solved_at: Instant::now(),
            },
        );
    }

    pub fn report(&self) -> Value {
        let inner = self.inner.lock().unwrap();
        let profiles: Vec<Value> = inner
            .profiles
            .iter()
            .map(|profile| {
                serde_json::json!({
                    "name": profile.name,
                    "attempts": profile.attempts,
                    "solved": profile.solved,
                    "consecutive_unsolved": profile.consecutive_unsolved,
                    "needs_recording": profile.flagged,
                })
            })
            .collect();
        serde_json::json!({
            "attempts": self.attempts.load(Ordering::Relaxed),
            "solved": self.solved.load(Ordering::Relaxed),
            "unsolved": self.unsolved.load(Ordering::Relaxed),
            "timeouts": self.timeouts.load(Ordering::Relaxed),
            "cached_clearances": inner.clearances.len(),
            "egress": egress_ip(),
            "profiles": profiles,
        })
    }
}

struct ProfileRef {
    path: PathBuf,
    name: String,
    user_agent: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Parsed {
    Clearance(String),
    Token(String),
}

fn parse_solver_output(stdout: &str) -> Option<Parsed> {
    for line in stdout
        .lines()
        .rev()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        if let Some(position) = line.find("cf_clearance=") {
            let value = line[position..]
                .split(|c: char| c == ';' || c.is_whitespace())
                .next()?;
            if value.len() > "cf_clearance=".len() {
                return Some(Parsed::Clearance(value.to_owned()));
            }
        }
        if line.starts_with('{') {
            if let Ok(json) = serde_json::from_str::<Value>(line) {
                if let Some(cookie) = json
                    .get("cf_clearance")
                    .or_else(|| json.get("cookie"))
                    .and_then(Value::as_str)
                {
                    let cookie = if cookie.starts_with("cf_clearance=") {
                        cookie.to_owned()
                    } else {
                        format!("cf_clearance={cookie}")
                    };
                    return Some(Parsed::Clearance(cookie));
                }
                if let Some(token) = json
                    .get("token")
                    .or_else(|| json.get("cf-turnstile-response"))
                    .and_then(Value::as_str)
                {
                    if !token.is_empty() {
                        return Some(Parsed::Token(token.to_owned()));
                    }
                }
            }
            continue;
        }
        // cfsolve prints the Turnstile token on its own final line.
        if !line.contains(' ') && line.len() >= 16 {
            return Some(Parsed::Token(line.to_owned()));
        }
    }
    None
}

fn load_profiles(path: &Path) -> Result<Vec<Profile>, String> {
    let mut paths = Vec::new();
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = fs::read_dir(path)
            .map_err(|error| format!("cannot read cfsolve profiles: {error}"))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|entry| entry.extension().is_some_and(|ext| ext == "json"))
            .collect();
        entries.sort();
        paths.extend(entries);
    } else if path.is_file() {
        paths.push(path.to_path_buf());
    } else {
        return Err(format!(
            "cfsolve profile path not found: {}",
            path.display()
        ));
    }
    let mut profiles = Vec::new();
    for file in paths {
        let name = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("profile")
            .to_owned();
        let document: Value = fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .ok_or_else(|| format!("invalid cfsolve profile JSON: {}", file.display()))?;
        let user_agent = document
            .pointer("/transport/headers")
            .and_then(Value::as_object)
            .and_then(|headers| {
                headers.iter().find_map(|(key, value)| {
                    key.eq_ignore_ascii_case("user-agent")
                        .then(|| value.as_str().map(str::to_owned))
                        .flatten()
                })
            });
        profiles.push(Profile {
            path: file,
            name,
            user_agent,
            attempts: 0,
            solved: 0,
            consecutive_unsolved: 0,
            flagged: false,
        });
    }
    Ok(profiles)
}

fn host_of(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    Some(parsed.host_str()?.to_owned())
}

/// Clearance is bound to the egress address that earned it. Bind a UDP
/// socket without sending a packet to learn the kernel-selected source IP.
fn egress_ip() -> &'static str {
    static EGRESS: OnceLock<String> = OnceLock::new();
    EGRESS
        .get_or_init(|| {
            std::net::UdpSocket::bind("0.0.0.0:0")
                .ok()
                .and_then(|socket| {
                    socket.connect("1.1.1.1:80").ok()?;
                    socket.local_addr().ok().map(|addr| addr.ip().to_string())
                })
                .unwrap_or_else(|| "unknown".to_owned())
        })
        .as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_clearance_and_token() {
        assert_eq!(
            parse_solver_output("progress\ncf_clearance=abc123; Path=/; HttpOnly\n"),
            Some(Parsed::Clearance("cf_clearance=abc123".into()))
        );
        assert_eq!(
            parse_solver_output("token-without-spaces-1234567890\n"),
            Some(Parsed::Token("token-without-spaces-1234567890".into()))
        );
        assert_eq!(
            parse_solver_output(r#"{"cf_clearance":"xyz"}"#),
            Some(Parsed::Clearance("cf_clearance=xyz".into()))
        );
        assert_eq!(
            parse_solver_output(r#"{"cf-turnstile-response":"widget-token-1234567890"}"#),
            Some(Parsed::Token("widget-token-1234567890".into()))
        );
        assert!(parse_solver_output("failed to solve").is_none());
    }

    #[test]
    fn profile_records_user_agent() {
        let directory = std::env::temp_dir().join(format!(
            "fastink-profiles-{}",
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("profile.json"),
            r#"{"transport":{"headers":{"User-Agent":"UA/1"}}}"#,
        )
        .unwrap();
        let profiles = load_profiles(&directory).unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].user_agent.as_deref(), Some("UA/1"));
        let _ = fs::remove_dir_all(directory);
    }
}
