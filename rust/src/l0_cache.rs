use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::l1_http::Validators;

const CAPACITY: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub url: String,
    pub accept: String,
    pub accept_language: String,
    pub egress_ip: String,
}

impl Key {
    pub fn new(url: impl Into<String>, accept: Option<&str>, accept_language: Option<&str>) -> Self {
        Self {
            url: url.into(),
            accept: accept.unwrap_or("*/*").to_owned(),
            accept_language: accept_language.unwrap_or("").to_owned(),
            egress_ip: egress_ip(),
        }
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
}

pub struct Cache {
    inner: Mutex<Inner>,
    ttl: Duration,
}

#[derive(Clone)]
pub struct Entry {
    pub output: Value,
    pub validators: Validators,
    saved: Instant,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            inner: Mutex::new(Inner {
                entries: HashMap::new(),
                order: VecDeque::new(),
            }),
            ttl,
        }
    }

    pub async fn fresh(&self, key: &Key) -> Option<Value> {
        let mut inner = self.inner.lock().await;
        if !inner
            .entries
            .get(key)
            .is_some_and(|entry| entry.saved.elapsed() < self.ttl)
        {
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
        let mut inner = self.inner.lock().await;
        inner.entries.insert(key.clone(), entry);
        touch(&mut inner, &key);
        while inner.entries.len() > CAPACITY {
            let Some(oldest) = inner.order.pop_front() else {
                break;
            };
            inner.entries.remove(&oldest);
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
}

impl Entry {
    pub fn new(output: Value, validators: Validators) -> Self {
        Self {
            output,
            validators,
            saved: Instant::now(),
        }
    }
}

fn touch(inner: &mut Inner, key: &Key) {
    if let Some(position) = inner.order.iter().position(|item| item == key) {
        inner.order.remove(position);
    }
    inner.order.push_back(key.clone());
}

fn inner_remove(inner: &mut Inner, key: &Key) {
    inner.entries.remove(key);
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
