//! Rust Agent Runtime: provider-agnostic tool-calling loop for page automation.
//!
//! The runtime never touches engine internals; every browser action goes
//! through the [`BrowserPort`] trait so the browser core can be swapped or
//! mocked. Model traffic is plain HTTP to either an OpenAI-compatible
//! endpoint or a Claude-style Messages endpoint, configured exclusively from
//! external configuration plus an env/file secret reference.

pub mod browser;
pub mod config;
pub mod planner;
pub mod provider;
pub mod recovery;
pub mod runtime;
pub mod takeover;
pub mod tools;

#[cfg(test)]
mod tests;

pub use browser::{
    BrowserError, BrowserErrorKind, BrowserPort, Located, Locator, PageState, Screenshot,
    WaitCondition,
};
pub use config::{AgentConfig, ApiKey, ProviderConfig, ProviderKind};
pub use planner::{DefaultVerifier, Plan, SuccessCriteria, Verifier, VerifyContext, VerifyReport};
pub use provider::{
    AnthropicProvider, ChatMessage, ChatProvider, ChatRequest, ChatResponse, OpenAiCompatProvider,
    ProviderError, ToolCall,
};
pub use runtime::{AgentOutcome, AgentRuntime, StepRecord};
pub use takeover::{HumanDecision, TakeoverBroker, TakeoverHook, TakeoverOutcome, TakeoverRequest};
pub use tools::{ToolInvocation, ToolSpec};
