//! Event dispatcher, action engine, action verifier and error recovery.
//!
//! Everything drives a real page through the engine's CDP Input domain
//! (`Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`, `Input.insertText`)
//! and Runtime.evaluate: no JavaScript click shortcuts are used on the normal
//! path, DOM dispatch is only the documented degraded fallback.

pub mod action;
pub mod input;
pub mod locator;
pub mod recovery;
pub mod verify;

#[cfg(test)]
mod tests;

use serde_json::Value;

use crate::browser::BoxFuture;

pub use action::{Action, ActionEngine};

/// What the agent needs from a page: one evaluation channel and one CDP input
/// channel. Implemented for the worker's real page and for the unit-test mock.
pub trait PageDriver: Send + Sync {
    fn evaluate<'a>(&'a self, expression: &'a str) -> BoxFuture<'a, Result<Value, String>>;

    fn input<'a>(&'a self, method: &'a str, params: Value) -> BoxFuture<'a, Result<Value, String>>;
}
