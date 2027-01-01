//! Static extraction of operator-supplied transforms from an HTML body.
//!
//! This is pure data extraction: it does not execute JavaScript. The HTML is
//! passed to the operator's transform as a string; scripts inside the page are
//! never evaluated, and no browser or DOM is involved. Bounded QuickJS
//! evaluation keeps the transform sandboxed (16 MiB heap, ~100 ms wall clock).

use std::sync::Arc;
use std::time::{Duration, Instant};

use rquickjs::{Context, Runtime};
use serde_json::Value;
use tokio::sync::Semaphore;

pub struct StaticExtractor {
    slots: Arc<Semaphore>,
}

impl StaticExtractor {
    pub fn new() -> Self {
        Self {
            slots: Arc::new(Semaphore::new(2)),
        }
    }

    pub async fn extract_static(&self, source: &str, body: &[u8]) -> Option<Value> {
        let permit = self.slots.clone().acquire_owned().await.ok()?;
        let html = std::str::from_utf8(body).ok()?.to_owned();
        let source = source.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            evaluate(&source, html)
        })
        .await
        .ok()
        .flatten()
    }
}

fn evaluate(source: &str, html: String) -> Option<Value> {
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
