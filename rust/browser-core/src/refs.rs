//! `ElementRef` lifecycle: versioned references handed out at snapshot time.
//!
//! A snapshot annotates elements with a token that carries the page
//! document id and the snapshot version (`e3#d1v2`). The reference is only
//! valid for the session, page, document and snapshot that produced it:
//!
//! * navigating to a new document bumps `document_id` and retires every ref;
//! * a new snapshot or a large DOM mutation (`mark_dom_changed`, or the live
//!   mutation observer crossing its budget) bumps `dom_version` and retires
//!   every ref;
//! * using a ref from another session or page is reported as a scope
//!   mismatch, never silently resolved against the current document.
//!
//! Every failure maps to [`DomError::StaleElementRef`] with a reason so the
//! caller can tell "unknown ref", "wrong session/page", "page navigated",
//! "DOM changed" and "element gone" apart.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::dom::script;
use crate::dom::LiveDom;
use crate::error::DomError;
use crate::traits::ElementLocator;
use crate::types::{DomElement, LocatorQuery};

/// Attribute that carries a snapshot ref token on a live page.
pub const REF_ATTR: &str = "data-fastink-ref";
/// Attribute that carries the document token on `<html>`.
pub const DOC_ATTR: &str = "data-fastink-doc";
/// Mutation observer budget: at least this many node changes...
pub const DOM_CHANGE_MIN: u64 = 32;
/// ...or this share of the document's node count, expires every ref.
pub const DOM_CHANGE_RATIO: f64 = 0.3;

/// The session + page a reference belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageScope {
    pub session_id: String,
    pub page_id: String,
}

/// A versioned reference to one snapshot element.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementRef {
    /// Snapshot-local id such as `e3`.
    pub ref_id: String,
    /// Versioned token stored in the DOM attribute (`e3#d1v2`).
    pub token: String,
    pub session_id: String,
    pub page_id: String,
    /// Increments on every navigation / new document.
    pub document_id: u64,
    /// Increments on every snapshot and every large DOM change.
    pub dom_version: u64,
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    #[serde(default)]
    pub text: String,
}

impl ElementRef {
    /// True when the reference was issued for this exact page and snapshot.
    pub fn is_current_for(&self, scope: &PageScope, document_id: u64, dom_version: u64) -> bool {
        self.session_id == scope.session_id
            && self.page_id == scope.page_id
            && self.document_id == document_id
            && self.dom_version == dom_version
    }
}

/// Why a reference can no longer be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefError {
    Unknown {
        ref_id: String,
    },
    CrossScope {
        ref_id: String,
        referenced: PageScope,
        current: PageScope,
    },
    StaleDocument {
        ref_id: String,
        referenced: u64,
        current: u64,
    },
    StaleVersion {
        ref_id: String,
        referenced: u64,
        current: u64,
    },
    ElementGone {
        ref_id: String,
        reason: String,
    },
}

impl RefError {
    pub fn ref_id(&self) -> &str {
        match self {
            RefError::Unknown { ref_id }
            | RefError::CrossScope { ref_id, .. }
            | RefError::StaleDocument { ref_id, .. }
            | RefError::StaleVersion { ref_id, .. }
            | RefError::ElementGone { ref_id, .. } => ref_id,
        }
    }

    pub fn reason(&self) -> String {
        match self {
            RefError::Unknown { ref_id } => {
                format!("unknown reference `{ref_id}`: it was never issued by a snapshot")
            }
            RefError::CrossScope {
                ref_id,
                referenced,
                current,
            } => format!(
                "reference `{ref_id}` belongs to session `{}` page `{}`, not session `{}` page `{}`",
                referenced.session_id, referenced.page_id, current.session_id, current.page_id
            ),
            RefError::StaleDocument {
                ref_id,
                referenced,
                current,
            } => format!(
                "reference `{ref_id}` was issued for document {referenced}; the page is now document {current} (navigation)"
            ),
            RefError::StaleVersion {
                ref_id,
                referenced,
                current,
            } => format!(
                "reference `{ref_id}` was issued at DOM version {referenced}; the DOM is now at version {current} (snapshot or large DOM change)"
            ),
            RefError::ElementGone { ref_id, reason } => {
                format!("reference `{ref_id}` no longer resolves: {reason}")
            }
        }
    }

    pub fn into_dom_error(self) -> DomError {
        let ref_id = self.ref_id().to_string();
        let reason = self.reason();
        DomError::StaleElementRef { ref_id, reason }
    }
}

impl fmt::Display for RefError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.reason())
    }
}

impl std::error::Error for RefError {}

/// Document stamp of a registry after a lifecycle change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefStamp {
    pub document_id: u64,
    pub dom_version: u64,
}

/// In-memory registry that issues refs for one page and validates them.
pub struct RefRegistry {
    scope: PageScope,
    document_id: u64,
    dom_version: u64,
    refs: BTreeMap<String, ElementRef>,
}

impl RefRegistry {
    pub fn new(session_id: impl Into<String>, page_id: impl Into<String>) -> Self {
        Self {
            scope: PageScope {
                session_id: session_id.into(),
                page_id: page_id.into(),
            },
            document_id: 1,
            dom_version: 0,
            refs: BTreeMap::new(),
        }
    }

    pub fn scope(&self) -> &PageScope {
        &self.scope
    }

    pub fn stamp(&self) -> RefStamp {
        RefStamp {
            document_id: self.document_id,
            dom_version: self.dom_version,
        }
    }

    pub fn ref_count(&self) -> usize {
        self.refs.len()
    }

    pub fn len(&self) -> usize {
        self.refs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.refs.is_empty()
    }

    /// Document token embedded in the page (`<html data-fastink-doc>`).
    pub fn doc_token(&self) -> String {
        format!(
            "{}:{}:d{}",
            self.scope.session_id, self.scope.page_id, self.document_id
        )
    }

    /// Stamp the next snapshot will receive; the live snapshot script uses it
    /// to build the exact same tokens the registry records afterwards.
    pub fn next_snapshot_stamp(&self) -> RefStamp {
        RefStamp {
            document_id: self.document_id,
            dom_version: self.dom_version + 1,
        }
    }

    /// Navigation to a new document: every old ref expires. The old refs stay
    /// in the map so late lookups report "navigation" instead of "unknown"
    /// until the next snapshot replaces them.
    pub fn on_navigation(&mut self) -> RefStamp {
        self.document_id = self.document_id.saturating_add(1);
        self.dom_version = 0;
        self.stamp()
    }

    /// A large DOM change (re-render, list replaced): every old ref expires
    /// with a version-mismatch reason until the next snapshot replaces them.
    pub fn mark_dom_changed(&mut self) -> RefStamp {
        self.dom_version = self.dom_version.saturating_add(1);
        self.stamp()
    }

    /// Issue fresh refs for a snapshot; old refs and the previous snapshot
    /// stop being valid because the DOM version moves forward.
    pub fn snapshot(&mut self, elements: &[DomElement]) -> Vec<ElementRef> {
        self.dom_version = self.dom_version.saturating_add(1);
        self.refs.clear();
        let mut issued = Vec::with_capacity(elements.len());
        for (index, element) in elements.iter().enumerate() {
            let ref_id = format!("e{}", index + 1);
            let token = format!("{}#d{}v{}", ref_id, self.document_id, self.dom_version);
            let reference = ElementRef {
                ref_id: ref_id.clone(),
                token,
                session_id: self.scope.session_id.clone(),
                page_id: self.scope.page_id.clone(),
                document_id: self.document_id,
                dom_version: self.dom_version,
                tag: element.tag.clone(),
                element_id: element.id.clone(),
                text: element.text.clone(),
            };
            self.refs.insert(ref_id, reference.clone());
            issued.push(reference);
        }
        issued
    }

    /// Look up `ref_id` and check it against the registry (and `scope`).
    pub fn resolve(
        &self,
        ref_id: &str,
        scope: Option<&PageScope>,
    ) -> Result<&ElementRef, RefError> {
        let Some(reference) = self.refs.get(ref_id) else {
            return Err(RefError::Unknown {
                ref_id: ref_id.to_string(),
            });
        };
        if let Some(scope) = scope {
            if scope != &self.scope {
                return Err(RefError::CrossScope {
                    ref_id: ref_id.to_string(),
                    referenced: self.scope.clone(),
                    current: scope.clone(),
                });
            }
        }
        self.validate(reference)?;
        Ok(reference)
    }

    /// Validate an `ElementRef` handed back by a client.
    pub fn validate(&self, reference: &ElementRef) -> Result<(), RefError> {
        if reference.session_id != self.scope.session_id || reference.page_id != self.scope.page_id
        {
            return Err(RefError::CrossScope {
                ref_id: reference.ref_id.clone(),
                referenced: PageScope {
                    session_id: reference.session_id.clone(),
                    page_id: reference.page_id.clone(),
                },
                current: self.scope.clone(),
            });
        }
        if reference.document_id != self.document_id {
            return Err(RefError::StaleDocument {
                ref_id: reference.ref_id.clone(),
                referenced: reference.document_id,
                current: self.document_id,
            });
        }
        if reference.dom_version != self.dom_version {
            return Err(RefError::StaleVersion {
                ref_id: reference.ref_id.clone(),
                referenced: reference.dom_version,
                current: self.dom_version,
            });
        }
        match self.refs.get(&reference.ref_id) {
            Some(current) if current == reference => Ok(()),
            Some(_) => Err(RefError::StaleVersion {
                ref_id: reference.ref_id.clone(),
                referenced: reference.dom_version,
                current: self.dom_version,
            }),
            None => Err(RefError::Unknown {
                ref_id: reference.ref_id.clone(),
            }),
        }
    }
}

/// Live-page ref session: annotates a rendered page, remembers the issued
/// refs in a [`RefRegistry`] and validates them against the page on resolve.
pub struct LiveRefDom<E> {
    evaluator: E,
    registry: RefRegistry,
    min_changes: u64,
    ratio: f64,
}

impl<E: crate::dom::JsEvaluator> LiveRefDom<E> {
    pub fn new(evaluator: E, session_id: impl Into<String>, page_id: impl Into<String>) -> Self {
        Self {
            evaluator,
            registry: RefRegistry::new(session_id, page_id),
            min_changes: DOM_CHANGE_MIN,
            ratio: DOM_CHANGE_RATIO,
        }
    }

    pub fn with_mutation_budget(mut self, min_changes: u64, ratio: f64) -> Self {
        self.min_changes = min_changes.max(1);
        if ratio.is_finite() && ratio > 0.0 {
            self.ratio = ratio;
        }
        self
    }

    pub fn registry(&self) -> &RefRegistry {
        &self.registry
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }

    /// The page navigated: bump the document id and retire every ref.
    pub fn on_navigation(&mut self) -> RefStamp {
        self.registry.on_navigation()
    }

    /// The caller observed a large DOM change in the page.
    pub fn mark_dom_changed(&mut self) -> RefStamp {
        self.registry.mark_dom_changed()
    }

    /// Snapshot the page's interactive elements (`selector` overrides the
    /// default candidate set) and issue versioned refs.
    pub async fn snapshot(&mut self, selector: Option<&str>) -> Result<Vec<ElementRef>, DomError> {
        let stamp = self.registry.next_snapshot_stamp();
        let tag = format!("d{}v{}", stamp.document_id, stamp.dom_version);
        let doc_token = self.registry.doc_token();
        let expression =
            script::ref_snapshot_script(selector, &doc_token, &tag, self.min_changes, self.ratio);
        let value = self.evaluator.evaluate(&expression).await?;
        let elements = crate::dom::live::parse_elements(value)?;
        let issued = self.registry.snapshot(&elements);
        debug_assert_eq!(issued.len(), elements.len());
        Ok(issued)
    }

    /// Resolve a ref, verifying the page's document token and mutation budget
    /// before touching the element.
    pub async fn resolve_ref(&self, ref_id: &str) -> Result<DomElement, DomError> {
        let reference = self
            .registry
            .resolve(ref_id, None)
            .map_err(RefError::into_dom_error)?;
        let doc_token = self.registry.doc_token();
        let expression = script::ref_probe_script(&reference.token, &doc_token);
        let value = self.evaluator.evaluate(&expression).await?;
        let state = value
            .get("state")
            .and_then(Value::as_str)
            .ok_or_else(|| DomError::Backend(format!("bad ref probe reply: {value}")))?;
        match state {
            "ok" => {
                let element = value
                    .get("element")
                    .cloned()
                    .ok_or_else(|| DomError::Backend("ref probe missing element".into()))?;
                serde_json::from_value::<DomElement>(element)
                    .map_err(|error| DomError::Backend(format!("bad element: {error}")))
            }
            "stale_document" => Err(DomError::StaleElementRef {
                ref_id: ref_id.to_string(),
                reason: format!(
                    "reference `{ref_id}` was issued for document {}; the page document changed (navigation)",
                    reference.document_id
                ),
            }),
            "stale_dom" => Err(RefError::ElementGone {
                ref_id: ref_id.to_string(),
                reason: format!(
                    "DOM changed significantly ({} node mutations, limit {})",
                    value.get("changed").and_then(Value::as_u64).unwrap_or(0),
                    value.get("limit").and_then(Value::as_u64).unwrap_or(0)
                ),
            }
            .into_dom_error()),
            "element_gone" => Err(RefError::ElementGone {
                ref_id: ref_id.to_string(),
                reason: "the element is no longer attached to the document".into(),
            }
            .into_dom_error()),
            other => Err(DomError::Backend(format!(
                "unknown ref probe state `{other}`"
            ))),
        }
    }
}

impl<E: crate::dom::JsEvaluator> ElementLocator for LiveRefDom<E> {
    async fn locate(&self, query: &LocatorQuery) -> Result<Vec<DomElement>, DomError> {
        match query {
            LocatorQuery::Ref { ref_id } => Ok(vec![self.resolve_ref(ref_id).await?]),
            other => LiveDom::new(&self.evaluator).locate(other).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Rect;
    use std::sync::Mutex;

    fn element(tag: &str, text: &str) -> DomElement {
        DomElement {
            tag: tag.into(),
            id: None,
            classes: Vec::new(),
            text: text.into(),
            rect: None,
            attributes: BTreeMap::new(),
        }
    }

    #[test]
    fn snapshot_issues_versioned_refs_and_retires_the_previous_batch() {
        let mut registry = RefRegistry::new("s1", "p1");
        let first = registry.snapshot(&[element("button", "Save"), element("a", "Docs")]);
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].ref_id, "e1");
        assert_eq!(first[0].token, "e1#d1v1");
        assert_eq!(first[1].token, "e2#d1v1");
        assert_eq!(first[0].document_id, 1);
        assert_eq!(first[0].dom_version, 1);
        assert!(registry.resolve("e1", None).is_ok());

        let second = registry.snapshot(&[element("button", "Save")]);
        assert_eq!(second[0].token, "e1#d1v2");
        // The e1 from the first snapshot is stale and e2 is unknown.
        assert_eq!(
            registry.validate(&first[0]),
            Err(RefError::StaleVersion {
                ref_id: "e1".into(),
                referenced: 1,
                current: 2
            })
        );
        assert_eq!(
            registry.resolve("e2", None),
            Err(RefError::Unknown {
                ref_id: "e2".into()
            })
        );
        assert!(registry.validate(&second[0]).is_ok());
    }

    #[test]
    fn navigation_and_large_dom_changes_bump_identity_and_expire_refs() {
        let mut registry = RefRegistry::new("s1", "p1");
        let refs = registry.snapshot(&[element("button", "Go")]);
        registry.on_navigation();
        assert_eq!(registry.stamp().document_id, 2);
        assert_eq!(registry.ref_count(), 1);
        assert_eq!(
            registry.validate(&refs[0]),
            Err(RefError::StaleDocument {
                ref_id: "e1".into(),
                referenced: 1,
                current: 2
            })
        );
        let refs = registry.snapshot(&[element("button", "Go")]);
        assert_eq!(refs[0].token, "e1#d2v1");
        registry.mark_dom_changed();
        assert_eq!(registry.stamp().dom_version, 2);
        assert_eq!(
            registry.validate(&refs[0]),
            Err(RefError::StaleVersion {
                ref_id: "e1".into(),
                referenced: 1,
                current: 2
            })
        );
    }

    #[test]
    fn refs_do_not_cross_sessions_or_pages() {
        let mut first = RefRegistry::new("s1", "p1");
        let refs = first.snapshot(&[element("button", "Go")]);
        let mut other_page = RefRegistry::new("s1", "p2");
        other_page.snapshot(&[element("button", "Go")]);
        assert_eq!(
            other_page.validate(&refs[0]),
            Err(RefError::CrossScope {
                ref_id: "e1".into(),
                referenced: PageScope {
                    session_id: "s1".into(),
                    page_id: "p1".into()
                },
                current: PageScope {
                    session_id: "s1".into(),
                    page_id: "p2".into()
                }
            })
        );
        let mut other_session = RefRegistry::new("s2", "p1");
        other_session.snapshot(&[element("button", "Go")]);
        let error = other_session.validate(&refs[0]).unwrap_err();
        assert!(matches!(error, RefError::CrossScope { .. }));
        assert!(error.reason().contains("session `s1`"));
        let dom_error = error.into_dom_error();
        assert_eq!(dom_error.kind(), "stale_element_ref");
    }

    struct Canned {
        replies: Mutex<Vec<Value>>,
        seen: Mutex<Vec<String>>,
    }

    impl Canned {
        fn new(replies: Vec<Value>) -> Self {
            Self {
                replies: Mutex::new(replies),
                seen: Mutex::new(Vec::new()),
            }
        }
    }

    impl crate::dom::JsEvaluator for Canned {
        async fn evaluate(&self, expression: &str) -> Result<Value, DomError> {
            self.seen.lock().unwrap().push(expression.to_owned());
            let mut replies = self.replies.lock().unwrap();
            if replies.is_empty() {
                return Err(DomError::Backend("no canned reply".into()));
            }
            Ok(replies.remove(0))
        }
    }

    #[tokio::test]
    async fn live_snapshot_and_resolve_flag_document_and_mutation_changes() {
        let replies = vec![
            serde_json::json!([
                {"tag": "button", "id": "go", "classes": [], "text": "Go", "ref_id": "e1", "token": "e1#d1v1"},
                {"tag": "a", "id": null, "classes": [], "text": "Docs"}
            ]),
            serde_json::json!({
                "state": "ok",
                "element": {"tag": "button", "id": "go", "text": "Go", "rect": {"x": 1.0, "y": 2.0, "width": 3.0, "height": 4.0}}
            }),
            serde_json::json!({"state": "stale_document", "doc": null}),
            serde_json::json!({"state": "stale_dom", "changed": 80, "limit": 32}),
            serde_json::json!({"state": "element_gone", "changed": 0}),
        ];
        let mut dom = LiveRefDom::new(Canned::new(replies), "s1", "p1");
        let refs = dom.snapshot(None).await.unwrap();
        assert_eq!(refs[0].token, "e1#d1v1");
        assert_eq!(refs[1].ref_id, "e2");

        let resolved = dom.resolve_ref("e1").await.unwrap();
        assert_eq!(resolved.tag, "button");
        assert_eq!(resolved.rect, Some(Rect::new(1.0, 2.0, 3.0, 4.0)));

        let stale_doc = dom.resolve_ref("e1").await.unwrap_err();
        assert_eq!(stale_doc.kind(), "stale_element_ref");
        assert!(format!("{stale_doc}").contains("navigation"));

        let stale_dom = dom.resolve_ref("e1").await.unwrap_err();
        assert!(format!("{stale_dom}").contains("DOM changed significantly"));

        let gone = dom.resolve_ref("e1").await.unwrap_err();
        assert!(format!("{gone}").contains("no longer attached"));

        let unknown = dom.resolve_ref("e9").await.unwrap_err();
        assert_eq!(unknown.kind(), "stale_element_ref");
        assert!(format!("{unknown}").contains("unknown reference"));

        {
            let seen = dom.evaluator().seen.lock().unwrap();
            assert!(seen[0].contains("MutationObserver"));
            assert!(seen[0].contains("data-fastink-ref"));
            assert!(seen[1].contains("[data-fastink-ref=\\\"e1#d1v1\\\"]"));
            assert!(seen[1].contains("stale_document"));
        }

        // A second snapshot issues v2 refs, and old requirements still hold.
        dom.mark_dom_changed();
        assert_eq!(dom.registry().stamp().dom_version, 2);
        let stale = dom.resolve_ref("e1").await.unwrap_err();
        assert!(format!("{stale}").contains("unknown") || format!("{stale}").contains("version"));
    }
}
