use crate::simd::compute_vector_distances_simd;
use scraper::{ElementRef, Html};
use serde::{Deserialize, Serialize};
use umbrust_core::error::ExtractionError;
use validator::Validate;

pub trait SchemaContract: for<'de> Deserialize<'de> + Validate + Send + Sync {
    fn validate_raw(raw_text: &str) -> Result<Self, ExtractionError>
    where
        Self: Sized,
    {
        let deserialized: Self = serde_json::from_str(raw_text).map_err(|e| {
            ExtractionError::SchemaInvariantViolated(format!("JSON Deserialization failed: {e}"))
        })?;
        deserialized.validate().map_err(|e| {
            ExtractionError::SchemaInvariantViolated(format!("Schema invariant failed: {e}"))
        })?;
        Ok(deserialized)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementFingerprint {
    pub tag: String,
    pub path_depth: usize,
    pub sibling_index: usize,
    pub text_len: usize,
    pub attributes: Vec<String>,
}

impl ElementFingerprint {
    pub fn to_vector(&self) -> [f32; 4] {
        let tag_hash = (self.tag.len() as f32) % 10.0;
        let depth = (self.path_depth as f32) / 10.0;
        let sibling = (self.sibling_index as f32) / 10.0;
        let text = (self.text_len as f32) / 100.0;
        [tag_hash, depth, sibling, text]
    }

    pub fn distance(&self, other: &ElementFingerprint) -> f64 {
        let tag_penalty = if self.tag.eq_ignore_ascii_case(&other.tag) {
            0.0
        } else {
            0.50
        };
        let depth_delta =
            ((self.path_depth as f64 - other.path_depth as f64).abs() / 10.0).clamp(0.0, 0.20);
        let sibling_delta = ((self.sibling_index as f64 - other.sibling_index as f64).abs() / 10.0)
            .clamp(0.0, 0.15);
        let text_delta =
            ((self.text_len as f64 - other.text_len as f64).abs() / 100.0).clamp(0.0, 0.15);

        let attr_match = if !self.attributes.is_empty() && !other.attributes.is_empty() {
            let shared = self
                .attributes
                .iter()
                .filter(|a| other.attributes.contains(a))
                .count();
            let total = self.attributes.len().max(other.attributes.len());
            1.0 - (shared as f64 / total as f64)
        } else if self.attributes.is_empty() && other.attributes.is_empty() {
            0.0
        } else {
            1.0
        };

        (tag_penalty + depth_delta + sibling_delta + text_delta + (attr_match * 0.15))
            .clamp(0.0, 1.0)
    }

    pub fn similarity(&self, other: &ElementFingerprint) -> f64 {
        1.0 - self.distance(other)
    }
}

pub struct RelocationEngine;

impl RelocationEngine {
    pub fn relocate_and_parse<T: SchemaContract>(
        html: &[u8],
        target_fp: &ElementFingerprint,
        min_similarity: f64,
    ) -> Result<T, ExtractionError> {
        let html_str =
            std::str::from_utf8(html).map_err(|e| ExtractionError::ParseFailed(e.to_string()))?;

        let doc = Html::parse_fragment(html_str);
        let mut candidates = Vec::new();
        let mut node_texts = Vec::new();
        let mut candidate_fps = Vec::new();

        for (idx, elem) in doc
            .root_element()
            .descendants()
            .filter_map(ElementRef::wrap)
            .enumerate()
        {
            let tag_name = elem.value().name().to_string();
            let depth = elem.ancestors().count();
            let inner_text = elem.text().collect::<Vec<_>>().join(" ");
            let attrs: Vec<String> = elem.value().attrs().map(|(k, _)| k.to_string()).collect();

            let candidate_fp = ElementFingerprint {
                tag: tag_name,
                path_depth: depth,
                sibling_index: idx % 10,
                text_len: inner_text.len(),
                attributes: attrs,
            };

            candidates.push(candidate_fp.to_vector());
            node_texts.push(inner_text);
            candidate_fps.push(candidate_fp);
        }

        if candidates.is_empty() {
            return Err(ExtractionError::SimilarityThresholdUnmet {
                actual: 0.0,
                required: min_similarity,
            });
        }

        // SIMD batch distance evaluation
        let target_vec = target_fp.to_vector();
        let mut simd_distances = vec![0.0f32; candidates.len()];
        compute_vector_distances_simd(&target_vec, &candidates, &mut simd_distances);

        let mut best_match: Option<(String, f64)> = None;
        let mut highest_sim: f64 = 0.0;

        for (idx, cand_fp) in candidate_fps.iter().enumerate() {
            // Incorporate fast SIMD distance with precise attribute comparison
            let base_sim = (1.0 - simd_distances[idx] as f64).clamp(0.0, 1.0);
            let attr_penalty = if !target_fp.attributes.is_empty() && !cand_fp.attributes.is_empty()
            {
                let shared = target_fp
                    .attributes
                    .iter()
                    .filter(|a| cand_fp.attributes.contains(a))
                    .count();
                let total = target_fp.attributes.len().max(cand_fp.attributes.len());
                (1.0 - (shared as f64 / total as f64)) * 0.15
            } else if target_fp.attributes.is_empty() && cand_fp.attributes.is_empty() {
                0.0
            } else {
                0.15
            };

            let sim = (base_sim - attr_penalty).clamp(0.0, 1.0);
            if sim > highest_sim {
                highest_sim = sim;
            }

            if sim >= min_similarity {
                match &best_match {
                    Some((_, score)) if sim > *score => {
                        best_match = Some((node_texts[idx].clone(), sim));
                    }
                    None => {
                        best_match = Some((node_texts[idx].clone(), sim));
                    }
                    _ => {}
                }
            }
        }

        match best_match {
            Some((inner_text, score)) => {
                // Rejection guard: enforce schema contract
                T::validate_raw(&inner_text).map_err(|err| {
                    ExtractionError::SchemaInvariantViolated(format!(
                        "Relocated node matched with similarity {score:.2} but violated schema contract: {err}"
                    ))
                })
            }
            None => Err(ExtractionError::SimilarityThresholdUnmet {
                actual: highest_sim,
                required: min_similarity,
            }),
        }
    }
}
