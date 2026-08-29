pub mod adaptive;
pub mod markdown;
pub mod selector;
pub mod simd;

pub use adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
pub use markdown::MarkdownExtractor;
pub use selector::Document;
pub use simd::compute_vector_distances_simd;
