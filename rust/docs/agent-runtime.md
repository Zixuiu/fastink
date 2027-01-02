# Rust Agent Runtime

`rust/src/agent/` is a pure-Rust tool-calling agent loop for browser automation.
It speaks HTTP to a model provider, calls page tools through a trait boundary,
verifies every action, retries/replans on failure, and can suspend on a
human takeover hook. No Python, Node, Playwright, or child-process script is
involved.

## Modules

| File | Responsibility |
| --- | --- |
| `config.rs` | `AgentConfig` / `ProviderConfig`, env-or-file secret resolution, redaction |
| `provider.rs` | `ChatProvider` trait + OpenAI-compatible `/chat/completions` and Claude-style `/v1/messages` clients |
| `browser.rs` | `BrowserPort` trait + `PageState`, `Locator`, `WaitCondition`, `Screenshot` |
| `tools.rs` | Model-facing tool schemas and argument parsing |
| `planner.rs` | Planner prompt + `Plan` parsing, `Verifier` trait + default post-action verifier |
| `recovery.rs` | Error classification (`Retry` / `AlternateLocator` / `Replan` / `Escalate`) and backoff |
| `takeover.rs` | `TakeoverBroker` (pending request ids, `resolve`) + `TakeoverHook` notification |
| `runtime.rs` | The loop: plan → tool call → action → verify → replan, and outcomes |

## Tools exposed to the model

Page tools (all go through `BrowserPort`):

| Tool | Arguments | Purpose |
| --- | --- | --- |
| `browser_open_url` | `url` (http/https only) | Navigate and return page state |
| `browser_observe` | – | Read url / title / ready / text / refs |
| `browser_locate` | `ref` / `selector` / `text` / `role`+`name` | Locate an element |
| `browser_click` | same locator args | Click an element |
| `browser_type` | locator args + `text` | Type into an input |
| `browser_submit` | locator args | Submit the enclosing form |
| `browser_scroll` | `delta_px` | Scroll vertically |
| `browser_screenshot` | – | Capture viewport screenshot |
| `browser_wait` | `text` / `selector` / `url_contains` + `timeout_ms` | Wait for a condition |

Control tools handled by the runtime: `finish_task(summary)` (only accepted
when the plan's success criteria hold on the current page) and
`escalate_to_human(reason)` (suspends on the takeover broker).

Locator arguments can carry several strategies at once (`selector` + `text`);
on `NotFound` the executor tries the next strategy (ref → CSS → text → role)
instead of failing the step. `NotInteractable` falls through the same way,
`Timeout`/`Navigation`/`Backend` retry with capped exponential backoff, and
`Unsupported` triggers a replan.

## Configuration

Provider endpoints, model and secret references are external configuration;
no key appears in source or the repository.

```json
{
  "provider": {
    "kind": "openai_compatible",
    "base_url": "https://api.example.com/v1",
    "model": "your-model",
    "api_key_env": "FASTINK_MODEL_API_KEY"
  },
  "max_steps": 24,
  "max_replans": 4,
  "tool_attempts": 3,
  "takeover_timeout_seconds": 300,
  "request_timeout_seconds": 90,
  "temperature": 0.2,
  "max_tokens": 1024
}
```

- `kind`: `openai_compatible` (or alias `openai`) / `anthropic` (or `claude`).
  OpenAI posts to `{base_url}/chat/completions`; Anthropic posts to
  `{base_url}/v1/messages` (a base URL with or without the `/v1` suffix works) with
  `x-api-key` and `anthropic-version` (default `2023-06-01`).
- `api_key_env` names an environment variable; `api_key_file` points at a
  secret file. An inline `api_key` field is rejected by config validation, and
  base URLs with embedded credentials are rejected. The resolved `ApiKey`
  prints as `ApiKey(<redacted>)` and has no `Display`.
- `system_prompt` optionally overrides the executor system prompt.

## Loop and verification

1. **Plan**: one planner model call (tools disabled) returns a JSON object
   `{goal, steps, success:{url_contains,text_contains}}`; unparseable output
   falls back to a single-step plan with the task as goal.
2. **Act**: the executor model chooses tool calls; the runtime executes them.
3. **Verify**: mutating actions auto-observe the page and the `Verifier`
   checks that the action succeeded and the page is ready; `browser_observe`
   must return visible text. A failed verification or failed action consumes a
   replan budget and is reported back to the model with a "Replan" prompt.
4. **Recover**: locator fallback, retry-with-backoff, then replan; when the
   replan budget is exhausted on a browser failure, the runtime opens a human
   takeover request.
5. **Terminate**: `Completed` (criteria verified), `NeedsHuman` (pending or
   taken over), `Blocked` (criteria never met / step budget / human rejected),
   `Failed` (provider failure).

## Human takeover

`TakeoverBroker::register` returns a request id and receiver;
`TakeoverBroker::resolve(id, decision)` accepts `Approve{note}`,
`Reject{reason}`, or `TakeOver`. The runtime hands the request to an optional
`TakeoverHook` (for a UI or operator queue) and suspends until a decision or
the timeout elapses; a timed-out request stays pending with its id and is
reported in `AgentOutcome::NeedsHuman`.

## Browser decoupling

`BrowserPort` is the only browser seam. The runtime and tools never touch the
worker, CDP, or engine internals, so the browser core supplies the concrete
adapter and tests plug in an in-memory mock.

## Dependencies

No new crates were added: `reqwest` (HTTP), `serde`/`serde_json` (wire
formats), `tokio` (async runtime, channels, timers), and `axum` (mock HTTP
server in tests) are already in `rust/Cargo.toml`. All are native Rust with
permissive licenses (MIT/Apache-2.0), with no external runtime.

## Tests

`cargo test --offline --bin fastink-engine agent::` runs a local mock
OpenAI-compatible HTTP server plus an in-memory `MockBrowser` through the
full plan → tool → verify → recovery loop, an Anthropic-format provider test,
takeover approve/timeout tests, replan/blocked tests, config/secret
validation, and tool catalog parsing.
