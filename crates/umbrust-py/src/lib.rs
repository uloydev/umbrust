use futures_util::stream::{self, StreamExt};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use pyo3::wrap_pyfunction;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Runtime;

use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

/// Zero-copy HTML Document wrapper for CSS, XPath, and Text queries
#[pyclass(name = "Document", unsendable)]
pub struct PyDocument {
    inner: Document,
}

#[pymethods]
impl PyDocument {
    #[new]
    pub fn new(html: &str) -> PyResult<Self> {
        let inner = Document::parse(html)
            .map_err(|e| PyValueError::new_err(format!("HTML parse error: {e}")))?;
        Ok(Self { inner })
    }

    /// Extract all matching elements' text content via CSS selector
    pub fn css(&self, selector: &str) -> PyResult<Vec<String>> {
        self.inner
            .css(selector)
            .map_err(|e| PyValueError::new_err(format!("CSS query error: {e}")))
    }

    /// Extract first matching element's text content via CSS selector
    pub fn css_first(&self, selector: &str) -> PyResult<Option<String>> {
        self.inner
            .css_first(selector)
            .map_err(|e| PyValueError::new_err(format!("CSS query error: {e}")))
    }

    /// Extract all matching elements' text content via basic XPath expression
    pub fn xpath(&self, xpath_expr: &str) -> PyResult<Vec<String>> {
        self.inner
            .xpath(xpath_expr)
            .map_err(|e| PyValueError::new_err(format!("XPath query error: {e}")))
    }

    /// Find elements matching text substring pattern
    #[pyo3(signature = (text_pattern, tag_filter = None))]
    pub fn find_by_text(&self, text_pattern: &str, tag_filter: Option<&str>) -> Vec<String> {
        self.inner.find_by_text(text_pattern, tag_filter)
    }

    /// Convert HTML directly to clean LLM/RAG markdown
    pub fn to_markdown(&self) -> String {
        MarkdownExtractor::to_markdown(self.inner.raw())
    }

    /// Get raw HTML string
    pub fn raw_html(&self) -> String {
        self.inner.raw().to_string()
    }
}

/// HTTP Raw Response wrapper exposed to Python
#[pyclass(name = "Response")]
pub struct PyResponse {
    #[pyo3(get)]
    pub url: String,
    #[pyo3(get)]
    pub status: u16,
    #[pyo3(get)]
    pub headers: HashMap<String, String>,
    #[pyo3(get)]
    pub text: String,
}

#[pymethods]
impl PyResponse {
    #[new]
    pub fn new(url: String, status: u16, headers: HashMap<String, String>, text: String) -> Self {
        Self {
            url,
            status,
            headers,
            text,
        }
    }

    /// Parse response body as a PyDocument
    pub fn document(&self) -> PyResult<PyDocument> {
        PyDocument::new(&self.text)
    }

    /// Convert response body directly into markdown for LLM extraction
    pub fn to_markdown(&self) -> String {
        MarkdownExtractor::to_markdown(&self.text)
    }

    /// Parse response body as JSON
    pub fn json(&self, py: Python<'_>) -> PyResult<PyObject> {
        let value: serde_json::Value = serde_json::from_str(&self.text)
            .map_err(|e| PyValueError::new_err(format!("Invalid JSON payload: {e}")))?;
        serde_json_to_py(py, &value)
    }
}

impl PyResponse {
    /// Convert response body as raw serde JSON Value
    pub fn json_value(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::from_str(&self.text)
    }

    pub fn final_url(&self) -> &str {
        &self.url
    }
}

pub fn convert_json_value(value: &serde_json::Value) -> String {
    value.to_string()
}

pub fn parse_document_native(html: &str) -> PyResult<PyDocument> {
    PyDocument::new(html)
}

fn serde_json_to_py(py: Python<'_>, value: &serde_json::Value) -> PyResult<PyObject> {
    match value {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(b.into_pyobject(py)?.to_owned().into()),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_pyobject(py)?.to_owned().into())
            } else if let Some(f) = n.as_f64() {
                Ok(f.into_pyobject(py)?.to_owned().into())
            } else {
                Ok(py.None())
            }
        }
        serde_json::Value::String(s) => Ok(s.into_pyobject(py)?.to_owned().into()),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(serde_json_to_py(py, item)?)?;
            }
            Ok(list.into())
        }
        serde_json::Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, v) in map {
                dict.set_item(k, serde_json_to_py(py, v)?)?;
            }
            Ok(dict.into())
        }
    }
}

pub fn convert_serde_json_to_py(py: Python<'_>, value: &serde_json::Value) -> PyResult<PyObject> {
    serde_json_to_py(py, value)
}

/// High-performance scraping engine with anti-bot TLS fingerprinting
#[pyclass(name = "Engine")]
pub struct PyEngine {
    runtime: Arc<Runtime>,
    fetcher: Arc<BoringTlsFetcher>,
}

impl PyEngine {
    pub fn fetcher(&self) -> &Arc<BoringTlsFetcher> {
        &self.fetcher
    }

    pub fn runtime(&self) -> &Arc<Runtime> {
        &self.runtime
    }
}

#[pymethods]
impl PyEngine {
    #[new]
    #[pyo3(signature = (browser_profile = "chrome", _impersonate_tls = true))]
    pub fn new(browser_profile: &str, _impersonate_tls: bool) -> PyResult<Self> {
        let rt = if let Ok(_handle) = tokio::runtime::Handle::try_current() {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to build Tokio runtime: {e}"))
                })?
        } else {
            tokio::runtime::Runtime::new().map_err(|e| {
                PyRuntimeError::new_err(format!("Failed to spawn Tokio runtime: {e}"))
            })?
        };

        let profile = match browser_profile.to_lowercase().as_str() {
            "firefox" | "firefox124" => FingerprintProfile::Firefox124,
            "safari" | "safari17" => FingerprintProfile::Safari17,
            _ => FingerprintProfile::Chrome128,
        };

        let fetcher = BoringTlsFetcher::new(profile);

        Ok(Self {
            runtime: Arc::new(rt),
            fetcher: Arc::new(fetcher),
        })
    }

    /// Synchronously fetch a URL with anti-bot TLS fingerprinting
    #[pyo3(signature = (url, headers = None, timeout_secs = 30))]
    pub fn fetch(
        &self,
        py: Python<'_>,
        url: &str,
        headers: Option<HashMap<String, String>>,
        timeout_secs: u64,
    ) -> PyResult<PyResponse> {
        let mut spec = RequestSpec::new(url);
        if let Some(hdrs) = headers {
            for (k, v) in hdrs {
                spec = spec.with_header(k, v);
            }
        }
        spec = spec.with_timeout(std::time::Duration::from_secs(timeout_secs));

        let fetcher = self.fetcher.clone();
        let rt = self.runtime.clone();

        let raw_res = py
            .allow_threads(move || rt.block_on(async move { fetcher.fetch(&spec).await }))
            .map_err(|e| PyRuntimeError::new_err(format!("Fetch error: {e}")))?;

        let text = String::from_utf8_lossy(&raw_res.body).to_string();

        let final_url = if raw_res.final_url.is_empty() {
            url.to_string()
        } else {
            raw_res.final_url
        };

        Ok(PyResponse {
            url: final_url,
            status: raw_res.status,
            headers: raw_res.headers,
            text,
        })
    }

    /// Fetch multiple URLs concurrently across Tokio threads releasing the GIL
    #[pyo3(signature = (urls, concurrency = 8))]
    pub fn fetch_batch(
        &self,
        py: Python<'_>,
        urls: Vec<String>,
        concurrency: usize,
    ) -> PyResult<Vec<PyResponse>> {
        if concurrency == 0 {
            return Err(PyValueError::new_err("Concurrency must be greater than 0"));
        }

        let fetcher = self.fetcher.clone();
        let rt = self.runtime.clone();

        let results = py.allow_threads(move || {
            rt.block_on(async move {
                stream::iter(urls)
                    .map(|url| {
                        let f = fetcher.clone();
                        async move {
                            let spec = RequestSpec::new(&url);
                            let res = f.fetch(&spec).await;
                            (url, res)
                        }
                    })
                    .buffer_unordered(concurrency)
                    .collect::<Vec<_>>()
                    .await
            })
        });

        let mut py_responses = Vec::with_capacity(results.len());
        for (orig_url, res) in results {
            match res {
                Ok(raw) => {
                    let text = String::from_utf8_lossy(&raw.body).to_string();
                    let url = if raw.final_url.is_empty() {
                        orig_url
                    } else {
                        raw.final_url
                    };
                    py_responses.push(PyResponse {
                        url,
                        status: raw.status,
                        headers: raw.headers,
                        text,
                    });
                }
                Err(e) => return Err(PyRuntimeError::new_err(format!("Batch fetch failed: {e}"))),
            }
        }

        Ok(py_responses)
    }
}

/// Umbrust Python Module Definition
#[pymodule]
fn _umbrust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyDocument>()?;
    m.add_class::<PyResponse>()?;
    m.add_class::<PyEngine>()?;
    m.add_function(wrap_pyfunction!(parse_document_native_py, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}

#[pyfunction(name = "parse_html")]
fn parse_document_native_py(html: &str) -> PyResult<PyDocument> {
    PyDocument::new(html)
}
