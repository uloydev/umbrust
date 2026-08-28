use crate::cdp::CdpController;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};
use umbrust_core::error::BrowserError;

pub struct TurnstileSolver {
    pub max_attempts: usize,
    pub poll_interval: Duration,
}

impl Default for TurnstileSolver {
    fn default() -> Self {
        Self {
            max_attempts: 15,
            poll_interval: Duration::from_millis(500),
        }
    }
}

impl TurnstileSolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Attempts to detect and solve Cloudflare Turnstile or challenge checkbox via CDP emulation
    pub async fn solve_challenge(
        &self,
        cdp: &CdpController,
        timeout: Duration,
    ) -> Result<bool, BrowserError> {
        let start = Instant::now();

        // 1. JS expression to detect Turnstile iframe / shadow root / cf-turnstile container
        let detect_js = r#"
            (() => {
                // Check for turnstile iframe or wrapper
                const iframe = document.querySelector('iframe[src*="cloudflare"], iframe[src*="turnstile"], iframe[src*="challenges.cloudflare.com"]');
                if (iframe) {
                    const rect = iframe.getBoundingClientRect();
                    if (rect.width > 0 && rect.height > 0) {
                        return { found: true, x: rect.left + rect.width / 2, y: rect.top + rect.height / 2, type: 'iframe' };
                    }
                }
                // Check for cf-turnstile or challenge-stage elements
                const cfElem = document.querySelector('.cf-turnstile, #cf-stage, #challenge-stage, #turnstile-wrapper');
                if (cfElem) {
                    const rect = cfElem.getBoundingClientRect();
                    if (rect.width > 0 && rect.height > 0) {
                        return { found: true, x: rect.left + rect.width / 2, y: rect.top + rect.height / 2, type: 'container' };
                    }
                }
                return { found: false, x: 0, y: 0, type: 'none' };
            })()
        "#;

        let is_cleared_js = r#"
            (() => {
                // Check if challenge response input is filled or challenge container cleared
                const tokenInput = document.querySelector('input[name="cf-turnstile-response"], input[name="cf_challenge_response"]');
                if (tokenInput && tokenInput.value && tokenInput.value.length > 10) {
                    return true;
                }
                // Check if challenge stage has disappeared or title indicates success
                const cfElem = document.querySelector('#challenge-running, #challenge-stage');
                if (!cfElem && !document.title.toLowerCase().includes("just a moment")) {
                    return true;
                }
                return false;
            })()
        "#;

        while start.elapsed() < timeout {
            let detect_res = cdp.evaluate_expression(detect_js).await;
            if let Ok(val) = detect_res {
                if val.get("found").and_then(|v| v.as_bool()).unwrap_or(false) {
                    let x = val.get("x").and_then(|v| v.as_f64()).unwrap_or(100.0);
                    let y = val.get("y").and_then(|v| v.as_f64()).unwrap_or(100.0);

                    debug!(
                        x = x,
                        y = y,
                        "Found Turnstile target widget, dispatching synthetic interaction"
                    );

                    // Send humanized mouse movements and click
                    let _ = cdp.dispatch_mouse_click(x, y).await;

                    // Poll for verification clearance
                    for _ in 0..10 {
                        tokio::time::sleep(self.poll_interval).await;
                        if let Ok(cleared) = cdp.evaluate_expression(is_cleared_js).await {
                            if cleared.as_bool().unwrap_or(false) {
                                info!("Turnstile challenge successfully solved and verified");
                                return Ok(true);
                            }
                        }
                    }
                }
            }

            // Check if page already passed without challenge
            if let Ok(cleared) = cdp.evaluate_expression(is_cleared_js).await {
                if cleared.as_bool().unwrap_or(false) {
                    return Ok(true);
                }
            }

            tokio::time::sleep(self.poll_interval).await;
        }

        warn!("Turnstile challenge solver timed out");
        Ok(false)
    }
}
