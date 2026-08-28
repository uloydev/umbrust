use parking_lot::RwLock;
use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct DistributedBloomFilter {
    seen_hashes: Arc<RwLock<HashSet<u64>>>,
    inserted_count: Arc<AtomicUsize>,
    expected_items: usize,
    fp_rate: f64,
    redis_conn: Option<ConnectionManager>,
    redis_key: Option<String>,
}

impl Default for DistributedBloomFilter {
    fn default() -> Self {
        Self::new(1_000_000, 0.001)
    }
}

impl DistributedBloomFilter {
    pub fn new(expected_items: usize, fp_rate: f64) -> Self {
        Self {
            seen_hashes: Arc::new(RwLock::new(HashSet::with_capacity(
                expected_items.min(100_000),
            ))),
            inserted_count: Arc::new(AtomicUsize::new(0)),
            expected_items,
            fp_rate,
            redis_conn: None,
            redis_key: None,
        }
    }

    pub fn with_redis(
        mut self,
        connection: ConnectionManager,
        redis_key: impl Into<String>,
    ) -> Self {
        self.redis_conn = Some(connection);
        self.redis_key = Some(redis_key.into());
        self
    }

    pub fn hash_key(val: &str) -> u64 {
        // Deterministic 64-bit FNV-1a hash for cross-process / cross-node deduplication consistency
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in val.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }

    pub async fn contains_or_insert(&self, url: &str) -> bool {
        let hash = Self::hash_key(url);

        // Tier 1 Fast Path: check local in-memory filter under shared read lock
        {
            let set = self.seen_hashes.read();
            if set.contains(&hash) {
                return true;
            }
        }

        // Tier 2 Distributed Path: if Redis coordination is configured, check central Redis set
        if let (Some(ref conn), Some(ref key)) = (&self.redis_conn, &self.redis_key) {
            let mut c = conn.clone();
            let added: Result<i32, redis::RedisError> = c.sadd(key, hash).await;
            if let Ok(res) = added {
                if res == 0 {
                    // Item was already present on another cluster node; cache locally
                    let mut set = self.seen_hashes.write();
                    set.insert(hash);
                    return true;
                }
            }
        }

        // Update local in-memory tier
        let mut set = self.seen_hashes.write();
        if set.contains(&hash) {
            true
        } else {
            set.insert(hash);
            self.inserted_count.fetch_add(1, Ordering::Relaxed);
            false
        }
    }

    pub fn count(&self) -> usize {
        self.inserted_count.load(Ordering::Relaxed)
    }

    pub fn config(&self) -> (usize, f64) {
        (self.expected_items, self.fp_rate)
    }
}
