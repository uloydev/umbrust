# ADR-0003: Redis Streams and Task Claim Leases for Distributed Coordination

## Status
Accepted

## Context
Simple FIFO queues using Redis lists (`LPUSH`/`RPOP`) lack consumer visibility and crash tolerance. If a worker process crashes mid-task, the in-flight request is lost permanently with no automatic redelivery mechanism.

## Decision
In `umbrust-cluster`, we standardize distributed work coordination on **Redis Streams** (`XADD`, `XREADGROUP`, `XACK`, `XPENDING`, `XCLAIM`).
1. Work items are submitted via `XADD`.
2. Consumer groups read batches atomically via `XREADGROUP`.
3. Workers acknowledge successful extraction via `XACK`.
4. A supervisor routine periodically inspects pending messages (`XPENDING`) and uses `XCLAIM` to reassign tasks from workers that have been unresponsive for more than 60 seconds.

## Consequences
- **Positive**: Guaranteed at-least-once delivery semantics across distributed multi-node clusters.
- **Positive**: Native consumer group load balancing and task observability.
- **Negative**: Requires Redis 5.0+ infrastructure.
