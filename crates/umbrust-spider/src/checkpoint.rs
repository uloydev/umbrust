use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use umbrust_core::error::UmbrustError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CrawlCheckpoint {
    pub spider_name: String,
    pub pending_urls: Vec<String>,
    pub visited_urls: HashSet<String>,
    pub items_scraped: usize,
    pub timestamp: i64,
}

impl CrawlCheckpoint {
    pub fn new(spider_name: impl Into<String>) -> Self {
        Self {
            spider_name: spider_name.into(),
            pending_urls: Vec::new(),
            visited_urls: HashSet::new(),
            items_scraped: 0,
            timestamp: chrono::Utc::now().timestamp(),
        }
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), UmbrustError> {
        let dest = path.as_ref();
        let parent = dest.parent().unwrap_or_else(|| Path::new("."));
        let file_name = dest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("checkpoint.json");
        let tmp_path = parent.join(format!(
            "{}.tmp.{}.{}",
            file_name,
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));

        {
            let file = File::create(&tmp_path).map_err(UmbrustError::Io)?;
            let writer = BufWriter::new(file);
            serde_json::to_writer_pretty(writer, self)
                .map_err(|e| UmbrustError::Spider(format!("Failed to write checkpoint: {e}")))?;
        }

        if std::fs::rename(&tmp_path, dest).is_err() {
            std::fs::copy(&tmp_path, dest).map_err(UmbrustError::Io)?;
            let _ = std::fs::remove_file(&tmp_path);
        }
        Ok(())
    }

    pub async fn save_to_file_async(&self, path: PathBuf) -> Result<(), UmbrustError> {
        let cp_clone = self.clone();
        tokio::task::spawn_blocking(move || cp_clone.save_to_file(path))
            .await
            .map_err(|e| {
                UmbrustError::General(format!("Checkpoint async save task panicked: {e}"))
            })?
    }

    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, UmbrustError> {
        let file = File::open(path).map_err(UmbrustError::Io)?;
        let reader = BufReader::new(file);
        let checkpoint: Self = serde_json::from_reader(reader)
            .map_err(|e| UmbrustError::Spider(format!("Failed to read checkpoint: {e}")))?;
        Ok(checkpoint)
    }
}
