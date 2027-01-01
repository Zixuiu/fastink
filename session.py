"""One renderer session: device profile + identity + proxy + cookie jar + bounded TTL.

A session belongs to exactly one policy: ``economy`` runs the
``obscura_forged`` backend and ``stealth`` runs the ``camoufox`` backend. A
session lives 40 minutes by default, then it is rebuilt as a whole: a new
device profile and identity, the next proxy and an empty cookie jar, with the
same backend. A challenge, a 403 or a captcha burns the session and triggers
the same full rebuild. After three consecutive burned sessions the manager
refuses to serve and raises BlockedChallenge (BLOCKED_CHALLENGE) so the caller
can pick another policy; the engine itself never switches backends.
"""

from dataclasses import dataclass, field
from hashlib import sha256
import json
import os
import random
import time
from urllib.parse import unquote, urlsplit
import uuid

import device_profile
import fingerprint


POLICY_BACKENDS = {"economy": "obscura_forged", "stealth": "camoufox"}
SESSION_TTL_SECONDS = 40 * 60
MAX_CONSECUTIVE_BURNS = 3
BLOCKED_CHALLENGE = "BLOCKED_CHALLENGE"

BURN_STATUSES = frozenset({403})
CHALLENGE_MARKERS = (
    b"just a moment",
    b"cf-browser-verification",
    b"checking your browser",
    b"verify you are human",
    b"verifying you are human",
    b"attention required",
    b"enable javascript and cookies to continue",
    b"challenge-platform",
    b"cf-challenge",
    b"cf-turnstile",
    b"g-recaptcha",
    b"h-captcha",
    b"captcha",
)


class BlockedChallenge(RuntimeError):
    """Three consecutive burned sessions: the caller must switch policy."""

    code = BLOCKED_CHALLENGE


def is_challenge(headers=None, body=b""):
    """True when headers or an HTML body look like a bot challenge."""
    if headers:
        for key, value in headers.items():
            if key.lower() == "cf-mitigated" and "challenge" in str(value).lower():
                return True
    if not body:
        return False
    lower = body.lower() if isinstance(body, (bytes, bytearray)) else str(body).lower().encode()
    return any(marker in lower for marker in CHALLENGE_MARKERS)


def burned_reason(status=None, headers=None, body=b""):
    """Return why this response burns the session, or None when it is fine."""
    if status in BURN_STATUSES:
        return f"status {status}"
    if is_challenge(headers, body):
        return "challenge"
    return None


def parse_proxy(entry):
    """Turn ``http://user:pass@host:port`` into a Playwright proxy dict."""
    if not entry:
        return None
    if isinstance(entry, dict):
        return entry
    parts = urlsplit(entry if "://" in entry else f"http://{entry}")
    if not parts.hostname:
        raise ValueError(f"Invalid proxy entry {entry!r}")
    server = f"{parts.scheme or 'http'}://{parts.hostname}"
    if parts.port:
        server += f":{parts.port}"
    config = {"server": server}
    if parts.username:
        config["username"] = unquote(parts.username)
    if parts.password:
        config["password"] = unquote(parts.password)
    return config


def proxies_from_env():
    raw = os.environ.get("FASTINK_SESSION_PROXIES") or os.environ.get("FASTINK_PROXY") or ""
    entries = [entry.strip() for entry in raw.split(",") if entry.strip()]
    return entries or [None]


def identity_hash(identity):
    """Stable digest of one complete device identity."""
    canonical = json.dumps(identity, sort_keys=True, ensure_ascii=True, separators=(",", ":"))
    return sha256(canonical.encode("utf-8")).hexdigest()


def warmup_urls(url):
    """Homepage and about page of the target site, used to warm a new session."""
    parts = urlsplit(url)
    if not parts.scheme or not parts.netloc:
        return []
    origin = f"{parts.scheme}://{parts.netloc}"
    return [f"{origin}/", f"{origin}/about"]


class ProxyRotator:
    """Rotate through the configured proxies, one per session build."""

    def __init__(self, entries=None):
        self.entries = list(entries) if entries else proxies_from_env()
        self.index = -1

    def next(self):
        if len(self.entries) > 1:
            self.index = (self.index + 1) % len(self.entries)
        elif self.index < 0:
            self.index = 0
        return parse_proxy(self.entries[self.index])


@dataclass
class Session:
    policy: str
    backend: str
    session_id: str
    identity: dict
    identity_hash: str
    proxy: dict | None
    created_at: float
    expires_at: float
    ttl: float
    generation: int
    profile: dict | None = None
    rebuild_reason: str = "initial"
    cookies: list = field(default_factory=list)
    burned: str | None = None
    warmed: bool = False

    def expired(self, now=None):
        return (time.time() if now is None else now) >= self.expires_at

    def usable(self, now=None):
        return self.burned is None and not self.expired(now)

    @property
    def needs_warmup(self):
        return not self.warmed

    def mark_warmed(self):
        self.warmed = True

    def burn(self, reason):
        if self.burned is None:
            self.burned = reason
            return True
        return False

    def observe(self, status=None, headers=None, body=b""):
        reason = burned_reason(status, headers, body)
        if reason is not None:
            self.burn(reason)
        return reason

    def cookie_header(self):
        return "; ".join(
            f"{cookie['name']}={cookie['value']}" for cookie in self.cookies if "name" in cookie
        )

    def result_fields(self, *, challenge_detected=False, extra=None):
        """The response fields every render must carry."""
        payload = {
            "backend_used": self.backend,
            "session_id": self.session_id,
            "identity_hash": self.identity_hash,
            "challenge_detected": bool(challenge_detected),
        }
        if extra:
            payload.update(extra)
        return payload

    def snapshot(self):
        return {
            "policy": self.policy,
            "backend": self.backend,
            "session_id": self.session_id,
            "identity_hash": self.identity_hash,
            "generation": self.generation,
            "rebuild_reason": self.rebuild_reason,
            "burned": self.burned,
            "warmed": self.warmed,
            "ttl_seconds": round(self.ttl, 1),
            "expires_at": self.expires_at,
            "proxy": bool(self.proxy),
            "cookies": len(self.cookies),
            "os": self.identity.get("os"),
            "chrome_major": self.identity.get("chrome_major"),
            "timezone": self.identity.get("timezone"),
            "locale": self.identity.get("locale"),
            "hardware_concurrency": self.identity.get("hardware_concurrency"),
            "device_memory": self.identity.get("device_memory"),
            "screen": self.identity.get("screen"),
            "webgl_renderer": self.identity.get("webgl", {}).get("renderer"),
        }


class SessionManager:
    """Hold the single active session for one policy and rebuild it on burn or expiry."""

    def __init__(
        self,
        policy="economy",
        *,
        ttl=SESSION_TTL_SECONDS,
        proxies=None,
        os_name=None,
        profile=None,
        webgl="disabled",
        clock=time.time,
        random_source=None,
    ):
        if policy not in POLICY_BACKENDS:
            raise ValueError(f"Unknown policy {policy!r}; expected one of {sorted(POLICY_BACKENDS)}")
        self.policy = policy
        self.backend = POLICY_BACKENDS[policy]
        self.ttl = ttl
        self.os_name = os_name
        if webgl not in device_profile.WEBGL_MODES:
            raise ValueError(f"Unknown webgl mode {webgl!r}; expected one of {list(device_profile.WEBGL_MODES)}")
        self.webgl = webgl
        self.profile = dict(device_profile.validate_profile(profile)) if profile is not None else None
        self.clock = clock
        self.random = random_source or random.Random()
        self.proxies = ProxyRotator(proxies)
        self.session = None
        self.generation = 0
        self.rebuilds = 0
        self.consecutive_burns = 0

    def _ttl(self):
        if isinstance(self.ttl, (tuple, list)):
            low, high = self.ttl
            if high <= low:
                return float(low)
            return self.random.uniform(low, high)
        return float(self.ttl)

    def build(self, reason="initial"):
        self.generation += 1
        now = self.clock()
        ttl = self._ttl()
        profile = self.profile if self.profile is not None else device_profile.generate_profile(
            os_name=self.os_name, webgl=self.webgl
        )
        identity = fingerprint.generate_identity(profile=profile)
        self.session = Session(
            policy=self.policy,
            backend=self.backend,
            session_id=uuid.uuid4().hex[:16],
            identity=identity,
            identity_hash=identity_hash(identity),
            proxy=self.proxies.next(),
            created_at=now,
            expires_at=now + ttl,
            ttl=ttl,
            generation=self.generation,
            profile=profile,
            rebuild_reason=reason,
        )
        if reason != "initial":
            self.rebuilds += 1
        return self.session

    def current(self):
        if self.consecutive_burns >= MAX_CONSECUTIVE_BURNS:
            raise BlockedChallenge(
                f"{BLOCKED_CHALLENGE}: {self.backend} burned {self.consecutive_burns} sessions in a row"
            )
        session = self.session
        if session is None:
            return self.build("initial")
        if session.burned is not None:
            return self.build(f"burned:{session.burned}")
        if session.expired(self.clock()):
            return self.build("expired")
        return session

    def observe(self, status=None, headers=None, body=b""):
        """Feed a response back; a burn counts toward the block and rebuilds.

        Returns the burn reason, or None for a clean response (which resets the
        consecutive-burn counter).
        """
        session = self.session
        if session is None:
            return None
        reason = session.observe(status, headers, body)
        if reason is None:
            self.consecutive_burns = 0
            return None
        if session.burned == reason:
            self.consecutive_burns += 1
        return reason

    def burn(self, reason):
        session = self.session
        if session is None:
            return False
        burned = session.burn(reason)
        if burned:
            self.consecutive_burns += 1
        return burned

    @property
    def blocked(self):
        return self.consecutive_burns >= MAX_CONSECUTIVE_BURNS

    def mark_warmed(self):
        session = self.session
        if session is not None:
            session.mark_warmed()
            return True
        return False

    def needs_warmup(self):
        session = self.session
        return session is not None and session.needs_warmup

    def stats(self):
        session = self.session
        return {
            "policy": self.policy,
            "backend": self.backend,
            "generation": self.generation,
            "rebuilds": self.rebuilds,
            "consecutive_burns": self.consecutive_burns,
            "blocked": self.blocked,
            "session": session.snapshot() if session is not None else None,
        }
