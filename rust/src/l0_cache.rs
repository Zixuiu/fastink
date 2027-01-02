use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::l1_http::Validators;

const CAPACITY: usize = 256;
const BYTE_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub url: String,
    pub accept: String,
    pub accept_language: String,
    pub egress_ip: String,
    pub policy: String,
}

impl Key {
    pub fn new(
        url: impl Into<String>,
        accept: Option<&str>,
        accept_language: Option<&str>,
        policy: impl Into<String>,
    ) -> Self {
        Self {
            url: url.into(),
            accept: accept.unwrap_or("*/*").to_owned(),
            accept_language: accept_language.unwrap_or("").to_owned(),
            egress_ip: egress_ip(),
            policy: policy.into(),
        }
    }

    /// The cache key digest: hash(url + key request headers + policy + egress IP).
    /// A `stealth` result can never be served to an `economy` request.
    pub fn digest(&self) -> String {
        let material = format!(
            "{}\n{}\n{}\n{}\n{}",
            self.url, self.accept, self.accept_language, self.egress_ip, self.policy
        );
        format!("{:x}", Sha256::digest(material.as_bytes()))
    }
}

fn egress_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| socket.connect("1.1.1.1:80").map(|_| socket))
        .ok()
        .and_then(|socket| socket.local_addr().ok())
        .map(|address| address.ip().to_string())
        .unwrap_or_else(|| "unknown".to_owned())
}

struct Inner {
    entries: HashMap<Key, Entry>,
    order: VecDeque<Key>,
    bytes: usize,
    evictions: u64,
}

pub struct Cache {
    inner: Mutex<Inner>,
    ttl: Duration,
    max_bytes: usize,
}

#[derive(Clone)]
pub struct Entry {
    pub output: Value,
    pub validators: Validators,
    saved: Instant,
    ttl: Option<Duration>,
    bytes: usize,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self::with_max_bytes(ttl, BYTE_LIMIT)
    }

    pub fn with_max_bytes(ttl: Duration, max_bytes: usize) -> Self {
        Self {
            inner: Mutex::new(Inner {
                entries: HashMap::new(),
                order: VecDeque::new(),
                bytes: 0,
                evictions: 0,
            }),
            ttl,
            max_bytes,
        }
    }

    pub async fn fresh(&self, key: &Key) -> Option<Value> {
        let mut inner = self.inner.lock().await;
        let fresh = inner
            .entries
            .get(key)
            .is_some_and(|entry| entry.saved.elapsed() < entry.ttl(self.ttl));
        if !fresh {
            return None;
        }
        let output = inner.entries.get(key)?.output.clone();
        touch(&mut inner, key);
        Some(output)
    }

    pub async fn validators(&self, key: &Key) -> Option<Validators> {
        self.inner
            .lock()
            .await
            .entries
            .get(key)
            .map(|entry| entry.validators.clone())
    }

    pub async fn insert(&self, key: Key, entry: Entry) {
        if entry.ttl(self.ttl).is_zero() {
            return;
        }
        let mut inner = self.inner.lock().await;
        if let Some(previous) = inner.entries.insert(key.clone(), entry) {
            inner.bytes = inner.bytes.saturating_sub(previous.bytes);
        }
        if let Some(entry) = inner.entries.get(&key) {
            inner.bytes += entry.bytes;
        }
        touch(&mut inner, &key);
        while inner.entries.len() > CAPACITY || inner.bytes > self.max_bytes {
            let Some(oldest) = inner.order.pop_front() else {
                break;
            };
            if inner.entries.contains_key(&oldest) {
                if let Some(removed) = inner.entries.remove(&oldest) {
                    inner.bytes = inner.bytes.saturating_sub(removed.bytes);
                    inner.evictions += 1;
                }
            }
        }
    }

    pub async fn revalidate(&self, key: &Key, validators: Validators) -> Option<Value> {
        let mut inner = self.inner.lock().await;
        let entry = inner.entries.get_mut(key)?;
        entry.saved = Instant::now();
        entry.validators = Validators {
            etag: validators.etag.or_else(|| entry.validators.etag.clone()),
            last_modified: validators
                .last_modified
                .or_else(|| entry.validators.last_modified.clone()),
        };
        let output = entry.output.clone();
        touch(&mut inner, key);
        Some(output)
    }

    pub async fn remove(&self, key: &Key) {
        let mut inner = self.inner.lock().await;
        inner_remove(&mut inner, key);
    }

    /// Drop every entry, or only the entries stored for `url`.
    pub async fn invalidate(&self, url: Option<&str>) -> usize {
        let mut inner = self.inner.lock().await;
        let keys: Vec<Key> = inner
            .entries
            .keys()
            .filter(|key| url.is_none_or(|url| key.url == url))
            .cloned()
            .collect();
        for key in &keys {
            inner_remove(&mut inner, key);
        }
        keys.len()
    }

    pub async fn report(&self) -> Value {
        let inner = self.inner.lock().await;
        json!({
            "ttl_seconds": self.ttl.as_secs(),
            "max_entries": CAPACITY,
            "max_bytes": self.max_bytes,
            "entries": inner.entries.len(),
            "approx_bytes": inner.bytes,
            "evictions": inner.evictions,
        })
    }
}

impl Entry {
    pub fn new(output: Value, validators: Validators) -> Self {
        Self::build(output, validators, None)
    }

    pub fn with_ttl(output: Value, validators: Validators, ttl: Duration) -> Self {
        Self::build(output, validators, Some(ttl))
    }

    fn build(output: Value, validators: Validators, ttl: Option<Duration>) -> Self {
        let bytes = approx_bytes(&output, &validators);
        Self {
            output,
            validators,
            saved: Instant::now(),
            ttl,
            bytes,
        }
    }

    fn ttl(&self, default: Duration) -> Duration {
        self.ttl.unwrap_or(default)
    }
}

fn approx_bytes(output: &Value, validators: &Validators) -> usize {
    serde_json::to_vec(output).map_or(0, |bytes| bytes.len())
        + validators.etag.as_ref().map_or(0, |value| value.len())
        + validators
            .last_modified
            .as_ref()
            .map_or(0, |value| value.len())
}

fn touch(inner: &mut Inner, key: &Key) {
    if let Some(position) = inner.order.iter().position(|item| item == key) {
        inner.order.remove(position);
    }
    inner.order.push_back(key.clone());
}

fn inner_remove(inner: &mut Inner, key: &Key) {
    if let Some(removed) = inner.entries.remove(key) {
        inner.bytes = inner.bytes.saturating_sub(removed.bytes);
    }
    inner.order.retain(|item| item != key);
}

/// Single-flight gate: concurrent requests for the same cache key wait for one
/// leader instead of all hitting the upstream at once.
pub struct Flight {
    slots: StdMutex<HashMap<Key, Arc<Mutex<()>>>>,
}

impl Flight {
    pub fn new() -> Self {
        Self {
            slots: StdMutex::new(HashMap::new()),
        }
    }

    /// Wait for any in-flight request for `key` to finish. After acquiring, the
    /// caller should re-check the cache: the leader may have filled it.
    pub async fn acquire(&self, key: Key) -> FlightGuard<'_> {
        let slot = {
            let mut slots = self
                .slots
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            slots
                .entry(key.clone())
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        };
        let guard = slot.clone().lock_owned().await;
        FlightGuard {
            flight: self,
            key,
            slot,
            guard: Some(guard),
        }
    }
}

pub struct FlightGuard<'a> {
    flight: &'a Flight,
    key: Key,
    slot: Arc<Mutex<()>>,
    guard: Option<OwnedMutexGuard<()>>,
}

impl Drop for FlightGuard<'_> {
    fn drop(&mut self) {
        self.guard.take();
        let mut slots = self
            .flight
            .slots
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if slots
            .get(&self.key)
            .is_some_and(|current| Arc::ptr_eq(current, &self.slot))
        {
            slots.remove(&self.key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(url: &str) -> Key {
        Key {
            url: url.into(),
            accept: "*/*".into(),
            accept_language: String::new(),
            egress_ip: "127.0.0.1".into(),
            policy: "economy".into(),
        }
    }

    fn entry(tag: &str) -> Entry {
        Entry::new(json!({"snapshot": tag, "refs": {}}), Validators::default())
    }

    #[tokio::test]
    async fn serves_fresh_entries_within_ttl() {
        let cache = Cache::new(Duration::from_secs(30));
        cache.insert(key("http://a"), entry("a")).await;
        assert_eq!(
            cache.fresh(&key("http://a")).await,
            Some(json!({"snapshot": "a", "refs": {}}))
        );
        assert_eq!(cache.fresh(&key("http://b")).await, None);
    }

    #[tokio::test]
    async fn expires_entries_after_ttl() {
        let cache = Cache::new(Duration::from_millis(20));
        cache.insert(key("http://a"), entry("a")).await;
        tokio::time::sleep(Duration::from_millis(40)).await;
        assert_eq!(cache.fresh(&key("http://a")).await, None);
    }

    #[tokio::test]
    async fn zero_ttl_disables_caching() {
        let cache = Cache::new(Duration::ZERO);
        cache.insert(key("http://a"), entry("a")).await;
        assert_eq!(cache.fresh(&key("http://a")).await, None);
        assert_eq!(cache.report().await["entries"], 0);
    }

    #[tokio::test]
    async fn per_entry_ttl_overrides_default() {
        let cache = Cache::new(Duration::from_secs(30));
        cache
            .insert(
                key("http://short"),
                Entry::with_ttl(
                    json!({"snapshot": "s", "refs": {}}),
                    Validators::default(),
                    Duration::from_millis(10),
                ),
            )
            .await;
        cache.insert(key("http://long"), entry("l")).await;
        tokio::time::sleep(Duration::from_millis(25)).await;
        assert_eq!(cache.fresh(&key("http://short")).await, None);
        assert!(cache.fresh(&key("http://long")).await.is_some());
    }

    #[tokio::test]
    async fn evicts_least_recently_used_and_tracks_bytes() {
        let cache = Cache::new(Duration::from_secs(30));
        for index in 0..CAPACITY {
            cache
                .insert(key(&format!("http://{index}")), entry("x"))
                .await;
        }
        assert!(cache.fresh(&key("http://0")).await.is_some());
        cache.insert(key("http://new"), entry("new")).await;
        assert_eq!(cache.fresh(&key("http://1")).await, None);
        assert!(cache.fresh(&key("http://0")).await.is_some());
        let report = cache.report().await;
        assert_eq!(report["entries"], CAPACITY);
        assert_eq!(report["evictions"], 1);
        assert!(report["approx_bytes"].as_u64().unwrap() > 0);
    }

    #[tokio::test]
    async fn evicts_oldest_entries_past_the_byte_limit() {
        let cache = Cache::with_max_bytes(Duration::from_secs(30), 200);
        for index in 0..8 {
            cache
                .insert(key(&format!("http://{index}")), entry(&"x".repeat(40)))
                .await;
        }
        let report = cache.report().await;
        assert!(report["entries"].as_u64().unwrap() < 8);
        assert!(report["approx_bytes"].as_u64().unwrap() <= 200);
        assert_eq!(report["max_bytes"], 200);
        assert!(cache.fresh(&key("http://0")).await.is_none());
        assert!(cache.fresh(&key("http://7")).await.is_some());
    }

    #[tokio::test]
    async fn invalidates_by_url_or_all() {
        let cache = Cache::new(Duration::from_secs(30));
        cache.insert(key("http://a"), entry("a")).await;
        cache.insert(key("http://b"), entry("b")).await;
        assert_eq!(cache.invalidate(Some("http://a")).await, 1);
        assert!(cache.fresh(&key("http://a")).await.is_none());
        assert!(cache.fresh(&key("http://b")).await.is_some());
        assert_eq!(cache.invalidate(None).await, 1);
        let report = cache.report().await;
        assert_eq!(report["entries"], 0);
        assert_eq!(report["approx_bytes"], 0);
    }

    #[test]
    fn cache_key_digest_includes_policy_and_headers() {
        let economy = Key::new(
            "http://example.test/page",
            Some("text/html"),
            Some("en-US"),
            "economy",
        );
        let stealth = Key::new(
            "http://example.test/page",
            Some("text/html"),
            Some("en-US"),
            "stealth",
        );
        assert_ne!(economy.digest(), stealth.digest());
        let other_accept = Key::new(
            "http://example.test/page",
            Some("application/json"),
            Some("en-US"),
            "economy",
        );
        assert_ne!(economy.digest(), other_accept.digest());
        assert_eq!(
            economy.digest(),
            Key::new(
                "http://example.test/page",
                Some("text/html"),
                Some("en-US"),
                "economy"
            )
            .digest()
        );
        assert_eq!(economy.digest().len(), 64);
    }
}
