use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug)]
struct DomainState {
    alpha: f64,
    target_latency: Duration,
    current_ema: Duration,
    min_delay: Duration,
    max_delay: Duration,
    last_request: Instant,
}

#[derive(Clone)]
pub struct AutoThrottleEngine {
    states: Arc<RwLock<HashMap<String, DomainState>>>,
    target_latency: Duration,
    min_delay: Duration,
    max_delay: Duration,
}

impl AutoThrottleEngine {
    pub fn new(target_latency: Duration, min_delay: Duration, max_delay: Duration) -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            target_latency,
            min_delay,
            max_delay,
        }
    }

    pub async fn acquire_slot(&self, domain: &str) {
        let wait_duration = {
            let mut states = self.states.write();
            let state = states
                .entry(domain.to_string())
                .or_insert_with(|| DomainState {
                    alpha: 0.25,
                    target_latency: self.target_latency,
                    current_ema: self.target_latency,
                    min_delay: self.min_delay,
                    max_delay: self.max_delay,
                    last_request: Instant::now() - self.max_delay,
                });

            let ratio =
                state.current_ema.as_secs_f64() / state.target_latency.as_secs_f64().max(0.001);
            let nominal_delay = (self.min_delay + self.max_delay) / 2;
            let delay = Duration::from_secs_f64(
                (nominal_delay.as_secs_f64() * ratio)
                    .clamp(state.min_delay.as_secs_f64(), state.max_delay.as_secs_f64()),
            );

            let now = Instant::now();
            let scheduled_time = std::cmp::max(now, state.last_request + delay);
            let bounded_time = std::cmp::min(scheduled_time, now + self.max_delay * 3);
            state.last_request = bounded_time;

            bounded_time.saturating_duration_since(now)
        };

        if !wait_duration.is_zero() {
            tokio::time::sleep(wait_duration).await;
        }
    }

    pub fn record_response(&self, domain: &str, latency: Duration, status: u16) {
        let mut states = self.states.write();
        if let Some(state) = states.get_mut(domain) {
            let sample_secs = if status == 429 || status == 503 {
                // 3x penalty multiplier on bot challenge / rate-limit
                latency.as_secs_f64() * 3.0
            } else {
                latency.as_secs_f64()
            };

            let ema = state.current_ema.as_secs_f64();
            let updated = (state.alpha * sample_secs) + ((1.0 - state.alpha) * ema);
            state.current_ema = Duration::from_secs_f64(updated);
        }
    }

    pub fn get_domain_ema(&self, domain: &str) -> Option<Duration> {
        self.states.read().get(domain).map(|s| s.current_ema)
    }
}
