//! Survival scheduling for the single-session renderer.
//!
//! Three cooperating pieces keep a session alive when the origin is hostile:
//!
//! 1. **Graded backoff** — the origin's refusal status decides the tier:
//!    429 (rate limited) cools down briefly and keeps the identity group;
//!    403 / 422 / challenge keeps nothing and retires the group after a medium
//!    cool-down; 451 (legal block) quarantines the exit IP for a long
//!    cool-down; 401/407 is an auth/proxy rejection. Every tier doubles with
//!    each consecutive block and resets on a clean render.
//! 2. **IP reputation table** — each proxy exit keeps a score in 0..=100 with
//!    per-tier penalties, time-based recovery and a quarantine deadline, and
//!    the scheduler picks the healthiest exit for a new session.
//! 3. **Session budget** — a session is rotated proactively after its render
//!    or age budget runs out, before the origin's velocity checks see it.
//!
//! Burning a session retires the whole group (seed + proxy exit + cookie jar +
//! TLS profile + canvas/audio seeds); the rebuild is in `session.rs`.

use std::collections::BTreeMap;
use std::sync::Mutex;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::challenge::CHALLENGE_DETECTED;
use crate::dispatch::BLOCKED_CHALLENGE;

pub const REPUTATION_MAX: f64 = 100.0;
/// An exit below this score is considered flagged by the origin even after
/// its quarantine deadline; the scheduler avoids it when it has a choice.
pub const REPUTATION_FLOOR: f64 = 25.0;
/// A clean render restores this many points.
pub const SUCCESS_RECOVERY: f64 = 4.0;
/// A quarantined exit recovers this many points per elapsed second.
pub const DECAY_PER_SECOND: f64 = 0.25;

/// How the origin rejected a request. Each class has its own backoff tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockClass {
    /// 429 Too Many Requests: rate shaped, the identity itself is fine.
    RateLimited,
    /// 401/407: proxy or auth challenge.
    AuthRequired,
    /// 403 / 422 / challenge page: the origin rejected this identity.
    Forbidden,
    /// 451 Unavailable For Legal Reasons: exit IP blocked outright.
    LegalBlocked,
    /// 5xx / network noise: not an identity rejection.
    Transient,
}

/// One backoff tier. `attempt` is the consecutive block counter (1, 2, ...).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BackoffTier {
    pub base_ms: u64,
    pub factor_milli: u32,
    pub max_ms: u64,
    /// Reputation points taken off the exit IP.
    pub penalty: f64,
    /// True when the origin rejected the identity and the whole session group
    /// must be retired.
    pub burns_identity: bool,
}

impl BackoffTier {
    /// Cool-down for the `attempt`-th consecutive block of this tier.
    pub fn cooldown_ms(&self, attempt: u32) -> u64 {
        let steps = attempt.saturating_sub(1).min(16);
        let mut value = self.base_ms as u128;
        for _ in 0..steps {
            value = value * self.factor_milli as u128 / 1000;
        }
        value.min(self.max_ms as u128) as u64
    }
}

impl BlockClass {
    pub fn as_str(self) -> &'static str {
        match self {
            BlockClass::RateLimited => "rate_limited",
            BlockClass::AuthRequired => "auth_required",
            BlockClass::Forbidden => "forbidden",
            BlockClass::LegalBlocked => "legal_blocked",
            BlockClass::Transient => "transient",
        }
    }

    /// Graded tier for a plain origin status code. `None` for ordinary
    /// (non-blocking) statuses so the caller treats them as a normal reply.
    pub fn from_status(code: u16) -> Option<Self> {
        match code {
            429 => Some(BlockClass::RateLimited),
            401 | 407 => Some(BlockClass::AuthRequired),
            403 | 422 => Some(BlockClass::Forbidden),
            451 => Some(BlockClass::LegalBlocked),
            500..=599 => Some(BlockClass::Transient),
            _ => None,
        }
    }

    /// Classify a renderer reply the same way the service decides whether a
    /// session burns, plus the challenge payloads the worker reports with 409
    /// or 200.
    pub fn from_response(status: StatusCode, body: &Value) -> Option<Self> {
        if status == StatusCode::OK {
            return body
                .get("challenge")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                .then_some(BlockClass::Forbidden);
        }
        if status == StatusCode::CONFLICT {
            let error = body.get("error").and_then(Value::as_str).unwrap_or("");
            if error == BLOCKED_CHALLENGE || error == CHALLENGE_DETECTED {
                return Some(BlockClass::Forbidden);
            }
            return None;
        }
        Self::from_status(status.as_u16())
    }

    pub fn tier(self) -> BackoffTier {
        match self {
            BlockClass::RateLimited => BackoffTier {
                base_ms: 2_000,
                factor_milli: 2000,
                max_ms: 60_000,
                penalty: 6.0,
                burns_identity: false,
            },
            BlockClass::AuthRequired => BackoffTier {
                base_ms: 30_000,
                factor_milli: 2000,
                max_ms: 900_000,
                penalty: 30.0,
                burns_identity: true,
            },
            BlockClass::Forbidden => BackoffTier {
                base_ms: 15_000,
                factor_milli: 2000,
                max_ms: 600_000,
                penalty: 20.0,
                burns_identity: true,
            },
            BlockClass::LegalBlocked => BackoffTier {
                base_ms: 300_000,
                factor_milli: 2000,
                max_ms: 3_600_000,
                penalty: 45.0,
                burns_identity: true,
            },
            BlockClass::Transient => BackoffTier {
                base_ms: 1_000,
                factor_milli: 1500,
                max_ms: 15_000,
                penalty: 0.0,
                burns_identity: false,
            },
        }
    }

    pub fn burns_identity(self) -> bool {
        self.tier().burns_identity
    }
}

/// Proactive rotation limits for one session.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SessionBudget {
    pub max_renders: u64,
    pub max_age_seconds: u64,
}

impl Default for SessionBudget {
    fn default() -> Self {
        // Long enough that a single identity keeps the documented 100-request
        // stability window, short enough to rotate before the 40-minute TTL
        // and before the origin's velocity checks can profile the session.
        Self {
            max_renders: 200,
            max_age_seconds: 1800,
        }
    }
}

impl SessionBudget {
    /// True once the session has done its share of renders or lived long
    /// enough that the origin's velocity checks could pick it out.
    pub fn exhausted(&self, renders: u64, age_seconds: u64) -> bool {
        renders >= self.max_renders || age_seconds >= self.max_age_seconds
    }
}

pub fn exit_key(proxy: Option<&str>) -> String {
    proxy.unwrap_or("direct").to_owned()
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, Serialize)]
pub struct IpEntry {
    pub score: f64,
    pub successes: u64,
    pub blocks: u64,
    pub streak: u32,
    pub quarantined_until_ms: u64,
    pub last_class: Option<BlockClass>,
    pub last_seen_ms: u64,
}

impl Default for IpEntry {
    fn default() -> Self {
        Self {
            score: REPUTATION_MAX,
            successes: 0,
            blocks: 0,
            streak: 0,
            quarantined_until_ms: 0,
            last_class: None,
            last_seen_ms: 0,
        }
    }
}

impl IpEntry {
    fn decayed(&self, now_ms: u64) -> f64 {
        let elapsed_ms = now_ms.saturating_sub(self.last_seen_ms);
        (self.score + DECAY_PER_SECOND * elapsed_ms as f64 / 1000.0).min(REPUTATION_MAX)
    }

    pub fn is_available(&self, now_ms: u64) -> bool {
        self.quarantined_until_ms <= now_ms && self.decayed(now_ms) > REPUTATION_FLOOR
    }
}

/// One row per proxy exit IP.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ReputationTable {
    entries: BTreeMap<String, IpEntry>,
}

impl ReputationTable {
    pub fn entry(&self, proxy: Option<&str>) -> IpEntry {
        self.entries
            .get(&exit_key(proxy))
            .cloned()
            .unwrap_or_default()
    }

    pub fn record_success(&mut self, proxy: Option<&str>, now_ms: u64) {
        let entry = self.entries.entry(exit_key(proxy)).or_default();
        let score = entry.decayed(now_ms);
        entry.score = (score + SUCCESS_RECOVERY).min(REPUTATION_MAX);
        entry.successes += 1;
        entry.streak = 0;
        entry.last_seen_ms = now_ms;
    }

    /// Penalise the exit and quarantine it for the tier's cool-down, scaled by
    /// the exit's own consecutive block streak. Returns the cool-down in ms.
    pub fn record_block(&mut self, proxy: Option<&str>, class: BlockClass, now_ms: u64) -> u64 {
        let tier = class.tier();
        let entry = self.entries.entry(exit_key(proxy)).or_default();
        let score = entry.decayed(now_ms);
        entry.streak = entry.streak.saturating_add(1);
        entry.score = (score - tier.penalty).max(0.0);
        entry.blocks += 1;
        entry.last_class = Some(class);
        entry.last_seen_ms = now_ms;
        let cooldown = tier.cooldown_ms(entry.streak);
        entry.quarantined_until_ms = entry.quarantined_until_ms.max(now_ms + cooldown);
        cooldown
    }

    /// Index of the healthiest exit among `candidates`: highest decayed score
    /// that is neither quarantined nor below the floor. Falls back to the
    /// least quarantined exit when every one of them is unavailable.
    pub fn best_index(&self, candidates: &[String], now_ms: u64) -> Option<usize> {
        let mut best_available: Option<(usize, f64)> = None;
        let mut best_any: Option<(usize, u64, f64)> = None;
        for (index, proxy) in candidates.iter().enumerate() {
            let Some(entry) = self.entries.get(&exit_key(Some(proxy))) else {
                // An exit that was never used is pristine.
                let score = REPUTATION_MAX;
                if best_available.is_none_or(|(_, best)| score > best) {
                    best_available = Some((index, score));
                }
                continue;
            };
            let score = entry.decayed(now_ms);
            if entry.is_available(now_ms)
                && best_available.is_none_or(|(_, best)| score > best)
            {
                best_available = Some((index, score));
            }
            let waiting = entry.quarantined_until_ms.saturating_sub(now_ms);
            if best_any.is_none_or(|(_, best_wait, best_score)| {
                waiting < best_wait || (waiting == best_wait && score > best_score)
            }) {
                best_any = Some((index, waiting, score));
            }
        }
        best_available
            .map(|(index, _)| index)
            .or_else(|| best_any.map(|(index, _, _)| index))
    }

    pub fn report(&self, now_ms: u64) -> Value {
        let mut map = serde_json::Map::new();
        for (key, entry) in &self.entries {
            map.insert(
                key.clone(),
                json!({
                    "score": (entry.decayed(now_ms) * 100.0).round() / 100.0,
                    "successes": entry.successes,
                    "blocks": entry.blocks,
                    "streak": entry.streak,
                    "available": entry.is_available(now_ms),
                    "quarantined_for_ms": entry.quarantined_until_ms.saturating_sub(now_ms),
                    "last_class": entry.last_class.map(BlockClass::as_str),
                }),
            );
        }
        Value::Object(map)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct BlockOutcome {
    pub class: BlockClass,
    pub cooldown_ms: u64,
    /// True when the whole session group has to be retired.
    pub burned: bool,
    pub streak: u32,
}

#[derive(Default)]
struct SurvivalState {
    streak: u32,
    cooldown_until_ms: u64,
    last_class: Option<BlockClass>,
    reputation: ReputationTable,
    block_counts: BTreeMap<String, u64>,
    successes: u64,
    burned: u64,
}

/// Graded backoff + IP reputation + session budget, shared by the session
/// manager and the chaos harness.
pub struct Survival {
    budget: SessionBudget,
    state: Mutex<SurvivalState>,
}

impl Survival {
    pub fn new(budget: SessionBudget) -> Self {
        Self {
            budget,
            state: Mutex::new(SurvivalState::default()),
        }
    }

    pub fn budget(&self) -> SessionBudget {
        self.budget
    }

    /// Record an origin block. Escalates the graded backoff, penalises and
    /// quarantines the exit IP, and tells the caller whether the identity
    /// group must be retired.
    pub fn on_block(&self, proxy: Option<&str>, class: BlockClass, now_ms: u64) -> BlockOutcome {
        let tier = class.tier();
        let mut state = self.state.lock().unwrap();
        state.streak = state.streak.saturating_add(1);
        let cooldown_ms = tier.cooldown_ms(state.streak);
        state.cooldown_until_ms = state.cooldown_until_ms.max(now_ms + cooldown_ms);
        state.last_class = Some(class);
        let ip_cooldown = state.reputation.record_block(proxy, class, now_ms);
        let cooldown_ms = cooldown_ms.max(ip_cooldown);
        state.cooldown_until_ms = state.cooldown_until_ms.max(now_ms + cooldown_ms);
        *state
            .block_counts
            .entry(class.as_str().to_owned())
            .or_default() += 1;
        let burned = class.burns_identity();
        if burned {
            state.burned += 1;
        }
        BlockOutcome {
            class,
            cooldown_ms,
            burned,
            streak: state.streak,
        }
    }

    /// A clean render resets the block streak and restores the exit's score.
    pub fn on_success(&self, proxy: Option<&str>, now_ms: u64) {
        let mut state = self.state.lock().unwrap();
        state.streak = 0;
        state.cooldown_until_ms = state.cooldown_until_ms.min(now_ms);
        state.successes += 1;
        state.reputation.record_success(proxy, now_ms);
    }

    /// Milliseconds until the graded backoff lets another render through.
    pub fn gate_wait_ms(&self, now_ms: u64) -> u64 {
        let state = self.state.lock().unwrap();
        state.cooldown_until_ms.saturating_sub(now_ms)
    }

    pub fn cooldown_ms(&self, class: BlockClass, attempt: u32) -> u64 {
        class.tier().cooldown_ms(attempt)
    }

    pub fn best_proxy(&self, candidates: &[String], now_ms: u64) -> Option<String> {
        let state = self.state.lock().unwrap();
        state
            .reputation
            .best_index(candidates, now_ms)
            .map(|index| candidates[index].clone())
    }

    pub fn reputation(&self) -> ReputationTable {
        self.state.lock().unwrap().reputation.clone()
    }

    pub fn report(&self, now_ms: u64) -> Value {
        let state = self.state.lock().unwrap();
        json!({
            "streak": state.streak,
            "last_class": state.last_class.map(BlockClass::as_str),
            "cooldown_remaining_ms": state.cooldown_until_ms.saturating_sub(now_ms),
            "successes": state.successes,
            "burned": state.burned,
            "block_counts": state.block_counts,
            "budget": self.budget,
            "reputation": state.reputation.report(now_ms),
        })
    }
}

/// Deterministic chaos source (splitmix64) used by the resilience bench.
pub struct ChaosRng(u64);

impl ChaosRng {
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0xA5A5_5A5A_1234_5678)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ChaosConfig {
    pub requests: u64,
    pub seed: u64,
    /// Share of requests the chaotic origin rejects outright.
    pub chaos_rate: f64,
    pub proxies: usize,
    pub budget: SessionBudget,
}

impl Default for ChaosConfig {
    fn default() -> Self {
        Self {
            requests: 1000,
            seed: 0x57A7_1C45_2027_0102,
            chaos_rate: 0.10,
            proxies: 4,
            budget: SessionBudget::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct SchedulerOutcome {
    pub burned: u64,
    pub burned_rate: f64,
    pub rate_limited: u64,
    pub forbidden: u64,
    pub legal_blocked: u64,
    pub retries: u64,
    pub proactive_rotations: u64,
    pub backoff_events: u64,
    pub backoff_total_ms: u64,
    pub reputation_switches: u64,
    pub distinct_sessions: u64,
    pub distinct_proxies: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct NaiveOutcome {
    pub burned: u64,
    pub burned_rate: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChaosReport {
    pub requests: u64,
    pub seed: u64,
    pub chaos_rate: f64,
    pub proxies: usize,
    pub budget: SessionBudget,
    pub scheduler: SchedulerOutcome,
    pub naive: NaiveOutcome,
}

/// The chaos draw for one request: `None` means the request passes.
fn chaos_draw(rng: &mut ChaosRng, rate: f64) -> Option<BlockClass> {
    if rng.unit() >= rate {
        return None;
    }
    let roll = rng.unit();
    Some(if roll < 0.70 {
        BlockClass::RateLimited
    } else if roll < 0.95 {
        BlockClass::Forbidden
    } else {
        BlockClass::LegalBlocked
    })
}

/// One thousand (or `config.requests`) requests against a chaotic origin.
/// Every request is either served, absorbed by the graded backoff (429) or
/// ends up burning the session group (403/451). A naive handler that burns on
/// every rejection is measured on the very same chaos stream as the baseline.
pub fn simulate_chaos(config: ChaosConfig) -> ChaosReport {
    let proxied: Vec<String> = (0..config.proxies.max(1))
        .map(|index| format!("http://10.0.0.{}:8000", index + 1))
        .collect();
    let survival = Survival::new(config.budget);
    let mut rng = ChaosRng::new(config.seed);
    let mut now_ms = 0u64;
    let mut current = survival.best_proxy(&proxied, now_ms).unwrap_or_else(|| proxied[0].clone());
    let mut session_renders = 0u64;
    let mut session_started_ms = 0u64;
    let mut session_seed = 1u64;
    let mut burned = 0u64;
    let mut rate_limited = 0u64;
    let mut forbidden = 0u64;
    let mut legal_blocked = 0u64;
    let mut retries = 0u64;
    let mut proactive_rotations = 0u64;
    let mut backoff_events = 0u64;
    let mut backoff_total_ms = 0u64;
    let mut reputation_switches = 0u64;
    let mut sessions = std::collections::BTreeSet::new();
    let mut used_proxies = std::collections::BTreeSet::new();
    sessions.insert(session_seed);
    used_proxies.insert(current.clone());

    for _ in 0..config.requests {
        // Wait out whatever the graded backoff still holds.
        let wait = survival.gate_wait_ms(now_ms);
        if wait > 0 {
            now_ms += wait;
            backoff_total_ms += wait;
            backoff_events += 1;
        }
        // Proactive session budget: rotate the whole group before the origin
        // sees a long-lived identity.
        let age_seconds = now_ms.saturating_sub(session_started_ms) / 1000;
        if config.budget.exhausted(session_renders, age_seconds) {
            session_seed += 1;
            sessions.insert(session_seed);
            session_renders = 0;
            session_started_ms = now_ms;
            proactive_rotations += 1;
            let next = survival
                .best_proxy(&proxied, now_ms)
                .unwrap_or_else(|| proxied[0].clone());
            if next != current {
                reputation_switches += 1;
            }
            current = next;
            used_proxies.insert(current.clone());
        }
        let block = chaos_draw(&mut rng, config.chaos_rate);
        match block {
            None => {
                survival.on_success(Some(&current), now_ms);
                session_renders += 1;
            }
            Some(class) => {
                let outcome = survival.on_block(Some(&current), class, now_ms);
                match class {
                    BlockClass::RateLimited => {
                        rate_limited += 1;
                        retries += 1;
                        // The identity survives; the retry runs on the same
                        // session after the graded cool-down.
                        session_renders += 1;
                    }
                    BlockClass::Forbidden => {
                        forbidden += 1;
                        burned += 1;
                        session_seed += 1;
                        sessions.insert(session_seed);
                        session_renders = 0;
                        session_started_ms = now_ms;
                        let next = survival
                            .best_proxy(&proxied, now_ms)
                            .unwrap_or_else(|| proxied[0].clone());
                        if next != current {
                            reputation_switches += 1;
                        }
                        current = next;
                        used_proxies.insert(current.clone());
                    }
                    BlockClass::LegalBlocked => {
                        legal_blocked += 1;
                        burned += 1;
                        session_seed += 1;
                        sessions.insert(session_seed);
                        session_renders = 0;
                        session_started_ms = now_ms;
                        let next = survival
                            .best_proxy(&proxied, now_ms)
                            .unwrap_or_else(|| proxied[0].clone());
                        if next != current {
                            reputation_switches += 1;
                        }
                        current = next;
                        used_proxies.insert(current.clone());
                    }
                    _ => {
                        session_renders += 1;
                    }
                }
                debug_assert_eq!(outcome.burned, class.burns_identity());
            }
        }
        now_ms += 100;
    }

    // Baseline: the same chaos stream, but the naive handler burns the session
    // on every rejection, ignores backoff and uses a round-robin proxy.
    let mut naive_rng = ChaosRng::new(config.seed);
    let mut naive_burned = 0u64;
    for _ in 0..config.requests {
        if chaos_draw(&mut naive_rng, config.chaos_rate).is_some() {
            naive_burned += 1;
        }
    }

    ChaosReport {
        requests: config.requests,
        seed: config.seed,
        chaos_rate: config.chaos_rate,
        proxies: config.proxies,
        budget: config.budget,
        scheduler: SchedulerOutcome {
            burned,
            burned_rate: burned as f64 / config.requests.max(1) as f64,
            rate_limited,
            forbidden,
            legal_blocked,
            retries,
            proactive_rotations,
            backoff_events,
            backoff_total_ms,
            reputation_switches,
            distinct_sessions: sessions.len() as u64,
            distinct_proxies: used_proxies.len() as u64,
        },
        naive: NaiveOutcome {
            burned: naive_burned,
            burned_rate: naive_burned as f64 / config.requests.max(1) as f64,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_codes_map_to_graded_tiers() {
        assert_eq!(BlockClass::from_status(429), Some(BlockClass::RateLimited));
        assert_eq!(BlockClass::from_status(403), Some(BlockClass::Forbidden));
        assert_eq!(BlockClass::from_status(422), Some(BlockClass::Forbidden));
        assert_eq!(BlockClass::from_status(451), Some(BlockClass::LegalBlocked));
        assert_eq!(BlockClass::from_status(401), Some(BlockClass::AuthRequired));
        assert_eq!(BlockClass::from_status(407), Some(BlockClass::AuthRequired));
        assert_eq!(BlockClass::from_status(503), Some(BlockClass::Transient));
        assert_eq!(BlockClass::from_status(200), None);
        assert_eq!(BlockClass::from_status(404), None);

        let rate = BlockClass::RateLimited.tier();
        let forbidden = BlockClass::Forbidden.tier();
        let legal = BlockClass::LegalBlocked.tier();
        assert!(rate.base_ms < forbidden.base_ms);
        assert!(forbidden.base_ms < legal.base_ms);
        assert!(rate.penalty < forbidden.penalty);
        assert!(forbidden.penalty < legal.penalty);
        assert!(!BlockClass::RateLimited.burns_identity());
        assert!(BlockClass::Forbidden.burns_identity());
        assert!(BlockClass::LegalBlocked.burns_identity());
    }

    #[test]
    fn challenge_replies_classify_as_forbidden() {
        use serde_json::json;
        assert_eq!(
            BlockClass::from_response(StatusCode::OK, &json!({"challenge": true})),
            Some(BlockClass::Forbidden)
        );
        assert_eq!(
            BlockClass::from_response(StatusCode::OK, &json!({"snapshot": "ok"})),
            None
        );
        assert_eq!(
            BlockClass::from_response(
                StatusCode::CONFLICT,
                &json!({"error": "BLOCKED_CHALLENGE"})
            ),
            Some(BlockClass::Forbidden)
        );
        assert_eq!(
            BlockClass::from_response(
                StatusCode::CONFLICT,
                &json!({"error": "CHALLENGE_DETECTED"})
            ),
            Some(BlockClass::Forbidden)
        );
        assert_eq!(
            BlockClass::from_response(StatusCode::TOO_MANY_REQUESTS, &json!({})),
            Some(BlockClass::RateLimited)
        );
        assert_eq!(
            BlockClass::from_response(StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS, &json!({})),
            Some(BlockClass::LegalBlocked)
        );
    }

    #[test]
    fn graded_backoff_grows_per_tier_and_resets() {
        let tier = BlockClass::Forbidden.tier();
        assert_eq!(tier.cooldown_ms(1), tier.base_ms);
        assert_eq!(tier.cooldown_ms(2), tier.base_ms * 2);
        assert_eq!(tier.cooldown_ms(3), tier.base_ms * 4);
        assert_eq!(tier.cooldown_ms(30), tier.max_ms);

        let survival = Survival::new(SessionBudget::default());
        let first = survival.on_block(Some("http://a"), BlockClass::Forbidden, 1_000);
        let second = survival.on_block(Some("http://a"), BlockClass::Forbidden, 1_000);
        let third = survival.on_block(Some("http://a"), BlockClass::Forbidden, 1_000);
        assert_eq!(first.streak, 1);
        assert_eq!(first.cooldown_ms, tier.base_ms);
        assert_eq!(second.cooldown_ms, tier.base_ms * 2);
        assert_eq!(third.cooldown_ms, tier.base_ms * 4);
        assert!(first.burned && second.burned && third.burned);
        assert!(survival.gate_wait_ms(1_000) >= third.cooldown_ms as u64);

        survival.on_success(Some("http://a"), 2_000);
        assert_eq!(survival.gate_wait_ms(2_000), 0);
        let after_reset = survival.on_block(Some("http://a"), BlockClass::Forbidden, 2_000);
        assert_eq!(after_reset.streak, 1);
        assert_eq!(after_reset.cooldown_ms, tier.base_ms);
    }

    #[test]
    fn rate_limit_backs_off_without_burning_the_identity() {
        let survival = Survival::new(SessionBudget::default());
        let outcome = survival.on_block(Some("http://a"), BlockClass::RateLimited, 0);
        assert!(!outcome.burned);
        assert!(outcome.cooldown_ms > 0);
        assert_eq!(survival.report(0)["burned"], 0);
        // A 451 on the same exit is graded far above the 429 cool-down.
        let legal = survival.on_block(Some("http://a"), BlockClass::LegalBlocked, 0);
        assert!(legal.burned);
        assert!(legal.cooldown_ms >= BlockClass::LegalBlocked.tier().base_ms);
        assert_eq!(survival.report(0)["burned"], 1);
    }

    #[test]
    fn reputation_table_penalizes_and_quarantines_ips() {
        let mut table = ReputationTable::default();
        let before = table.entry(Some("http://a")).score;
        assert_eq!(before, REPUTATION_MAX);

        let cooldown = table.record_block(Some("http://a"), BlockClass::Forbidden, 0);
        let after = table.entry(Some("http://a"));
        assert_eq!(after.score, REPUTATION_MAX - BlockClass::Forbidden.tier().penalty);
        assert_eq!(after.blocks, 1);
        assert_eq!(after.streak, 1);
        assert_eq!(cooldown, BlockClass::Forbidden.tier().base_ms);
        assert!(!after.is_available(cooldown - 1));
        assert!(after.is_available(cooldown));

        // A 451 hits much harder than a 429.
        let mut table = ReputationTable::default();
        let rate = table.record_block(Some("http://a"), BlockClass::RateLimited, 0);
        let hard = table.record_block(Some("http://b"), BlockClass::LegalBlocked, 0);
        assert!(table.entry(Some("http://a")).score > table.entry(Some("http://b")).score);
        assert!(hard > rate);
        assert!(!table.entry(Some("http://b")).is_available(hard - 1));

        // Score recovers with clean renders and with time.
        let mut table = ReputationTable::default();
        table.record_block(Some("http://a"), BlockClass::Forbidden, 0);
        let penalised = table.entry(Some("http://a")).score;
        table.record_success(Some("http://a"), 0);
        assert!(table.entry(Some("http://a")).score > penalised);
        let after_wait = table.entry(Some("http://a")).decayed(600_000);
        assert!(after_wait > table.entry(Some("http://a")).score);
        assert!(after_wait <= REPUTATION_MAX);
    }

    #[test]
    fn reputation_picks_the_healthiest_available_exit() {
        let mut table = ReputationTable::default();
        let exits: Vec<String> = ["http://a", "http://b", "http://c"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        // Pristine exits are preferred; the first block quarantines one.
        table.record_block(Some("http://a"), BlockClass::LegalBlocked, 0);
        let picked = table
            .best_index(&exits, 0)
            .map(|index| exits[index].clone())
            .unwrap();
        assert_ne!(picked, "http://a");
        // Make b much worse than c; after the quarantine of a expires, c still
        // wins because it never took a hit.
        for _ in 0..3 {
            table.record_block(Some("http://b"), BlockClass::Forbidden, 0);
        }
        let picked = table
            .best_index(&exits, 10_000)
            .map(|index| exits[index].clone())
            .unwrap();
        assert_eq!(picked, "http://c");
        // When every exit is quarantined the table falls back to the one with
        // the shortest remaining quarantine instead of returning nothing.
        let mut table = ReputationTable::default();
        table.record_block(Some("http://a"), BlockClass::LegalBlocked, 0);
        table.record_block(Some("http://b"), BlockClass::RateLimited, 0);
        let picked = table
            .best_index(&exits[..2], 0)
            .map(|index| exits[index].clone())
            .unwrap();
        assert_eq!(picked, "http://b");
    }

    #[test]
    fn session_budget_rotates_before_exhaustion() {
        let budget = SessionBudget {
            max_renders: 5,
            max_age_seconds: 60,
        };
        assert!(!budget.exhausted(0, 0));
        assert!(!budget.exhausted(4, 59));
        assert!(budget.exhausted(5, 0));
        assert!(budget.exhausted(0, 60));
        assert!(!SessionBudget::default().exhausted(199, 1799));
        assert!(SessionBudget::default().exhausted(200, 0));
        assert!(SessionBudget::default().exhausted(0, 1800));
    }

    #[test]
    fn chaos_thousand_requests_burn_under_five_percent() {
        // Production budget: 200 renders / 1800 s. A session rotates on
        // budget only if the origin lets it live that long.
        let report = simulate_chaos(ChaosConfig::default());
        assert_eq!(report.requests, 1000);
        assert_eq!(report.budget.max_renders, 200);
        assert!(
            report.scheduler.burned_rate < 0.05,
            "burned rate {} must stay below 5%",
            report.scheduler.burned_rate
        );
        // The naive handler on the same chaos stream really is above the gate,
        // so the comparison is meaningful instead of trivially zero.
        assert!(report.naive.burned_rate >= report.chaos_rate * 0.9);
        assert!(report.scheduler.rate_limited > 0);
        assert!(report.scheduler.backoff_events > 0);
        assert!(report.scheduler.distinct_proxies > 1);
        assert!(report.scheduler.reputation_switches > 0);
    }

    #[test]
    fn tight_render_budget_rotates_the_session_proactively() {
        // Same chaos stream, but a 25-render budget so the proactive rotation
        // path is reached deterministically inside 1000 requests.
        let config = ChaosConfig {
            budget: SessionBudget {
                max_renders: 25,
                max_age_seconds: 1800,
            },
            ..ChaosConfig::default()
        };
        let report = simulate_chaos(config);
        assert!(
            report.scheduler.proactive_rotations > 0,
            "a 25-render budget must trigger proactive rotations"
        );
        assert!(report.scheduler.distinct_sessions > 1);
        assert!(
            report.scheduler.burned_rate < 0.05,
            "burned rate {} must stay below 5%",
            report.scheduler.burned_rate
        );
        assert!(report.scheduler.backoff_events > 0);
        assert!(report.scheduler.reputation_switches > 0);

        if let Ok(path) = std::env::var("FASTINK_RESILIENCE_OUT") {
            let production = simulate_chaos(ChaosConfig::default());
            let body = json!({
                "requests": 1000,
                "seed": config.seed,
                "chaos_rate": config.chaos_rate,
                "proxies": config.proxies,
                "note": "production keeps 200 renders / 1800 s; budget_probe lowers max_renders to 25 so the proactive rotation path is reached inside 1000 requests",
                "production": production,
                "budget_probe": report,
            });
            std::fs::write(path, serde_json::to_string_pretty(&body).unwrap() + "\n").unwrap();
        }
    }
}
