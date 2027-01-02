//! Rust control primitives layered on the worker `Page`: a single PageState
//! snapshot, navigation and waiting, scrolling with a lazy-load pass, and
//! viewport/full-page screenshots. Everything is implemented over the
//! existing CDP connection (`worker::page::Page`), no external runtime.

pub mod action;
pub mod errors;
pub mod nav;
pub mod screenshot;
pub mod scroll;
pub mod session_store;
pub mod state;
pub mod wait;

#[cfg(test)]
mod acceptance;

#[cfg(test)]
mod real_engine;

pub use action::{
    decode_reply, ActionResult, BrowserPage, CookieRequest, CookieSpec, DialogAction,
    DialogRequest, ElementRef, Locator, LocatorKind, NavigateOptions, PageRequest, PageSnapshot,
    Rect, StateAction, StateChange, StateDigest,
};
pub use errors::{ActionFailure, FailureClass};
