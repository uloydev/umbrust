# ADR 0004: Kubernetes & KEDA Orchestration with Dead-Letter Streams and Two-Tier Deduplication

## Status
Accepted

## Context
As Umbrust scales from single-node instances to distributed multi-node fleets crawling hundreds of millions of URLs, the cluster requires:
1. Elastic horizontal auto-scaling that reacts to stream lag rather than CPU/memory alone.
2. Safe failure isolation so poisoned tasks or broken URLs do not block worker execution loops indefinitely.
3. Network-efficient deduplication across hundreds of worker nodes without saturating central Redis bandwidth.

## Decision
1. **Deployment Architecture**:
   - Deploy Umbrust worker nodes as containerized workloads on Kubernetes.
   - Utilize KEDA (Kubernetes Event-driven Autoscaling) ScaledObjects configured against Redis Stream length (`XINFO STREAM`) and Pending Entries List (PEL) depth to automatically scale worker replica counts.

2. **Fault Handling & Dead-Letter Stream**:
   - Configure a maximum retry threshold (`max_retries = 3`) per task.
   - When a task exceeds retries or encounters an unrecoverable schema violation, write the `RequestSpec`, error code, and timestamp to `umbrust:jobs:dlq`.
   - Acknowledge (`XACK`) and delete the task from the primary stream.

3. **Two-Tier Deduplication**:
   - Tier 1: Local in-memory `FastBloom` filter per worker for instantaneous negative matches.
   - Tier 2: Centralized Redis Bloom filter cluster (`BF.ADD` / `BF.EXISTS`) queried only on local Tier 1 misses.

## Consequences
- **Positive**:
  - Horizontal scaling is purely demand-driven, minimizing cloud resource costs during idle periods.
  - Zero task loss with forensic visibility into broken tasks via the DLQ.
  - Substantial reduction in Redis I/O and latency via local Tier 1 bloom filtering.
- **Negative**:
  - Requires Kubernetes infrastructure and KEDA operator installation.
  - Local Tier 1 filters reset on worker pod restarts (mitigated by authoritative Tier 2 Redis Bloom).
