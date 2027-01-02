//! Static extraction of operator-supplied transforms from an HTML body.
//!
//! This is pure data extraction: it does not execute JavaScript. The HTML is
//! passed to the operator's transform as a string; scripts inside the page are
//! never evaluated, and no browser or DOM is involved. Bounded V8 evaluation
//! keeps the transform sandboxed (16 MiB heap, ~100 ms wall clock).

use std::sync::Arc;

use serde_json::Value;
use tokio::sync::Semaphore;

/// One sandboxed evaluation of an operator transform. The default backend is
/// V8 (`deno_core`), the same JS engine as the browser runtime; the
/// `engine-js-quickjs` feature swaps in QuickJS (`rquickjs`) for comparison.
/// See `rust/docs/engine-js-evaluation.md` for the measured trade-offs.
pub trait TransformSandbox: Send + Sync {
    fn run(&self, source: &str, html: &str) -> Option<Value>;
}

#[cfg(feature = "engine-js-v8")]
pub use v8_backend::V8Sandbox;

#[cfg(feature = "engine-js-v8")]
mod v8_backend {
    use super::{TransformSandbox, valid_output};
    use deno_core::v8;
    use deno_core::{JsRuntime, RuntimeOptions};
    use serde_json::Value;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    pub struct V8Sandbox;

    fn global_to_string(runtime: &mut JsRuntime, value: v8::Global<v8::Value>) -> Option<String> {
        let context = runtime.main_context();
        let scope = &mut v8::HandleScope::new(runtime.v8_isolate());
        let context = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, context);
        let value = v8::Local::new(scope, value);
        value.to_string(scope).map(|text| text.to_rust_string_lossy(scope))
    }

    impl TransformSandbox for V8Sandbox {
        fn run(&self, source: &str, html: &str) -> Option<Value> {
            let html_json = serde_json::to_string(html).ok()?;
            let create_params = v8::CreateParams::default()
                .heap_limits(2 * 1024 * 1024, 16 * 1024 * 1024);
            let mut runtime = JsRuntime::new(RuntimeOptions {
                create_params: Some(create_params),
                is_main: true,
                ..Default::default()
            });
            let handle = runtime.v8_isolate().thread_safe_handle();
            let done = Arc::new(AtomicBool::new(false));
            let flag = done.clone();
            let (cancel, waiter) = mpsc::channel::<()>();
            let watchdog = std::thread::spawn(move || {
                if waiter.recv_timeout(Duration::from_millis(100)).is_err()
                    && !flag.load(Ordering::SeqCst)
                {
                    handle.terminate_execution();
                }
            });
            let program = format!("JSON.stringify(({source})({html_json}))");
            let result = runtime.execute_script("<transform>", program);
            done.store(true, Ordering::SeqCst);
            let _ = cancel.send(());
            let _ = watchdog.join();
            let json = global_to_string(&mut runtime, result.ok()?)?;
            if json.len() > 512 * 1024 {
                return None;
            }
            let output: Value = serde_json::from_str(&json).ok()?;
            valid_output(&output).then_some(output)
        }
    }
}

#[cfg(feature = "engine-js-quickjs")]
pub use quickjs_backend::QuickJsSandbox;

#[cfg(feature = "engine-js-quickjs")]
mod quickjs_backend {
    use super::{TransformSandbox, valid_output};
    use serde_json::Value;
    use std::time::{Duration, Instant};

    pub struct QuickJsSandbox;

    impl TransformSandbox for QuickJsSandbox {
        fn run(&self, source: &str, html: &str) -> Option<Value> {
            evaluate(source, html.to_owned())
        }
    }

    fn evaluate(source: &str, html: String) -> Option<Value> {
        use rquickjs::{Context, Runtime};
        let runtime = Runtime::new().ok()?;
        runtime.set_memory_limit(16 * 1024 * 1024);
        runtime.set_max_stack_size(256 * 1024);
        let deadline = Instant::now() + Duration::from_millis(100);
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
        let context = Context::full(&runtime).ok()?;
        context.with(|ctx| {
            ctx.globals().set("sourceHtml", html).ok()?;
            let json: String = ctx
                .eval(format!("JSON.stringify(({source})(sourceHtml))"))
                .ok()?;
            if json.len() > 512 * 1024 {
                return None;
            }
            let output = serde_json::from_str(&json).ok()?;
            valid_output(&output).then_some(output)
        })
    }
}

fn default_sandbox() -> Arc<dyn TransformSandbox> {
    #[cfg(feature = "engine-js-v8")]
    {
        Arc::new(V8Sandbox)
    }
    #[cfg(all(not(feature = "engine-js-v8"), feature = "engine-js-quickjs"))]
    {
        Arc::new(QuickJsSandbox)
    }
    #[cfg(all(not(feature = "engine-js-v8"), not(feature = "engine-js-quickjs")))]
    {
        compile_error!(
            "fastink-engine needs a transform JS engine: enable the default engine-js-v8 feature or engine-js-quickjs"
        );
    }
}

/// Name of the sandbox that `StaticExtractor::new()` uses.
pub fn default_engine() -> &'static str {
    #[cfg(feature = "engine-js-v8")]
    {
        "v8"
    }
    #[cfg(all(not(feature = "engine-js-v8"), feature = "engine-js-quickjs"))]
    {
        "quickjs"
    }
}

pub struct StaticExtractor {
    slots: Arc<Semaphore>,
    sandbox: Arc<dyn TransformSandbox>,
}

impl StaticExtractor {
    pub fn new() -> Self {
        Self::with_sandbox(default_sandbox())
    }

    pub fn with_sandbox(sandbox: Arc<dyn TransformSandbox>) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(2)),
            sandbox,
        }
    }

    pub async fn extract_static(&self, source: &str, body: &[u8]) -> Option<Value> {
        let permit = self.slots.clone().acquire_owned().await.ok()?;
        let html = std::str::from_utf8(body).ok()?.to_owned();
        let source = source.to_owned();
        let sandbox = self.sandbox.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            sandbox.run(&source, &html)
        })
        .await
        .ok()
        .flatten()
    }
}

pub fn valid_output(output: &Value) -> bool {
    output.as_object().is_some_and(|fields| fields.len() == 2)
        && output["snapshot"]
            .as_str()
            .is_some_and(|value| !value.trim().is_empty())
        && output["refs"].is_object()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn sandbox() -> Arc<dyn TransformSandbox> {
        default_sandbox()
    }

    #[test]
    fn default_engine_is_v8() {
        #[cfg(feature = "engine-js-v8")]
        assert_eq!(default_engine(), "v8");
        #[cfg(all(not(feature = "engine-js-v8"), feature = "engine-js-quickjs"))]
        assert_eq!(default_engine(), "quickjs");
    }

    #[test]
    fn operator_transform_reads_html_without_executing_it() {
        let sandbox = sandbox();
        let source = "html => ({snapshot: html.includes('fixture') ? 'ready' : '', refs: {}})";
        let html = "<script>throw 'fixture'</script>";
        assert_eq!(sandbox.run(source, html).unwrap()["snapshot"], "ready");
        assert!(sandbox
            .run("() => ({snapshot: '', refs: {}})", html)
            .is_none());
        assert!(sandbox
            .run("() => ({snapshot: '   ', refs: {}})", html)
            .is_none());
    }

    #[test]
    fn invalid_output_shape_is_rejected() {
        let sandbox = sandbox();
        let html = "<html>fixture</html>";
        assert!(sandbox
            .run("() => ({snapshot: 'ok', refs: []})", html)
            .is_none());
        assert!(sandbox
            .run("() => ({snapshot: 'ok', refs: {}, extra: 1})", html)
            .is_none());
        assert!(sandbox
            .run("() => ({snapshot: 'ok'})", html)
            .is_none());
    }

    #[test]
    fn broken_transform_returns_none() {
        let sandbox = sandbox();
        let html = "<html>fixture</html>";
        assert!(sandbox
            .run("() => { throw new Error('boom'); }", html)
            .is_none());
        assert!(sandbox.run("this is not javascript", html).is_none());
        assert!(sandbox
            .run("() => ({snapshot: 'ok', refs: {}})", html)
            .is_some());
    }

    #[test]
    fn transform_receives_html_verbatim() {
        let sandbox = sandbox();
        let html = "</script><script>alert(1)</script> \"quoted\" \\ 中文\nline";
        let out = sandbox
            .run("html => ({snapshot: html, refs: {}})", html)
            .unwrap();
        assert_eq!(out["snapshot"], html);
    }

    #[test]
    fn runaway_transform_is_terminated() {
        let sandbox = sandbox();
        let start = Instant::now();
        assert!(sandbox
            .run("() => { while (true) {} }", "<html>fixture</html>")
            .is_none());
        let elapsed = start.elapsed();
        assert!(
            elapsed < Duration::from_secs(5),
            "watchdog took {elapsed:?}"
        );
        assert_eq!(
            sandbox
                .run("html => ({snapshot: html, refs: {}})", "<html>ok</html>")
                .unwrap()["snapshot"],
            "<html>ok</html>"
        );
    }

    #[test]
    fn oversized_output_is_rejected() {
        let sandbox = sandbox();
        assert!(sandbox
            .run(
                "() => ({snapshot: 'x'.repeat(600 * 1024), refs: {}})",
                "<html>fixture</html>"
            )
            .is_none());
    }
}
