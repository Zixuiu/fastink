use std::fmt;

/// Failure modes shared by every locator and browser-core implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DomError {
    /// The query itself is malformed (for example an empty selector).
    InvalidQuery(String),
    /// A CSS selector could not be parsed.
    InvalidSelector(String),
    /// `locate_one` returned no element for a query that was valid.
    ElementNotFound,
    /// More than one element matched while the ambiguity policy required a
    /// single target.
    Ambiguous { query: String, count: usize },
    /// An [`crate::ElementRef`] no longer points at the snapshot element: the
    /// page navigated, the DOM changed significantly, the element is gone or
    /// the reference belongs to another session or page.
    StaleElementRef { ref_id: String, reason: String },
    /// No element appeared before the wait deadline.
    Timeout { query: String, timeout_ms: u64 },
    /// The implementation cannot answer this query (for example a coordinate
    /// hit-test on a static DOM with no layout).
    Unsupported(String),
    /// The page or browser backend failed to answer.
    Backend(String),
    /// The source document could not be obtained or decoded.
    Source(String),
}

impl DomError {
    /// Stable machine-readable kind used by HTTP and MCP responses.
    pub fn kind(&self) -> &'static str {
        match self {
            DomError::InvalidQuery(_) => "invalid_query",
            DomError::InvalidSelector(_) => "invalid_selector",
            DomError::ElementNotFound => "element_not_found",
            DomError::Ambiguous { .. } => "ambiguous_locator",
            DomError::StaleElementRef { .. } => "stale_element_ref",
            DomError::Timeout { .. } => "timeout",
            DomError::Unsupported(_) => "unsupported",
            DomError::Backend(_) => "backend",
            DomError::Source(_) => "source",
        }
    }
}

impl fmt::Display for DomError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomError::InvalidQuery(message) => write!(formatter, "invalid query: {message}"),
            DomError::InvalidSelector(message) => write!(formatter, "invalid selector: {message}"),
            DomError::ElementNotFound => write!(formatter, "no element matched the query"),
            DomError::Ambiguous { query, count } => {
                write!(
                    formatter,
                    "ambiguous locator: {query} matched {count} elements"
                )
            }
            DomError::StaleElementRef { ref_id, reason } => {
                write!(formatter, "stale element reference {ref_id}: {reason}")
            }
            DomError::Timeout { query, timeout_ms } => {
                write!(
                    formatter,
                    "timed out after {timeout_ms} ms waiting for {query}"
                )
            }
            DomError::Unsupported(message) => write!(formatter, "unsupported query: {message}"),
            DomError::Backend(message) => write!(formatter, "backend error: {message}"),
            DomError::Source(message) => write!(formatter, "source error: {message}"),
        }
    }
}

impl std::error::Error for DomError {}
