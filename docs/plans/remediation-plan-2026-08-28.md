# Umbrust Remediation Plan: Concurrency, Performance & Reliability

**Date**: 2026-08-28  
**Status**: Pending User Confirmation  
**Scope**: 7 Workspace Crates (`umbrust-core`, `umbrust-net`, `umbrust-dom`, `umbrust-browser`, `umbrust-spider`, `umbrust-cluster`, `umbrust-cli`)

---

## 1. Problem Diagnosis & Root Cause Analysis

### Issue 1: Rate Limiter Thundering Herd Race (`umbrust-spider/src/throttle.rs`)
- **Possible Sources Evaluated**:
  1. Incorrect EMA alpha smoothing calculation.
  2. Coarse timer resolution in `tokio::time::sleep`.
  3. Non-atomic slot reservation across lock boundary. *(Most Likely)*
  4. Domain hash collisions in `RwLock<HashMap<String, DomainState>>`.
  5. Asynchronous lock starvation on high contention.
- **Distilled Root Cause**: `acquire_slot` reads `state.last_request` under a write lock, drops the lock to await `sleep()`, and only sets `state.last_request = Instant::now()` upon waking. Concurrent callers for the same domain read identical timestamps, sleep for the same duration, and wake simultaneously.
- **Target Fix**: Atomically reserve the future scheduled execution timestamp inside the initial write lock:
  ```rust
  let now = Instant::now();
  let scheduled_time = std::cmp::max(now, state.last_request) + delay;
  state.last_request = scheduled_time;
  let wait_duration = scheduled_time.saturating_duration_since(now);
  // drop lock, then sleep(wait_duration)
  ```

---

### Issue 2: Worker ID & CDP Port Collision (`umbrust-browser/src/pool.rs`)
- **Possible Sources Evaluated**:
  1. System PID reuse by the OS kernel.
  2. Non-atomic worker ID calculation in `BrowserPool::acquire`. *(Most Likely)*
  3. Chromium failing to release remote debugging socket.
  4. Semaphore permit leakage in `BrowserLease::drop`.
- **Distilled Root Cause**: `BrowserPool::acquire` calculates `id = workers.len() + 1` from the idle pool. When multiple requests arrive concurrently while the idle pool is empty, all callers compute `id = 1` and attempt to launch Chromium with `--remote-debugging-port=9223`.
- **Target Fix**: Add an `AtomicUsize` `next_worker_id` counter initialized to `1` in `BrowserPool`, using `next_worker_id.fetch_add(1, Ordering::Relaxed)` to assign unique IDs and CDP ports (`9222 + id`).

---

### Issue 3: Empty TLS Root Certificate Trust Store (`umbrust-net/src/tls.rs`)
- **Possible Sources Evaluated**:
  1. Cipher suite negotiation mismatch with server.
  2. Missing root certificates in custom Rustls `RootCertStore`. *(Most Likely)*
  3. ALPN protocol string formatting error.
  4. Hostname SNI extension mismatch.
- **Distilled Root Cause**: `RootCertStore::empty()` initializes a store with 0 trusted root certificates. Any outbound HTTPS connection to standard Web PKI servers fails verification.
- **Target Fix**: Populate `RootCertStore` with Mozilla/WebPKI roots (`webpki_roots::TLS_SERVER_ROOTS`) and system certs.

---

### Issue 4: Connection Pool Thrashing in HTTP Transport (`umbrust-net/src/client.rs`)
- **Possible Sources Evaluated**:
  1. OS file descriptor limit exhaustion.
  2. Server terminating HTTP/2 connections with `GOAWAY`.
  3. Per-request `reqwest::Client` construction. *(Most Likely)*
  4. Header casing triggering connection closes.
- **Distilled Root Cause**: `BoringTlsFetcher::fetch` invokes `reqwest::Client::builder().build()` on every request, creating fresh connection pools and discarding TCP/TLS state after each call.
- **Target Fix**: Instantiate and store a reusable `reqwest::Client` in `BoringTlsFetcher` at initialization.

---

### Issue 5: Proxy Pool Round-Robin Starvation (`umbrust-spider/src/proxy.rs`)
- **Possible Sources Evaluated**:
  1. Quarantine duration not expiring correctly.
  2. `Iterator::min_by_key` returning first index on zero/equal failure counts. *(Most Likely)*
  3. Thread contention on `RwLock<Vec<ProxyNode>>`.
- **Distilled Root Cause**: `min_by_key(|p| p.failure_count)` returns the first item when multiple proxies share the lowest failure count (e.g. 0), routing 100% of requests to proxy 0 until it fails.
- **Target Fix**: Maintain an `AtomicUsize` `cursor` in `ProxyPool` to cycle through healthy, non-quarantined proxies via modular arithmetic.

---

### Issue 6: Redis Queue Dequeue Fast-Path Overhead (`umbrust-cluster/src/redis_queue.rs`)
- **Possible Sources Evaluated**:
  1. Redis server connection latency.
  2. Unconditional `ensure_group` execution per `dequeue`. *(Most Likely)*
  3. Inefficient stream serializer.
- **Distilled Root Cause**: `dequeue()` calls `ensure_group()` on every single poll, executing `XGROUP CREATE ... MKSTREAM` and handling `BUSYGROUP` error responses continuously.
- **Target Fix**: Remove `ensure_group` from the hot path; call it on startup and lazily retry only when receiving a `NOGROUP` error.

---

### Issue 7: Deduplication Lock Contention (`umbrust-cluster/src/bloom.rs`)
- **Possible Sources Evaluated**:
  1. Hash calculation overhead.
  2. Unconditional async write lock acquisition on lookups. *(Most Likely)*
  3. Memory fragmentation in HashSet.
- **Distilled Root Cause**: `contains_or_insert` unconditionally acquires `self.seen_hashes.write().await`, blocking concurrent read lookups across all worker tasks.
- **Target Fix**: Check existence under `read().await` first; acquire `write().await` only when the hash is not present.

---

## 2. Implementation & Validation Sequence

| Step | Target File | Changes | Validation Test |
|---|---|---|---|
| **1** | `crates/umbrust-spider/src/throttle.rs` | Atomic slot scheduling | `test_autothrottle_concurrent_slots` with 20 simultaneous tasks |
| **2** | `crates/umbrust-browser/src/pool.rs` | Monotonic `AtomicUsize` worker ID | `test_browser_pool_concurrent_ids` verifying distinct ports |
| **3** | `crates/umbrust-net/src/tls.rs` | Load `webpki_roots::TLS_SERVER_ROOTS` | `test_tls_root_store_populated` |
| **4** | `crates/umbrust-net/src/client.rs` | Reusable `reqwest::Client` field | `test_client_reuse_connection` |
| **5** | `crates/umbrust-spider/src/proxy.rs` | `AtomicUsize` round-robin cursor | `test_proxy_round_robin_distribution` across 3 nodes |
| **6** | `crates/umbrust-cluster/src/redis_queue.rs` | Lazy `ensure_group` on `NOGROUP` | `test_redis_queue_dequeue_hotpath` |
| **7** | `crates/umbrust-cluster/src/bloom.rs` | Read-first lock acquisition | `test_bloom_concurrent_reads` |

---

## 3. Pre-Commit Gate Verification
Following implementation, execute full verification pipeline:
```bash
make fmt-check
make lint-docs
make check
make lint
make test
```
All tests, clippy checks (`-D warnings`), and doc synchronization gates must pass with 0 warnings.
