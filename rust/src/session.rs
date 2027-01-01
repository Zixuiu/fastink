//! Session lifecycle for the single-session renderer.
//!
//! A session is one identity profile, one proxy, one cookie jar and one
//! fastink-engine worker. Both policies run the exact same engine binary,
//! V8 and layout; the policy only picks the profile difficulty tier:
//! `economy` = mainstream consumer device, `stealth` = enterprise machine
//! with a software renderer (no GPU) and a stronger proxy tier. Sessions
//! expire after `session_ttl` (default 40 minutes) or when the origin answers
//! with a challenge / 403 / captcha, and are then rebuilt as a whole: new
//! profile, new proxy, new browser context, same engine.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::browser::{BrowserStats, Engine};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Policy {
    /// Mainstream consumer device profile from the profile pool.
    Economy,
    /// Enterprise box with a software renderer (no GPU) plus a stronger proxy.
    Stealth,
}

impl Policy {
    pub fn backend(self) -> Backend {
        Backend::Fastink
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Policy::Economy => "economy",
            Policy::Stealth => "stealth",
        }
    }

    /// True for the enterprise software-rendering tier.
    pub fn enterprise(self) -> bool {
        matches!(self, Policy::Stealth)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    /// The only runtime engine: fastink-engine (Obscura). Both policies use it.
    Fastink,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Fastink => "fastink-engine",
        }
    }

    /// Memory reserved per concurrent worker slot when the slot ceiling is
    /// derived from the cgroup v2 (or system) memory limit.
    pub fn slot_bytes(self) -> u64 {
        match self {
            Backend::Fastink => 110 * 1024 * 1024,
        }
    }
}

/// Concurrent worker slots: default 4, never more than the memory limit allows.
pub fn slot_limit(requested: Option<usize>, memory_bytes: Option<u64>) -> usize {
    let requested = requested.unwrap_or(4).max(1);
    let Some(memory_bytes) = memory_bytes else {
        return requested;
    };
    let affordable = (memory_bytes / Backend::Fastink.slot_bytes()).max(1) as usize;
    requested.min(affordable)
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0xA5A5_5A5A_1234_5678)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    fn range(&mut self, low: u64, high: u64) -> u64 {
        low + self.next() % (high - low + 1)
    }
}

struct OsProfile {
    name: &'static str,
    ua: &'static str,
    platform: &'static str,
    ua_platform: &'static str,
    ua_platform_version: &'static str,
    screens: &'static [(u32, u32, f64)],
    gpus: &'static [(&'static str, &'static str)],
}

const OS_PROFILES: [OsProfile; 3] = [
    OsProfile {
        name: "windows",
        ua: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        platform: "Win32",
        ua_platform: "Windows",
        ua_platform_version: "15.0.0",
        screens: &[
            (1920, 1080, 1.0),
            (1366, 768, 1.0),
            (1536, 864, 1.25),
            (1440, 900, 1.0),
            (1680, 1050, 1.0),
            (2560, 1440, 1.25),
            (1600, 900, 1.0),
            (1280, 720, 1.0),
        ],
        gpus: &[
            (
                "Google Inc. (NVIDIA)",
                "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            ),
            (
                "Google Inc. (NVIDIA)",
                "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 SUPER Direct3D11 vs_5_0 ps_5_0, D3D11)",
            ),
            (
                "Google Inc. (Intel)",
                "ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            ),
            (
                "Google Inc. (AMD)",
                "ANGLE (AMD, AMD Radeon RX 580 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            ),
        ],
    },
    OsProfile {
        name: "macos",
        ua: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        platform: "MacIntel",
        ua_platform: "macOS",
        ua_platform_version: "14.5.0",
        screens: &[
            (1440, 900, 2.0),
            (1728, 1117, 2.0),
            (1512, 982, 2.0),
            (2560, 1440, 2.0),
            (1920, 1080, 1.0),
        ],
        gpus: &[
            (
                "Google Inc. (Apple)",
                "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)",
            ),
            (
                "Google Inc. (Apple)",
                "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            ),
            (
                "Google Inc. (Intel Inc.)",
                "ANGLE (Intel Inc., ANGLE Metal Renderer: Intel(R) Iris(TM) Plus Graphics, Unspecified Version)",
            ),
        ],
    },
    OsProfile {
        name: "linux",
        ua: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{version}.0.0.0 Safari/537.36",
        platform: "Linux x86_64",
        ua_platform: "Linux",
        ua_platform_version: "6.6.0",
        screens: &[
            (1920, 1080, 1.0),
            (1366, 768, 1.0),
            (2560, 1440, 1.0),
            (1920, 1200, 1.0),
            (1920, 1080, 1.25),
        ],
        gpus: &[
            (
                "Google Inc. (Intel)",
                "ANGLE (Intel, Mesa Intel(R) UHD Graphics 630 (CFL GT2), OpenGL 4.6)",
            ),
            (
                "Google Inc. (Intel)",
                "ANGLE (Intel, Mesa Intel(R) Iris(R) Xe Graphics (TGL GT2), OpenGL 4.6)",
            ),
            (
                "Google Inc. (NVIDIA)",
                "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 OpenGL 4.6)",
            ),
        ],
    },
];

const LOCALES: [(&str, &str, &[&str]); 15] = [
    ("en-US", "America/New_York", &["en-US", "en"]),
    ("en-US", "America/Chicago", &["en-US", "en"]),
    ("en-US", "America/Los_Angeles", &["en-US", "en"]),
    ("en-US", "America/Denver", &["en-US", "en"]),
    ("en-GB", "Europe/London", &["en-GB", "en"]),
    ("en-CA", "America/Toronto", &["en-CA", "en", "fr-CA"]),
    ("en-AU", "Australia/Sydney", &["en-AU", "en"]),
    ("en-IN", "Asia/Kolkata", &["en-IN", "en"]),
    ("de-DE", "Europe/Berlin", &["de-DE", "de", "en"]),
    ("fr-FR", "Europe/Paris", &["fr-FR", "fr", "en"]),
    ("es-ES", "Europe/Madrid", &["es-ES", "es"]),
    ("pt-BR", "America/Sao_Paulo", &["pt-BR", "pt"]),
    ("ja-JP", "Asia/Tokyo", &["ja-JP", "ja"]),
    ("zh-CN", "Asia/Shanghai", &["zh-CN", "zh"]),
    ("ru-RU", "Europe/Moscow", &["ru-RU", "ru"]),
];

const CHROME_VERSIONS: [u32; 5] = [143, 144, 145, 146, 147];
const HARDWARE_CONCURRENCY: [u32; 6] = [4, 6, 8, 8, 12, 16];
const DEVICE_MEMORY: [u32; 3] = [4, 8, 8];

/// One coherent browser identity. Every field is derived from the session
/// seed, so the same seed always yields the same identity, and the rendered
/// page reads exactly the values reported here.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Identity {
    pub seed: u64,
    pub os: String,
    pub chrome_major: u32,
    pub user_agent: String,
    pub platform: String,
    pub ua_platform: String,
    pub ua_platform_version: String,
    pub locale: String,
    pub timezone: String,
    pub languages: Vec<String>,
    pub webgl_vendor: String,
    pub webgl_renderer: String,
    pub canvas_seed: u32,
    pub audio_seed: u32,
    pub screen_width: u32,
    pub screen_height: u32,
    pub dpr: f64,
    pub hardware_concurrency: u32,
    pub device_memory: u32,
}

/// Enterprise fleet machines render with a software rasteriser and no GPU.
const ENTERPRISE_GPUS: [(&str, &str); 2] = [
    (
        "Google Inc. (Google)",
        "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
    ),
    (
        "Mesa",
        "llvmpipe (LLVM 18.1.8, 256 bits)",
    ),
];

const ENTERPRISE_SCREENS: &[(u32, u32, f64)] = &[
    (1366, 768, 1.0),
    (1920, 1080, 1.0),
    (1600, 900, 1.0),
    (1440, 900, 1.0),
];

impl Identity {
    /// The same identity in the shape the Obscura kernel parses from
    /// `FASTINK_DEVICE_PROFILE` (navigator / screen / locale / timezone).
    pub fn device_profile_json(&self) -> serde_json::Value {
        let app_version = self
            .user_agent
            .strip_prefix("Mozilla/")
            .unwrap_or(&self.user_agent)
            .to_string();
        serde_json::json!({
            "userAgent": self.user_agent,
            "appVersion": app_version,
            "appName": "Netscape",
            "appCodeName": "Mozilla",
            "platform": self.platform,
            "product": "Gecko",
            "productSub": "20030107",
            "vendor": "Google Inc.",
            "vendorSub": "",
            "language": self.languages.first().cloned().unwrap_or_else(|| self.locale.clone()),
            "languages": self.languages,
            "hardwareConcurrency": self.hardware_concurrency,
            "deviceMemory": self.device_memory,
            "maxTouchPoints": 0,
            "webdriver": false,
            "cookieEnabled": true,
            "onLine": true,
            "pdfViewerEnabled": true,
            "uaPlatform": self.ua_platform,
            "uaPlatformVersion": self.ua_platform_version,
            "locale": self.locale,
            "timezone": self.timezone,
            "screen": {
                "width": self.screen_width,
                "height": self.screen_height,
                "availWidth": self.screen_width,
                "availHeight": self.screen_height,
                "availLeft": 0,
                "availTop": 0,
                "colorDepth": 24,
                "pixelDepth": 24,
                "dpr": self.dpr,
            },
            "fingerprintSeed": self.seed,
        })
    }

    /// Generate one coherent identity for the given policy profile tier.
    /// Both tiers run the same engine; only the device profile differs.
    pub fn generate(seed: u64, policy: Policy) -> Self {
        let mut rng = Rng::new(seed);
        let profile = if policy.enterprise() {
            &OS_PROFILES[rng.below(2)]
        } else {
            &OS_PROFILES[rng.below(OS_PROFILES.len())]
        };
        let chrome_major = *rng.pick(&CHROME_VERSIONS);
        let screen = if policy.enterprise() {
            rng.pick(ENTERPRISE_SCREENS)
        } else {
            rng.pick(profile.screens)
        };
        let locale = rng.pick(&LOCALES);
        let gpu = if policy.enterprise() {
            rng.pick(&ENTERPRISE_GPUS)
        } else {
            rng.pick(profile.gpus)
        };
        Self {
            seed,
            os: profile.name.to_owned(),
            chrome_major,
            user_agent: profile.ua.replace("{version}", &chrome_major.to_string()),
            platform: profile.platform.to_owned(),
            ua_platform: profile.ua_platform.to_owned(),
            ua_platform_version: profile.ua_platform_version.to_owned(),
            locale: locale.0.to_owned(),
            timezone: locale.1.to_owned(),
            languages: locale.2.iter().map(|value| (*value).to_owned()).collect(),
            webgl_vendor: gpu.0.to_owned(),
            webgl_renderer: gpu.1.to_owned(),
            canvas_seed: rng.range(1, 2_147_483_647) as u32,
            audio_seed: rng.range(1, 2_147_483_647) as u32,
            screen_width: screen.0,
            screen_height: screen.1,
            dpr: screen.2,
            hardware_concurrency: if policy.enterprise() {
                4
            } else {
                *rng.pick(&HARDWARE_CONCURRENCY)
            },
            device_memory: if policy.enterprise() {
                8
            } else {
                *rng.pick(&DEVICE_MEMORY)
            },
        }
    }

    /// Stable digest over the browser-visible identity of this session.
    pub fn identity_hash(&self, backend: Backend) -> String {
        let serialized = serde_json::to_vec(&json!({
            "backend": backend.as_str(),
            "identity": self,
        }))
        .expect("identity serializes");
        format!("{:x}", Sha256::digest(serialized))
    }

    /// Device profile JSON the engine reads from `FASTINK_DEVICE_PROFILE`: the
    /// same identity, shaped as the native navigator / screen / window / Intl
    /// getters (see `kernel_patch.apply_device_profile`).
    pub fn device_profile_json(&self) -> String {
        let app_version = self
            .user_agent
            .strip_prefix("Mozilla/")
            .unwrap_or(&self.user_agent)
            .to_string();
        let platform_id = match self.os.as_str() {
            "macos" => "MacIntel",
            "linux" => "Linux x86_64",
            _ => "Win32",
        };
        let avail_height = self.screen_height.saturating_sub(40);
        json!({
            "userAgent": self.user_agent,
            "appVersion": app_version,
            "appName": "Netscape",
            "appCodeName": "Mozilla",
            "platform": platform_id,
            "product": "Gecko",
            "productSub": "20030107",
            "vendor": "Google Inc.",
            "vendorSub": "",
            "language": self.locale,
            "languages": self.languages,
            "hardwareConcurrency": self.hardware_concurrency,
            "deviceMemory": self.device_memory,
            "maxTouchPoints": 0,
            "webdriver": false,
            "cookieEnabled": true,
            "onLine": true,
            "pdfViewerEnabled": true,
            "doNotTrack": serde_json::Value::Null,
            "uaPlatform": self.ua_platform,
            "uaPlatformVersion": self.ua_platform_version,
            "locale": self.locale,
            "timezone": self.timezone,
            "screen": {
                "width": self.screen_width,
                "height": self.screen_height,
                "availWidth": self.screen_width,
                "availHeight": avail_height,
                "availLeft": 0,
                "availTop": 0,
                "colorDepth": 24,
                "pixelDepth": 24,
                "dpr": self.dpr,
            },
            "fingerprintSeed": self.seed as f64,
        })
        .to_string()
    }

    /// Identity values handed to the worker so the page reads them verbatim.
    pub fn worker_override(&self) -> Value {
        json!({
            "os": self.os,
            "chrome_major": self.chrome_major,
            "user_agent": self.user_agent,
            "platform": self.platform,
            "ua_platform": self.ua_platform,
            "ua_platform_version": self.ua_platform_version,
            "locale": self.locale,
            "timezone": self.timezone,
            "languages": self.languages,
            "webgl_vendor": self.webgl_vendor,
            "webgl_renderer": self.webgl_renderer,
            "canvas_seed": self.canvas_seed,
            "audio_seed": self.audio_seed,
            "screen_width": self.screen_width,
            "screen_height": self.screen_height,
            "dpr": self.dpr,
            "hardware_concurrency": self.hardware_concurrency,
            "device_memory": self.device_memory,
        })
    }
}

pub struct Session {
    pub id: String,
    pub backend: Backend,
    pub identity: Identity,
    pub proxy: Option<String>,
    pub engine: Arc<dyn Engine>,
    pub identity_hash: String,
    created: Instant,
    expires: Instant,
    burned: AtomicBool,
    cookies: Mutex<Vec<String>>,
    renders: AtomicU64,
}

impl Session {
    fn new(
        id: String,
        backend: Backend,
        identity: Identity,
        proxy: Option<String>,
        engine: Arc<dyn Engine>,
        ttl: Duration,
    ) -> Self {
        let now = Instant::now();
        let identity_hash = identity.identity_hash(backend);
        Self {
            id,
            backend,
            identity,
            proxy,
            engine,
            identity_hash,
            created: now,
            expires: now + ttl,
            burned: AtomicBool::new(false),
            cookies: Mutex::new(Vec::new()),
            renders: AtomicU64::new(0),
        }
    }

    pub fn needs_rebuild(&self, now: Instant) -> bool {
        self.burned.load(Ordering::SeqCst) || now >= self.expires
    }

    pub fn is_burned(&self) -> bool {
        self.burned.load(Ordering::SeqCst)
    }

    pub fn burn(&self) {
        self.burned.store(true, Ordering::SeqCst);
    }

    pub fn count_render(&self) -> u64 {
        self.renders.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn cookie_header(&self) -> Option<String> {
        let cookies = self.cookies.lock().unwrap();
        (!cookies.is_empty()).then(|| cookies.join("; "))
    }

    pub fn store_cookies(&self, pairs: impl IntoIterator<Item = String>) {
        let mut cookies = self.cookies.lock().unwrap();
        for pair in pairs {
            if !cookies.contains(&pair) {
                cookies.push(pair);
            }
        }
    }

    pub fn age_seconds(&self) -> u64 {
        self.created.elapsed().as_secs()
    }

    pub fn expires_in_seconds(&self) -> u64 {
        self.expires.saturating_duration_since(Instant::now()).as_secs()
    }

    pub fn report(&self) -> Value {
        json!({
            "id": self.id,
            "backend": self.backend.as_str(),
            "identity_hash": self.identity_hash,
            "proxy": self.proxy.is_some(),
            "cookies": self.cookies.lock().unwrap().len(),
            "age_seconds": self.age_seconds(),
            "expires_in_seconds": self.expires_in_seconds(),
            "renders": self.renders.load(Ordering::Relaxed),
            "burned": self.is_burned(),
        })
    }
}

/// Everything a backend instance needs to launch for one session.
pub struct SessionSeed {
    pub id: String,
    pub backend: Backend,
    pub identity: Identity,
    pub proxy: Option<String>,
}

pub type Launcher = Box<dyn Fn(&SessionSeed) -> Result<Arc<dyn Engine>, String> + Send + Sync>;

pub struct SessionManager {
    policy: Policy,
    ttl: Duration,
    proxies: Vec<String>,
    strong_proxies: Vec<String>,
    launch: Launcher,
    current: tokio::sync::Mutex<Option<Arc<Session>>>,
    serial: AtomicU64,
    rebuilds: AtomicU64,
    consecutive_burns: AtomicU64,
}

impl SessionManager {
    pub fn new(
        policy: Policy,
        ttl: Duration,
        proxies: Vec<String>,
        strong_proxies: Vec<String>,
        launch: Launcher,
    ) -> Self {
        Self {
            policy,
            ttl,
            proxies,
            strong_proxies,
            launch,
            current: tokio::sync::Mutex::new(None),
            serial: AtomicU64::new(0),
            rebuilds: AtomicU64::new(0),
            consecutive_burns: AtomicU64::new(0),
        }
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    pub fn backend(&self) -> Backend {
        self.policy.backend()
    }

    fn fresh_seed(&self, serial: u64) -> u64 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos() as u64)
            .unwrap_or(0);
        nanos ^ serial.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((std::process::id() as u64) << 32)
    }

    fn create(&self) -> Result<Arc<Session>, String> {
        let serial = self.serial.fetch_add(1, Ordering::Relaxed);
        let seed = self.fresh_seed(serial);
        let pool = if self.policy.enterprise() && !self.strong_proxies.is_empty() {
            &self.strong_proxies
        } else {
            &self.proxies
        };
        let proxy = (!pool.is_empty()).then(|| pool[(serial as usize) % pool.len()].clone());
        let identity = Identity::generate(seed, self.policy);
        let id = format!("s-{seed:016x}");
        let seed = SessionSeed {
            id: id.clone(),
            backend: self.backend(),
            identity: identity.clone(),
            proxy: proxy.clone(),
        };
        let engine = (self.launch)(&seed)?;
        Ok(Arc::new(Session::new(
            id,
            self.backend(),
            identity,
            proxy,
            engine,
            self.ttl,
        )))
    }

    fn retire(&self, session: Arc<Session>) {
        self.rebuilds.fetch_add(1, Ordering::Relaxed);
        tokio::spawn(async move {
            session.engine.shutdown().await;
        });
    }

    /// The active session for the current backend. An expired or burned
    /// session is replaced as a whole (new identity, new proxy, new context)
    /// before the request is served.
    pub async fn acquire(&self) -> Result<Arc<Session>, String> {
        let mut guard = self.current.lock().await;
        let now = Instant::now();
        if let Some(session) = guard.as_ref() {
            if !session.needs_rebuild(now) {
                return Ok(Arc::clone(session));
            }
            if let Some(old) = guard.take() {
                self.retire(old);
            }
        }
        let session = self.create()?;
        *guard = Some(Arc::clone(&session));
        Ok(session)
    }

    /// Mark a session burned and drop it; the next request starts afresh.
    /// The backend stays exactly the same. Returns the number of consecutive
    /// burned renders since the last successful one.
    pub async fn burn(&self, session: &Arc<Session>) -> u64 {
        session.burn();
        let mut guard = self.current.lock().await;
        if guard
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, session))
        {
            if let Some(old) = guard.take() {
                self.retire(old);
            }
        }
        self.consecutive_burns.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// A clean render resets the consecutive burn streak.
    pub fn note_success(&self) {
        self.consecutive_burns.store(0, Ordering::SeqCst);
    }

    pub fn consecutive_burns(&self) -> u64 {
        self.consecutive_burns.load(Ordering::SeqCst)
    }

    pub fn worker_pid(&self) -> Option<u32> {
        let guard = self.current.try_lock().ok()?;
        guard.as_ref()?.engine.worker_pid()
    }

    pub async fn browser_stats(&self) -> BrowserStats {
        let current = self.current.lock().await;
        current
            .as_ref()
            .map(|session| session.engine.stats())
            .unwrap_or_default()
    }

    pub fn rebuilds(&self) -> u64 {
        self.rebuilds.load(Ordering::Relaxed)
    }

    pub async fn shutdown(&self) {
        if let Some(session) = self.current.lock().await.take() {
            session.engine.shutdown().await;
        }
    }

    pub async fn report(&self) -> Value {
        let current = self.current.lock().await;
        json!({
            "policy": self.policy.as_str(),
            "backend": self.backend().as_str(),
            "ttl_seconds": self.ttl.as_secs(),
            "rebuilds": self.rebuilds(),
            "consecutive_burns": self.consecutive_burns(),
            "proxies": self.proxies.len(),
            "strong_proxies": self.strong_proxies.len(),
            "current": current.as_ref().map(|session| session.report()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::{BoxFuture, BrowserStats, Engine, Reply};
    use axum::http::StatusCode;
    use serde_json::json;

    struct StubEngine;

    impl Engine for StubEngine {
        fn stats(&self) -> BrowserStats {
            BrowserStats::default()
        }

        fn worker_pid(&self) -> Option<u32> {
            None
        }

        fn render<'a>(&'a self, _fixture: &'a str) -> BoxFuture<'a, Reply> {
            Box::pin(async { (StatusCode::OK, json!({"snapshot": "x", "refs": {}})) })
        }

        fn render_target<'a>(
            &'a self,
            _target: &'a crate::targets::Target,
            _token: Option<String>,
        ) -> BoxFuture<'a, Reply> {
            Box::pin(async { (StatusCode::OK, json!({"snapshot": "x", "refs": {}})) })
        }

        fn shutdown<'a>(&'a self) -> BoxFuture<'a, ()> {
            Box::pin(async {})
        }
    }

    fn manager(policy: Policy, ttl: Duration) -> SessionManager {
        SessionManager::new(
            policy,
            ttl,
            vec!["http://127.0.0.1:8080".into()],
            Vec::new(),
            Box::new(|_| Ok(Arc::new(StubEngine) as Arc<dyn Engine>)),
        )
    }

    #[test]
    fn identity_is_a_pure_function_of_the_seed() {
        let first = Identity::generate(42, Policy::Economy);
        let second = Identity::generate(42, Policy::Economy);
        let other = Identity::generate(43, Policy::Economy);
        assert_eq!(first.identity_hash(Backend::Fastink), second.identity_hash(Backend::Fastink));
        assert_ne!(first.identity_hash(Backend::Fastink), other.identity_hash(Backend::Fastink));
        assert_eq!(first.timezone, second.timezone);
        assert_eq!(first.webgl_renderer, second.webgl_renderer);
        assert_eq!(first.canvas_seed, second.canvas_seed);
        assert!(first.languages.contains(&first.locale));
    }

    #[test]
    fn both_policies_share_one_engine() {
        assert_eq!(Policy::Economy.backend(), Backend::Fastink);
        assert_eq!(Policy::Stealth.backend(), Backend::Fastink);
        assert!(!Policy::Economy.enterprise());
        assert!(Policy::Stealth.enterprise());
    }

    #[test]
    fn stealth_profile_is_enterprise_software_rendering() {
        let identity = Identity::generate(7, Policy::Stealth);
        assert!(identity.webgl_renderer.contains("SwiftShader") || identity.webgl_renderer.contains("llvmpipe"));
        assert_eq!(identity.device_memory, 8);
        assert_eq!(identity.hardware_concurrency, 4);
    }

    #[test]
    fn slot_limit_caps_by_memory() {
        // 110 MiB per instance: the README peak gate, so a slot never
        // oversubscribes the cgroup budget.
        assert_eq!(slot_limit(None, None), 4);
        assert_eq!(slot_limit(Some(8), None), 8);
        // 1 GiB / 110 MiB fits nine instances.
        assert_eq!(slot_limit(Some(8), Some(1024 * 1024 * 1024)), 8);
        assert_eq!(slot_limit(Some(32), Some(1024 * 1024 * 1024)), 9);
        assert_eq!(slot_limit(Some(32), Some(600 * 1024 * 1024)), 5);
        // Never zero slots.
        assert_eq!(slot_limit(Some(4), Some(1024)), 1);
    }

    #[tokio::test]
    async fn ten_renders_share_one_identity() {
        let manager = manager(Policy::Economy, Duration::from_secs(2400));
        let mut seen = Vec::new();
        for _ in 0..10 {
            let session = manager.acquire().await.unwrap();
            session.count_render();
            seen.push((session.id.clone(), session.identity_hash.clone()));
        }
        assert!(seen.windows(2).all(|pair| pair[0] == pair[1]));
        assert_eq!(seen[0].0, seen[9].0);
    }

    #[tokio::test]
    async fn expiry_rebuilds_the_whole_session() {
        let manager = manager(Policy::Stealth, Duration::from_millis(40));
        let first = manager.acquire().await.unwrap();
        let first_id = first.id.clone();
        let first_hash = first.identity_hash.clone();
        assert_eq!(first.backend, Backend::Fastink);
        tokio::time::sleep(Duration::from_millis(60)).await;
        let second = manager.acquire().await.unwrap();
        assert_ne!(second.id, first_id);
        assert_ne!(second.identity_hash, first_hash);
        assert_eq!(second.backend, Backend::Fastink);
        assert_ne!(second.identity.seed, first.identity.seed);
        assert_eq!(manager.rebuilds(), 1);
        // Identity never mixes after the rebuild.
        for _ in 0..10 {
            let again = manager.acquire().await.unwrap();
            assert_eq!(again.id, second.id);
            assert_eq!(again.identity_hash, second.identity_hash);
        }
    }

    #[tokio::test]
    async fn burn_rebuilds_without_switching_backend() {
        let manager = manager(Policy::Stealth, Duration::from_secs(2400));
        let first = manager.acquire().await.unwrap();
        manager.burn(&first).await;
        assert!(first.is_burned());
        let second = manager.acquire().await.unwrap();
        assert_ne!(second.id, first.id);
        assert_eq!(second.backend, first.backend);
        assert_ne!(second.identity_hash, first.identity_hash);
    }

    #[tokio::test]
    async fn proxies_rotate_per_session() {
        let manager = SessionManager::new(
            Policy::Economy,
            Duration::from_millis(30),
            vec!["http://a".into(), "http://b".into()],
            vec!["http://strong".into()],
            Box::new(|_| Ok(Arc::new(StubEngine) as Arc<dyn Engine>)),
        );
        let first = manager.acquire().await.unwrap();
        assert_eq!(first.proxy.as_deref(), Some("http://a"));
        tokio::time::sleep(Duration::from_millis(50)).await;
        let second = manager.acquire().await.unwrap();
        assert_eq!(second.proxy.as_deref(), Some("http://b"));
    }

    #[tokio::test]
    async fn stealth_policy_uses_the_strong_proxy_pool() {
        let manager = SessionManager::new(
            Policy::Stealth,
            Duration::from_secs(2400),
            vec!["http://consumer".into()],
            vec!["http://strong".into()],
            Box::new(|_| Ok(Arc::new(StubEngine) as Arc<dyn Engine>)),
        );
        let session = manager.acquire().await.unwrap();
        assert_eq!(session.proxy.as_deref(), Some("http://strong"));
        assert_eq!(session.backend, Backend::Fastink);
    }
}
