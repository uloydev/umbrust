use thiserror::Error;

#[derive(Error, Debug)]
pub enum UmbrustError {
    #[error("Network/Transport failure: {0}")]
    Transport(#[from] TransportError),

    #[error("DOM extraction error: {0}")]
    Extraction(#[from] ExtractionError),

    #[error("Browser runtime failure: {0}")]
    Browser(#[from] BrowserError),

    #[error("Distributed coordinator error: {0}")]
    Cluster(#[from] ClusterError),

    #[error("Spider engine error: {0}")]
    Spider(String),

    #[error("I/O subsystem error: {0}")]
    Io(#[from] std::io::Error),

    #[error("General engine error: {0}")]
    General(String),
}

#[derive(Error, Debug)]
pub enum TransportError {
    #[error("TLS Handshake failure: {0}")]
    TlsHandshakeFailed(String),

    #[error("DoH DNS Resolution failed: {0}")]
    DnsResolutionFailed(String),

    #[error("HTTP/2 Protocol violation: {0}")]
    Http2ProtocolError(String),

    #[error("HTTP Client request failure: {0}")]
    RequestFailed(String),

    #[error("Request timed out after {0:?}")]
    Timeout(std::time::Duration),

    #[error("WAF Bot Challenge encountered (HTTP Status: {0})")]
    ChallengeTriggered(u16),

    #[error("Invalid URL format: {0}")]
    InvalidUrl(String),
}

#[derive(Error, Debug)]
pub enum ExtractionError {
    #[error("Selector '{0}' did not match any nodes in document")]
    NodeNotFound(String),

    #[error("Adaptive relocation similarity score ({actual:.3}) below threshold ({required:.3})")]
    SimilarityThresholdUnmet { actual: f64, required: f64 },

    #[error("Schema contract invariant violated: {0}")]
    SchemaInvariantViolated(String),

    #[error("HTML document parsing failure: {0}")]
    ParseFailed(String),
}

#[derive(Error, Debug)]
pub enum BrowserError {
    #[error("Supervisor terminated worker (PID: {pid}, Reason: {reason})")]
    WorkerRecycled { pid: u32, reason: String },

    #[error("CDP command execution timed out: {method}")]
    CdpTimeout { method: String },

    #[error("CDP execution failure: {0}")]
    CdpError(String),

    #[error("Tab/Worker pool capacity exhausted")]
    PoolExhausted,

    #[error("Browser process launch failure: {0}")]
    LaunchFailed(String),
}

#[derive(Error, Debug)]
pub enum ClusterError {
    #[error("Redis cluster communication failure: {0}")]
    Redis(String),

    #[error("Payload serialization/deserialization failed: {0}")]
    Serialization(String),

    #[error("Bloom filter error: {0}")]
    BloomFilter(String),
}

impl From<serde_json::Error> for ClusterError {
    fn from(err: serde_json::Error) -> Self {
        ClusterError::Serialization(err.to_string())
    }
}
