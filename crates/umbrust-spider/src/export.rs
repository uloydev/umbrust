use serde_json::Value;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use umbrust_core::error::UmbrustError;

pub enum ExportFormat {
    Json,
    JsonLines,
    Csv,
    Xml,
}

pub struct ItemExporter;

impl ItemExporter {
    pub fn export_to_file(
        items: &[Value],
        path: &Path,
        format: ExportFormat,
    ) -> Result<(), UmbrustError> {
        let file = File::create(path).map_err(UmbrustError::Io)?;
        let mut writer = BufWriter::new(file);

        match format {
            ExportFormat::Json => {
                serde_json::to_writer_pretty(&mut writer, items).map_err(|e| {
                    UmbrustError::Extraction(umbrust_core::error::ExtractionError::ParseFailed(
                        e.to_string(),
                    ))
                })?;
            }
            ExportFormat::JsonLines => {
                for item in items {
                    serde_json::to_writer(&mut writer, item).map_err(|e| {
                        UmbrustError::Extraction(umbrust_core::error::ExtractionError::ParseFailed(
                            e.to_string(),
                        ))
                    })?;
                    writer.write_all(b"\n").map_err(UmbrustError::Io)?;
                }
            }
            ExportFormat::Csv => {
                if let Some(first) = items.first().and_then(|v| v.as_object()) {
                    let headers: Vec<&String> = first.keys().collect();
                    let header_line = headers
                        .iter()
                        .map(|h| h.as_str())
                        .collect::<Vec<_>>()
                        .join(",");
                    writer
                        .write_all(header_line.as_bytes())
                        .map_err(UmbrustError::Io)?;
                    writer.write_all(b"\n").map_err(UmbrustError::Io)?;

                    for item in items {
                        if let Some(obj) = item.as_object() {
                            let row: Vec<String> = headers
                                .iter()
                                .map(|h| {
                                    obj.get(*h)
                                        .map(|v| match v {
                                            Value::String(s) => {
                                                format!("\"{}\"", s.replace('"', "\"\""))
                                            }
                                            _ => v.to_string(),
                                        })
                                        .unwrap_or_default()
                                })
                                .collect();
                            writer
                                .write_all(row.join(",").as_bytes())
                                .map_err(UmbrustError::Io)?;
                            writer.write_all(b"\n").map_err(UmbrustError::Io)?;
                        }
                    }
                }
            }
            ExportFormat::Xml => {
                writer.write_all(b"<items>\n").map_err(UmbrustError::Io)?;
                for item in items {
                    writer.write_all(b"  <item>\n").map_err(UmbrustError::Io)?;
                    if let Some(obj) = item.as_object() {
                        for (k, v) in obj {
                            // Sanitize XML element tags to valid identifier characters
                            let safe_tag: String = k
                                .chars()
                                .map(|c| {
                                    if c.is_ascii_alphanumeric() || c == '_' {
                                        c
                                    } else {
                                        '_'
                                    }
                                })
                                .collect();

                            let val_str = match v {
                                Value::String(s) => s
                                    .replace('&', "&amp;")
                                    .replace('<', "&lt;")
                                    .replace('>', "&gt;")
                                    .replace('"', "&quot;")
                                    .replace('\'', "&apos;"),
                                _ => v.to_string(),
                            };
                            let line = format!("    <{safe_tag}>{val_str}</{safe_tag}>\n");
                            writer
                                .write_all(line.as_bytes())
                                .map_err(UmbrustError::Io)?;
                        }
                    }
                    writer.write_all(b"  </item>\n").map_err(UmbrustError::Io)?;
                }
                writer.write_all(b"</items>\n").map_err(UmbrustError::Io)?;
            }
        }

        writer.flush().map_err(UmbrustError::Io)?;
        Ok(())
    }
}
