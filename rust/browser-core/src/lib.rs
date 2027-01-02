//! Core browser-control contracts for FastInk.
//!
//! The crate holds the shared vocabulary of the browser layer: the eight
//! core traits (`BrowserBackend`, `PageController`, `ElementLocator`,
//! `ActionExecutor`, `StateObserver`, `ActionVerifier`, `SessionStore`,
//! `TaskScheduler`), the plain data types they exchange (`LocatorQuery`,
//! `DomElement`, `Rect`, `PageState`, `DomError`) and two DOM locator
//! implementations:
//!
//! * `StaticDom` resolves queries against an HTML document in pure Rust
//!   (`scraper`), with no layout engine.
//! * `LiveDom` resolves queries in a rendered page through the browser's
//!   JavaScript runtime (`Runtime.evaluate`), including `elementFromPoint`
//!   hit-testing and `getBoundingClientRect` boxes.

pub mod dom;
pub mod error;
pub mod locator;
pub mod refs;
pub mod traits;
pub mod types;

pub use dom::{JsEvaluator, LiveDom, StaticDom};
pub use error::DomError;
pub use locator::{
    locate_target, AmbiguityPolicy, ChannelKind, Located, PointQuery, RoleQuery, TargetQuery,
    TextQuery,
};
pub use refs::{ElementRef, LiveRefDom, PageScope, RefError, RefRegistry, RefStamp};
pub use traits::{
    ActionExecutor, ActionVerifier, BrowserBackend, ElementLocator, Expectation, PageController,
    SessionRecord, SessionStore, StateObserver, TaskScheduler, TaskSpec, TaskState, TaskStatus,
    VerificationResult,
};
pub use types::{DomElement, LocatorQuery, PageState, Rect};
