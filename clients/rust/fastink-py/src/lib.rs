//! PyO3 bindings for the FastInk render client.
//!
//! ```python
//! from fastink import FastInk
//!
//! page = (
//!     FastInk.builder()
//!     .policy("economy")
//!     .seed(42)
//!     .build()
//!     .render("https://example.com")
//! )
//! print(page.markdown())
//! ```

use pyo3::create_exception;
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

create_exception!(fastink, FastInkError, PyRuntimeError);

fn render_error(error: fastink_client::Error) -> PyErr {
    FastInkError::new_err(error.to_string())
}

#[pyclass(name = "Builder")]
#[derive(Clone, Default)]
struct Builder {
    endpoint: Option<String>,
    policy: Option<String>,
    seed: Option<u64>,
    timeout: Option<f64>,
}

#[pymethods]
impl Builder {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    /// Target fastink-engine, for example `http://127.0.0.1:8793`.
    fn endpoint(&self, endpoint: &str) -> PyResult<Self> {
        let mut next = self.clone();
        next.endpoint = Some(endpoint.to_owned());
        Ok(next)
    }

    /// Profile tier: `economy` or `stealth`. Must match the running service.
    fn policy(&self, policy: &str) -> PyResult<Self> {
        if policy != "economy" && policy != "stealth" {
            return Err(FastInkError::new_err(format!(
                "unknown policy {policy:?}: expected economy or stealth"
            )));
        }
        let mut next = self.clone();
        next.policy = Some(policy.to_owned());
        Ok(next)
    }

    /// Identity seed forwarded to the service as `?seed=<n>`.
    fn seed(&self, seed: u64) -> Self {
        let mut next = self.clone();
        next.seed = Some(seed);
        next
    }

    /// Per-request timeout in seconds (default 90).
    fn timeout(&self, seconds: f64) -> PyResult<Self> {
        if !(seconds.is_finite() && seconds > 0.0) {
            return Err(FastInkError::new_err(format!("bad timeout {seconds}")));
        }
        let mut next = self.clone();
        next.timeout = Some(seconds);
        Ok(next)
    }

    fn build(&self) -> PyResult<FastInk> {
        let endpoint = self
            .endpoint
            .clone()
            .or_else(|| std::env::var("FASTINK_ENDPOINT").ok());
        let mut client = match endpoint {
            Some(endpoint) => fastink_client::Client::new(&endpoint).map_err(render_error)?,
            None => fastink_client::Client::from_env().map_err(render_error)?,
        };
        if let Some(policy) = self.policy.as_deref() {
            client = client.with_policy(policy).map_err(render_error)?;
        }
        if let Some(seed) = self.seed {
            client = client.with_seed(seed);
        }
        if let Some(timeout) = self.timeout {
            client = client.with_timeout_seconds(timeout).map_err(render_error)?;
        }
        Ok(FastInk { client })
    }
}

#[pyclass(name = "FastInk")]
#[derive(Clone)]
struct FastInk {
    client: fastink_client::Client,
}

#[pymethods]
impl FastInk {
    #[staticmethod]
    fn builder() -> Builder {
        Builder::new()
    }

    #[getter]
    fn endpoint(&self) -> String {
        self.client.endpoint().to_owned()
    }

    #[getter]
    fn policy(&self) -> Option<String> {
        self.client.policy().map(str::to_owned)
    }

    #[getter]
    fn seed(&self) -> Option<u64> {
        self.client.seed()
    }

    /// Render a URL through the service and return a `Page`.
    fn render(&self, url: &str) -> PyResult<Page> {
        let page = self.client.render(url).map_err(render_error)?;
        Ok(Page { page })
    }
}

#[pyclass(name = "Page")]
struct Page {
    page: fastink_client::Page,
}

#[pymethods]
impl Page {
    /// The page content as Markdown.
    fn markdown(&self) -> String {
        self.page.markdown.clone()
    }

    /// The raw aria snapshot the Markdown was built from.
    fn snapshot(&self) -> String {
        self.page.snapshot.clone()
    }

    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("url", &self.page.url)?;
        dict.set_item("markdown", &self.page.markdown)?;
        dict.set_item("snapshot", &self.page.snapshot)?;
        dict.set_item("backend_used", &self.page.backend_used)?;
        dict.set_item("session_id", &self.page.session_id)?;
        dict.set_item("identity_hash", &self.page.identity_hash)?;
        dict.set_item("policy", &self.page.policy)?;
        dict.set_item("challenge_detected", self.page.challenge_detected)?;
        Ok(dict)
    }

    #[getter]
    fn url(&self) -> &str {
        &self.page.url
    }

    #[getter]
    fn backend_used(&self) -> Option<String> {
        self.page.backend_used.clone()
    }

    #[getter]
    fn session_id(&self) -> Option<String> {
        self.page.session_id.clone()
    }

    #[getter]
    fn identity_hash(&self) -> Option<String> {
        self.page.identity_hash.clone()
    }

    #[getter]
    fn policy(&self) -> Option<String> {
        self.page.policy.clone()
    }

    #[getter]
    fn challenge_detected(&self) -> bool {
        self.page.challenge_detected
    }

    fn __repr__(&self) -> String {
        format!("Page(url={:?}, markdown_bytes={})", self.page.url, self.page.markdown.len())
    }
}

#[pymodule]
fn _fastink(py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<FastInk>()?;
    module.add_class::<Builder>()?;
    module.add_class::<Page>()?;
    module.add("FastInkError", py.get_type::<FastInkError>())?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
