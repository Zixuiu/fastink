use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::Mutex;

use crate::l1_http::Validators;

// The local replay only permits a single immutable public sample in L0.
// This lock coalesces concurrent validation without delaying other fixtures.
pub struct Cache {
    pub slot: Mutex<Option<Entry>>,
    ttl: Duration,
}

pub struct Entry {
    pub output: Value,
    pub validators: Validators,
    saved: Instant,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            slot: Mutex::new(None),
            ttl,
        }
    }

    pub fn fresh(&self, entry: &Entry) -> bool {
        entry.saved.elapsed() < self.ttl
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

    pub fn revalidate(&mut self, validators: Validators) {
        self.saved = Instant::now();
        self.validators.etag = validators.etag.or_else(|| self.validators.etag.take());
        self.validators.last_modified = validators
            .last_modified
            .or_else(|| self.validators.last_modified.take());
    }
}
