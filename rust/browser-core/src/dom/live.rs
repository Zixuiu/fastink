//! Locator backed by a live page's JavaScript runtime.

#![allow(async_fn_in_trait)]

use serde_json::Value;

use crate::dom::script;
use crate::error::DomError;
use crate::traits::ElementLocator;
use crate::types::{DomElement, LocatorQuery};

/// Evaluates a script in the page and returns its JSON value. The engine
/// worker implements this on top of `Runtime.evaluate`; tests can substitute
/// a canned evaluator.
pub trait JsEvaluator: Send + Sync {
    async fn evaluate(&self, expression: &str) -> Result<Value, DomError>;
}

impl<E: JsEvaluator> JsEvaluator for &E {
    async fn evaluate(&self, expression: &str) -> Result<Value, DomError> {
        (**self).evaluate(expression).await
    }
}

/// `ElementLocator` for a rendered page.
pub struct LiveDom<E> {
    evaluator: E,
}

impl<E> LiveDom<E> {
    pub fn new(evaluator: E) -> Self {
        Self { evaluator }
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }
}

impl<E: JsEvaluator> ElementLocator for LiveDom<E> {
    async fn locate(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError> {
        let expression = script::query_script(query)?;
        let value = self.evaluator.evaluate(&expression).await?;
        parse_elements(value)
    }
}

/// Decode the array of element descriptors a locator script returns.
pub fn parse_elements(value: Value) -> Result<Vec<DomElement>, DomError> {
    match value {
        Value::Null => Ok(Vec::new()),
        Value::Array(entries) => {
            let mut elements = Vec::with_capacity(entries.len());
            for entry in entries {
                if entry.is_null() {
                    continue;
                }
                elements.push(
                    serde_json::from_value::<DomElement>(entry)
                        .map_err(|error| DomError::Backend(format!("bad element: {error}")))?,
                );
            }
            Ok(elements)
        }
        other => Err(DomError::Backend(format!(
            "expected an array of elements, got {}",
            other
        ))),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde_json::json;

    use super::*;
    use crate::types::Rect;

    struct Canned {
        reply: Value,
        seen: Mutex<Vec<String>>,
    }

    impl Canned {
        fn new(reply: Value) -> Self {
            Self {
                reply,
                seen: Mutex::new(Vec::new()),
            }
        }
    }

    impl JsEvaluator for Canned {
        async fn evaluate(&self, expression: &str) -> Result<Value, DomError> {
            self.seen.lock().unwrap().push(expression.to_owned());
            Ok(self.reply.clone())
        }
    }

    fn block<F: std::future::Future>(future: F) -> F::Output {
        use std::task::{Context, Poll, Wake, Waker};
        struct Noop;
        impl Wake for Noop {
            fn wake(self: std::sync::Arc<Self>) {}
        }
        let waker = Waker::from(std::sync::Arc::new(Noop));
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn locate_decodes_rect_and_text_from_the_page_reply() {
        let reply = json!([{
            "tag": "button",
            "id": "go",
            "classes": ["primary", "wide"],
            "text": "Sign in",
            "rect": {"x": 10.0, "y": 20.0, "width": 80.0, "height": 30.0}
        }]);
        let dom = LiveDom::new(Canned::new(reply));
        let elements = block(dom.locate(&LocatorQuery::css("#go"))).unwrap();
        assert_eq!(elements.len(), 1);
        assert_eq!(elements[0].tag, "button");
        assert_eq!(elements[0].id.as_deref(), Some("go"));
        assert_eq!(elements[0].classes, vec!["primary", "wide"]);
        assert_eq!(elements[0].rect, Some(Rect::new(10.0, 20.0, 80.0, 30.0)));
        let seen = dom.evaluator().seen.lock().unwrap();
        assert!(seen[0].contains("document.querySelector(\"#go\")"));
    }

    #[test]
    fn bounding_box_reads_the_live_rect_and_rejects_empty_boxes() {
        let reply = json!([{
            "tag": "main",
            "id": null,
            "classes": [],
            "text": "",
            "rect": {"x": 0.0, "y": 0.0, "width": 640.0, "height": 480.0}
        }]);
        let dom = LiveDom::new(Canned::new(reply));
        let rect = block(dom.bounding_box("main")).unwrap();
        assert_eq!(rect, Rect::new(0.0, 0.0, 640.0, 480.0));

        let empty = json!([{
            "tag": "main",
            "text": "",
            "rect": {"x": 0.0, "y": 0.0, "width": 0.0, "height": 0.0}
        }]);
        let dom = LiveDom::new(Canned::new(empty));
        assert!(matches!(
            block(dom.bounding_box("main")),
            Err(DomError::Unsupported(_))
        ));
    }

    #[test]
    fn point_hit_test_returns_the_top_element_or_nothing() {
        let hit = json!([{"tag": "a", "text": "Home", "rect": {"x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0}}]);
        let dom = LiveDom::new(Canned::new(hit));
        let elements = block(dom.locate(&LocatorQuery::Point { x: 5.0, y: 5.0 })).unwrap();
        assert_eq!(elements[0].tag, "a");
        assert!(dom.evaluator().seen.lock().unwrap()[0].contains("elementFromPoint(5, 5)"));

        let dom = LiveDom::new(Canned::new(json!([])));
        assert!(block(dom.locate(&LocatorQuery::Point { x: 9.0, y: 9.0 }))
            .unwrap()
            .is_empty());
    }

    #[test]
    fn locate_one_reports_element_not_found() {
        let dom = LiveDom::new(Canned::new(json!([])));
        assert_eq!(
            block(dom.locate_one(&LocatorQuery::Id {
                id: "missing".into()
            })),
            Err(DomError::ElementNotFound)
        );
    }

    #[test]
    fn malformed_backend_reply_is_a_backend_error() {
        let dom = LiveDom::new(Canned::new(json!({"unexpected": true})));
        assert!(matches!(
            block(dom.locate(&LocatorQuery::css("h1"))),
            Err(DomError::Backend(_))
        ));
    }
}
