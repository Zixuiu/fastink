//! Static extraction of operator-supplied transforms from an HTML body.
//!
//! This is pure data extraction: it does not execute JavaScript. The HTML is
//! passed to the operator's transform as a string; scripts inside the page are
//! never evaluated, and no browser or DOM is involved. Bounded QuickJS
//! evaluation keeps the transform sandboxed (16 MiB heap, ~100 ms wall clock).

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::Semaphore;

/// One sandboxed evaluation of an operator transform. The default backend is
/// QuickJS (`rquickjs`); the `engine-js-v8` feature swaps in V8 (`deno_core`)
/// so the two can be compared without touching the render pipeline. See
/// `rust/docs/engine-js-evaluation.md` for the measured trade-offs.
pub trait TransformSandbox: Send + Sync {
    fn run(&self, source: &str, html: &str) -> Option<Value>;
}

pub struct QuickJsSandbox;

impl TransformSandbox for QuickJsSandbox {
    fn run(&self, source: &str, html: &str) -> Option<Value> {
        evaluate(source, html.to_owned())
    }
}

#[cfg(feature = "engine-js-v8")]
pub use v8_backend::V8Sandbox;

#[cfg(feature = "engine-js-v8")]
mod v8_backend {
    use super::{valid_output, TransformSandbox};
    use deno_core::v8;
    use deno_core::{JsRuntime, RuntimeOptions};
    use serde_json::Value;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    pub struct V8Sandbox;

    fn global_to_string(runtime: &mut JsRuntime, value: v8::Global<v8::Value>) -> Option<String> {
        let context = runtime.main_context();
        let scope = &mut v8::HandleScope::new(runtime.v8_isolate());
        let context = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, context);
        let value = v8::Local::new(scope, value);
        value
            .to_string(scope)
            .map(|text| text.to_rust_string_lossy(scope))
    }

    impl TransformSandbox for V8Sandbox {
        fn run(&self, source: &str, html: &str) -> Option<Value> {
            let create_params =
                v8::CreateParams::default().heap_limits(2 * 1024 * 1024, 16 * 1024 * 1024);
            let mut runtime = JsRuntime::new(RuntimeOptions {
                create_params: Some(create_params),
                is_main: true,
                ..Default::default()
            });
            let handle = runtime.v8_isolate().thread_safe_handle();
            let done = Arc::new(AtomicBool::new(false));
            let flag = done.clone();
            let watchdog = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                if !flag.load(Ordering::SeqCst) {
                    handle.terminate_execution();
                }
            });
            let html_json = serde_json::to_string(html).ok()?;
            let program = format!("JSON.stringify(({source})({html_json}))");
            let result = runtime.execute_script("<transform>", program);
            done.store(true, Ordering::SeqCst);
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

fn default_sandbox() -> Arc<dyn TransformSandbox> {
    #[cfg(feature = "engine-js-v8")]
    {
        Arc::new(V8Sandbox)
    }
    #[cfg(not(feature = "engine-js-v8"))]
    {
        Arc::new(QuickJsSandbox)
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

pub fn valid_output(output: &Value) -> bool {
    output.as_object().is_some_and(|fields| fields.len() == 2)
        && output["snapshot"]
            .as_str()
            .is_some_and(|value| !value.trim().is_empty())
        && output["refs"].is_object()
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    #[test]
    fn operator_transform_reads_html_without_executing_it() {
        let source = "html => ({snapshot: html.includes('fixture') ? 'ready' : '', refs: {}})";
        let html = "<script>throw 'fixture'</script>";
        assert_eq!(evaluate(source, html.into()).unwrap()["snapshot"], "ready");
        assert!(evaluate("() => ({snapshot: '', refs: {}})", html.into()).is_none());
        assert!(evaluate("() => { while (true) {} }", html.into()).is_none());
        assert!(evaluate(
            "() => ({snapshot: 'x'.repeat(32 * 1024 ** 2), refs: {}})",
            html.into()
        )
        .is_none());
    }
}
