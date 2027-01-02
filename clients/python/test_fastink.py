"""Smoke test for the FastInk Python bindings against a running fastink-engine.

    PYTHONPATH=clients/python python3 clients/python/test_fastink.py
"""

import os
import sys
import time

from fastink import FastInk, FastInkError

ENDPOINT = os.environ.get("FASTINK_ENDPOINT", "http://127.0.0.1:8793")
URL = os.environ.get("FASTINK_TEST_URL", "https://example.com")


def main() -> int:
    client = (
        FastInk.builder()
        .policy(os.environ.get("FASTINK_POLICY", "economy"))
        .seed(42)
        .endpoint(ENDPOINT)
        .timeout(120.0)
        .build()
    )
    assert client.endpoint == ENDPOINT
    assert client.seed == 42
    assert client.policy in ("economy", "stealth")

    started = time.perf_counter()
    page = client.render(URL)
    elapsed = time.perf_counter() - started
    markdown = page.markdown()
    print(f"render {URL} in {elapsed:.2f}s: {len(markdown)} chars of markdown")
    print("-" * 60)
    print(markdown[:400])
    print("-" * 60)
    print("metadata:", {k: v for k, v in page.to_dict().items() if k not in ("markdown", "snapshot")})

    assert markdown.strip(), "markdown is empty"
    assert page.backend_used == "fastink-engine", page.backend_used
    assert len(page.identity_hash or "") == 64, page.identity_hash
    assert page.challenge_detected is False

    second = client.render(URL)
    assert second.markdown() == markdown, "cached render must return the same markdown"
    print(f"cached render: {len(second.markdown())} chars (identical)")

    try:
        FastInk.builder().policy("chromium")
    except FastInkError as error:
        print("policy validation:", error)
    else:
        raise AssertionError("unknown policy must be rejected")

    try:
        FastInk.builder().endpoint("http://127.0.0.1:9").timeout(2.0).build().render(URL)
    except FastInkError as error:
        print("unreachable service:", error)
    else:
        raise AssertionError("unreachable service must raise FastInkError")

    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
