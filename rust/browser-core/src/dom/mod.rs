//! DOM element location.
//!
//! [`StaticDom`] resolves queries over an HTML string in pure Rust.
//! [`LiveDom`] resolves the same queries inside a rendered page through the
//! browser runtime (the same `querySelector` / `elementFromPoint` /
//! `getBoundingClientRect` surface the worker JS snippets already rely on).

pub mod live;
pub mod role;
pub mod script;
pub mod static_dom;
pub mod xpath;

pub use live::{JsEvaluator, LiveDom};
pub use static_dom::StaticDom;
