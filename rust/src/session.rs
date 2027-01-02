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

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::browser::{BrowserStats, Engine};
use crate::resilience::{now_ms, BlockClass, SessionBudget, Survival};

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

/// TLS/HTTP2 client profile every session uses for its egress (see
/// `l1_http.rs`: `wreq_util::Emulation::Chrome147`). Part of the session
/// identity group; a burned session is rebuilt with the same engine and TLS
/// stack but a new seed / proxy exit / cookie jar / canvas+audio seed.
pub const SESSION_TLS_PROFILE: &str = "chrome-147";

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

const CHROME_VERSIONS: [u32; 6] = [143, 144, 145, 146, 147, 148];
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
    /// Every `Sec-CH-UA-*` / `Sec-CH-Prefers-*` Client Hint the device
    /// profile claims, produced by the same generator as the User-Agent. The
    /// engine and the HTTP client read this map instead of re-deriving hints
    /// from the UA, so the page, the wire headers and `getHighEntropyValues`
    /// all report the very same values.
    #[serde(default)]
    pub ua_client_hints: BTreeMap<String, String>,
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
    #[serde(default)]
    pub fonts: Vec<String>,
    /// The complete device profile (WebGL/AudioContext/font tables, client
    /// hints, connection, permissions, mediaDevices, storage, Intl, plugins,
    /// battery, speech voices, coherence score). Every browser fingerprint
    /// field of the session is part of this struct, so `identity_hash` covers
    /// all of them.
    pub device: device_profile::DeviceProfile,
}

/// Enterprise fleet machines render with a software rasteriser and no GPU.
/// SwiftShader is left out on purpose: CreepJS flags it as `hasSwiftShader`
/// (`like headless` 6%), while llvmpipe stays at 0%.
const ENTERPRISE_GPUS: [(&str, &str); 1] = [("Mesa", "llvmpipe (LLVM 18.1.8, 256 bits)")];

const ENTERPRISE_SCREENS: &[(u32, u32, f64)] = &[
    (1366, 768, 1.0),
    (1920, 1080, 1.0),
    (1600, 900, 1.0),
    (1440, 900, 1.0),
];

impl Identity {
    /// Generate one coherent identity for the given policy profile tier.
    /// Both tiers run the same engine; only the device profile differs: the
    /// enterprise tier is the software-rendering machine the device-profile
    /// sampler produces for `Policy::Stealth`.
    pub fn generate(seed: u64, policy: Policy) -> Self {
        let device = if policy.enterprise() {
            device_profile::DeviceProfile::enterprise(seed)
        } else {
            device_profile::DeviceProfile::from_seed(seed, None)
        }
        .unwrap_or_else(|_| {
            device_profile::DeviceProfile::from_seed(seed, Some("windows"))
                .expect("windows profile is always coherent")
        });
        let unquote = |value: &str| value.trim_matches('"').to_string();
        let mut languages = device.languages.clone();
        if !languages.iter().any(|lang| lang == &device.locale) {
            languages.insert(0, device.locale.clone());
        }
        let os = device.os.clone();
        let ua_client_hints = device_profile::wire_claim(&device).hints;
        let ua_platform = unquote(&device.sec_ch_ua_platform);
        let ua_platform_version = unquote(&device.sec_ch_ua_platform_version);
        Self {
            seed,
            os,
            chrome_major: device.chrome_major,
            user_agent: device.ua.clone(),
            platform: device.platform.clone(),
            ua_platform,
            ua_platform_version,
            ua_client_hints,
            locale: device.locale.clone(),
            timezone: device.timezone.clone(),
            languages,
            webgl_vendor: device.webgl.vendor.clone(),
            webgl_renderer: device.webgl.renderer.clone(),
            canvas_seed: device.canvas_seed,
            audio_seed: device.audio_seed,
            screen_width: device.screen.w,
            screen_height: device.screen.h,
            dpr: device.screen.dpr,
            hardware_concurrency: device.hw_concurrency,
            device_memory: device.device_memory,
            fonts: device.fonts.clone(),
            device,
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
        let device = &self.device;
        let screen = json!({
            "width": device.screen.w,
            "height": device.screen.h,
            "availWidth": device.screen.avail_w,
            "availHeight": device.screen.avail_h,
            "availLeft": device.screen.avail_left,
            "availTop": device.screen.avail_top,
            "left": device.screen.left,
            "top": device.screen.top,
            "outerWidth": device.screen.w,
            "outerHeight": device.screen.avail_h,
            "colorDepth": device.screen.depth,
            "pixelDepth": device.screen.pixel_depth,
            "dpr": device.screen.dpr,
        });
        let mut map = serde_json::Map::new();
        let mut put = |key: &str, value: Value| {
            map.insert(key.to_string(), value);
        };
        put("userAgent", json!(self.user_agent));
        put("appVersion", json!(app_version));
        put("appName", json!("Netscape"));
        put("appCodeName", json!("Mozilla"));
        put("platform", json!(platform_id));
        put("product", json!("Gecko"));
        put("productSub", json!("20030107"));
        put("vendor", json!("Google Inc."));
        put("vendorSub", json!(""));
        put("language", json!(self.locale));
        put("languages", json!(self.languages));
        put("hardwareConcurrency", json!(self.hardware_concurrency));
        put("deviceMemory", json!(self.device_memory));
        put("webglVendor", json!(self.webgl_vendor));
        put("webglRenderer", json!(self.webgl_renderer));
        put("webglExtensions", json!(device.webgl.extensions));
        put("webglParams", json!(device.webgl.params));
        put("maxTouchPoints", json!(0));
        put("webdriver", json!(false));
        put("cookieEnabled", json!(true));
        put("onLine", json!(true));
        put("pdfViewerEnabled", json!(true));
        put("doNotTrack", Value::Null);
        put("uaPlatform", json!(self.ua_platform));
        put("uaPlatformVersion", json!(self.ua_platform_version));
        put("uaClientHints", json!(self.ua_client_hints));
        put("locale", json!(self.locale));
        put("timezone", json!(self.timezone));
        put("screen", screen);
        put("fingerprintSeed", json!(self.seed as f64));
        put("fonts", json!(self.fonts));
        put("audio_noise_seed", json!(self.audio_seed));
        put("canvas_noise_seed", json!(self.canvas_seed));
        put("audioFingerprint", json!(device.audio_fingerprint));
        put("connection", json!(device.connection));
        put("permissions", json!(device.permissions));
        put("mediaDevices", json!(device.media_devices));
        put("storage", json!(device.storage));
        put("intl", json!(device.intl));
        put("plugins", json!(device.plugins));
        put("mimeTypes", json!(device.mime_types));
        put("battery", json!(device.battery));
        put("speechVoices", json!(device.speech_voices));
        put("coherenceScore", json!(device.coherence_score));
        drop(put);
        Value::Object(map).to_string()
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
            "fonts": self.fonts,
            "screen_width": self.screen_width,
            "screen_height": self.screen_height,
            "screen_avail_height": self.screen_height.saturating_sub(40),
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

    pub fn renders(&self) -> u64 {
        self.renders.load(Ordering::Relaxed)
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
        self.expires
            .saturating_duration_since(Instant::now())
            .as_secs()
    }

    /// The five components that make up one session identity. A session is a
    /// whole group; burning or expiring rebuilds every one of them together.
    pub fn components(&self) -> Value {
        json!({
            "seed": self.identity.seed,
            "proxy_exit": self.proxy,
            "cookie_jar": self.cookies.lock().unwrap().clone(),
            "tls_profile": SESSION_TLS_PROFILE,
            "canvas_seed": self.identity.canvas_seed,
            "audio_seed": self.identity.audio_seed,
        })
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
            "tls_profile": SESSION_TLS_PROFILE,
            "coherence_score": self.identity.device.coherence_score,
            "coherence_ok": self.identity.device.coherence_score >= device_profile::MIN_COHERENCE_SCORE,
            "components": self.components(),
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
    survival: Survival,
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
            survival: Survival::new(SessionBudget::default()),
        }
    }

    /// Replace the default render/age budget for proactive session rotation.
    pub fn with_budget(mut self, budget: SessionBudget) -> Self {
        self.survival = Survival::new(budget);
        self
    }

    pub fn survival(&self) -> &Survival {
        &self.survival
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
        let proxy = (!pool.is_empty()).then(|| {
            let offset = serial as usize % pool.len();
            let mut rotated: Vec<String> = pool[offset..].to_vec();
            rotated.extend_from_slice(&pool[..offset]);
            self.survival
                .best_proxy(&rotated, now_ms())
                .unwrap_or_else(|| pool[offset].clone())
        });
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
            let expired = session.needs_rebuild(now);
            let budget_spent = self
                .survival
                .budget()
                .exhausted(session.renders(), session.age_seconds());
            if !expired && !budget_spent {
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
        self.burn_class(session, BlockClass::Forbidden).await
    }

    /// Burn with the origin's block class: the graded backoff escalates for
    /// that tier, the exit IP is penalised and quarantined, and the whole
    /// identity group (seed + proxy + cookie jar + TLS profile + canvas/audio
    /// seeds) is retired together.
    pub async fn burn_class(&self, session: &Arc<Session>, class: BlockClass) -> u64 {
        self.survival
            .on_block(session.proxy.as_deref(), class, now_ms());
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

    /// A rate-limited (429) render: graded backoff and an exit-IP penalty, but
    /// the identity group survives and stays current.
    pub async fn backoff(&self, session: &Arc<Session>, class: BlockClass) {
        self.survival
            .on_block(session.proxy.as_deref(), class, now_ms());
    }

    /// A clean render resets the consecutive burn streak.
    pub fn note_success(&self) {
        self.consecutive_burns.store(0, Ordering::SeqCst);
    }

    /// A clean render on a live session: resets the burn streak and restores
    /// the exit IP's reputation.
    pub fn note_success_in(&self, session: &Session) {
        self.consecutive_burns.store(0, Ordering::SeqCst);
        self.survival.on_success(session.proxy.as_deref(), now_ms());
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
            "resilience": self.survival.report(now_ms()),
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
        assert_eq!(
            first.identity_hash(Backend::Fastink),
            second.identity_hash(Backend::Fastink)
        );
        assert_ne!(
            first.identity_hash(Backend::Fastink),
            other.identity_hash(Backend::Fastink)
        );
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
        assert!(
            identity.webgl_renderer.contains("SwiftShader")
                || identity.webgl_renderer.contains("llvmpipe")
        );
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
    async fn hundred_requests_share_one_fingerprint_hash() {
        let manager = manager(Policy::Economy, Duration::from_secs(2400));
        let first = manager.acquire().await.unwrap();
        let id = first.id.clone();
        let hash = first.identity_hash.clone();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..100 {
            let session = manager.acquire().await.unwrap();
            session.count_render();
            assert_eq!(session.id, id, "same session for 100 requests");
            assert_eq!(session.identity_hash, hash, "fingerprint hash drifted");
            seen.insert(session.identity_hash.clone());
        }
        assert_eq!(seen.len(), 1);
        assert!(first.identity.device.coherence_score >= device_profile::MIN_COHERENCE_SCORE);
        let components = first.components();
        for key in [
            "seed",
            "proxy_exit",
            "cookie_jar",
            "tls_profile",
            "canvas_seed",
            "audio_seed",
        ] {
            assert!(
                components.get(key).is_some(),
                "session component {key} missing"
            );
        }
        // Burning swaps the whole group: new seed and new canvas/audio seeds.
        manager.burn(&first).await;
        let second = manager.acquire().await.unwrap();
        assert_ne!(second.identity.seed, first.identity.seed);
        assert_ne!(second.identity.canvas_seed, first.identity.canvas_seed);
        assert_ne!(second.identity.audio_seed, first.identity.audio_seed);
        assert_ne!(second.identity_hash, hash);
    }

    #[test]
    fn identity_carries_the_device_profile_api_surface() {
        let identity = Identity::generate(1234, Policy::Economy);
        let value: Value = serde_json::from_str(&identity.device_profile_json()).unwrap();
        for key in [
            "connection",
            "permissions",
            "mediaDevices",
            "storage",
            "intl",
            "plugins",
            "mimeTypes",
            "battery",
            "speechVoices",
            "coherenceScore",
        ] {
            assert!(
                value.get(key).is_some(),
                "device profile json missing {key}"
            );
        }
        assert_eq!(value["plugins"].as_array().unwrap().len(), 5);
        assert_eq!(value["mimeTypes"].as_array().unwrap().len(), 2);
        let screen = &value["screen"];
        for key in ["availLeft", "availTop", "left", "top"] {
            assert!(screen.get(key).is_some(), "screen missing {key}");
        }
        assert_eq!(value["battery"]["charging"], true);
        let device: device_profile::DeviceProfile =
            serde_json::from_value(serde_json::to_value(&identity.device).unwrap()).unwrap();
        assert!(device.coherence_score >= device_profile::MIN_COHERENCE_SCORE);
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

    #[tokio::test]
    async fn session_budget_rotates_the_group_before_it_burns() {
        use crate::resilience::SessionBudget;
        let manager =
            manager(Policy::Economy, Duration::from_secs(2400)).with_budget(SessionBudget {
                max_renders: 3,
                max_age_seconds: 3600,
            });
        let first = manager.acquire().await.unwrap();
        for _ in 0..3 {
            first.count_render();
        }
        let second = manager.acquire().await.unwrap();
        assert_ne!(second.id, first.id);
        assert_ne!(second.identity_hash, first.identity_hash);
        assert_ne!(second.identity.seed, first.identity.seed);
        assert_eq!(
            second.proxy, first.proxy,
            "same exit keeps the reputation score"
        );
        assert!(!first.is_burned());
        assert_eq!(manager.rebuilds(), 1);
        // The fresh session starts with a zero render budget.
        assert_eq!(second.renders(), 0);
    }

    #[tokio::test]
    async fn rate_limited_backoff_keeps_the_session_and_penalises_the_exit() {
        let manager = manager(Policy::Economy, Duration::from_secs(2400));
        let first = manager.acquire().await.unwrap();
        manager.backoff(&first, BlockClass::RateLimited).await;
        assert!(!first.is_burned());
        assert_eq!(manager.rebuilds(), 0);
        let again = manager.acquire().await.unwrap();
        assert_eq!(again.id, first.id, "429 does not retire the identity group");
        let report = manager.report().await;
        assert_eq!(report["resilience"]["block_counts"]["rate_limited"], 1);
        let exit = report["resilience"]["reputation"]["http://127.0.0.1:8080"].clone();
        assert_eq!(exit["blocks"], 1);
        assert!(exit["score"].as_f64().unwrap() < 100.0);
        assert!(exit["quarantined_for_ms"].as_u64().unwrap() > 0);
    }

    #[tokio::test]
    async fn quarantined_exit_is_avoided_by_the_next_session() {
        let manager = SessionManager::new(
            Policy::Economy,
            Duration::from_secs(2400),
            vec!["http://a".into(), "http://b".into()],
            Vec::new(),
            Box::new(|_| Ok(Arc::new(StubEngine) as Arc<dyn Engine>)),
        );
        let first = manager.acquire().await.unwrap();
        assert_eq!(first.proxy.as_deref(), Some("http://a"));
        manager.burn_class(&first, BlockClass::Forbidden).await;
        let second = manager.acquire().await.unwrap();
        assert_eq!(second.proxy.as_deref(), Some("http://b"));
        assert_ne!(second.identity_hash, first.identity_hash);
        let report = manager.report().await;
        let exits = &report["resilience"]["reputation"];
        assert_eq!(exits["http://a"]["blocks"], 1);
        assert_eq!(exits["http://a"]["available"], false);
    }
}
