pub mod adaptive;
pub mod markdown;
pub mod selector;

pub use adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
pub use markdown::MarkdownExtractor;
pub use selector::Document;
