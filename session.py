"""One renderer session: fingerprint + proxy + cookie jar + bounded TTL.

The renderer keeps a single session per backend (``fast`` = Obscura,
``stealth`` = Camoufox). A session lives 30-45 minutes, then it is rebuilt as
a whole: a new identity, the next proxy and an empty cookie jar. A response
that is a challenge, a 403 or a captcha page marks the session burned, which
triggers the same full rebuild without switching backends.
"""

from contextlib import suppress
from dataclasses import dataclass, field
import os
import random
import time
from urllib.parse import unquote, urlsplit

import device_profile
import fingerprint


MODE_BACKENDS = {"fast": "obscura", "stealth": "camoufox"}
SESSION_TTL_MIN = 30 * 60
SESSION_TTL_MAX = 45 * 60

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
    mode: str
    backend: str
    identity: dict
    proxy: dict | None
    created_at: float
    expires_at: float
    ttl: float
    generation: int
    profile: dict | None = None
    rebuild_reason: str = "initial"
    cookies: list = field(default_factory=list)
    burned: str | None = None

    def expired(self, now=None):
        return (time.time() if now is None else now) >= self.expires_at

    def usable(self, now=None):
        return self.burned is None and not self.expired(now)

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

    def snapshot(self):
        return {
            "mode": self.mode,
            "backend": self.backend,
            "generation": self.generation,
            "rebuild_reason": self.rebuild_reason,
            "burned": self.burned,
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
    """Hold the single active session and rebuild it when it expires or burns."""

    def __init__(
        self,
        mode="fast",
        *,
        ttl=(SESSION_TTL_MIN, SESSION_TTL_MAX),
        proxies=None,
        os_name=None,
        profile=None,
        clock=time.time,
        random_source=None,
    ):
        if mode not in MODE_BACKENDS:
            raise ValueError(f"Unknown render mode {mode!r}; expected one of {sorted(MODE_BACKENDS)}")
        self.mode = mode
        self.backend = MODE_BACKENDS[mode]
        self.ttl = ttl
        self.os_name = os_name
        self.profile = dict(device_profile.validate_profile(profile)) if profile is not None else None
        self.clock = clock
        self.random = random_source or random.Random()
        self.proxies = ProxyRotator(proxies)
        self.session = None
        self.generation = 0
        self.rebuilds = 0

    def _ttl(self):
        low, high = self.ttl
        if high <= low:
            return float(low)
        return self.random.uniform(low, high)

    def build(self, reason="initial"):
        self.generation += 1
        now = self.clock()
        ttl = self._ttl()
        profile = self.profile if self.profile is not None else device_profile.generate_profile(os_name=self.os_name)
        self.session = Session(
            mode=self.mode,
            backend=self.backend,
            identity=fingerprint.generate_identity(profile=profile),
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
        session = self.session
        if session is None:
            return self.build("initial")
        if session.burned is not None:
            return self.build(f"burned:{session.burned}")
        if session.expired(self.clock()):
            return self.build("expired")
        return session

    def observe(self, status=None, headers=None, body=b""):
        """Feed a response back; the next ``current()`` rebuilds if it burned."""
        session = self.session
        if session is None:
            return None
        return session.observe(status, headers, body)

    def burn(self, reason):
        session = self.session
        if session is None:
            return False
        return session.burn(reason)

    def stats(self):
        session = self.session
        return {
            "mode": self.mode,
            "backend": self.backend,
            "generation": self.generation,
            "rebuilds": self.rebuilds,
            "session": session.snapshot() if session is not None else None,
        }
