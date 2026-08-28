# Cluster Deployment Runbook

## Overview
This runbook describes deploying and managing multi-node Umbrust scraping clusters with Redis Streams coordination.

---

## 1. Local & Development Deployment (Docker Compose)

Start the shared infrastructure services (Redis, Prometheus, Jaeger):

```bash
# Boot infrastructure in background
make up

# Inspect running services
docker compose ps

# Follow Redis and collector logs
make logs
```

---

## 2. Production Kubernetes & KEDA Deployment

### A. KEDA ScaledObject Specification
Workers auto-scale against combined Redis Stream length and Consumer Group PEL depth:

```yaml
apiVersion: keda.sh/v1alpha1
kind: ScaledObject
metadata:
  name: umbrust-worker-scaler
  namespace: umbrust
spec:
  scaleTargetRef:
    name: umbrust-worker-deployment
  minReplicaCount: 2
  maxReplicaCount: 64
  cooldownPeriod: 300
  triggers:
    - type: redis-streams
      metadata:
        address: redis-cluster.internal:6379
        stream: umbrust:jobs:production
        consumerGroup: umbrust:workers:prod
        pendingEntriesCount: "50"
        targetAverageValue: "25"
```

---

## 3. Dead-Letter Queue (DLQ) Management

Inspect and replay failed tasks from the dead-letter stream:

```bash
# Preview first 100 failed tasks in DLQ
umbrust dlq list --queue umbrust:jobs:dlq --limit 100

# Replay tasks back into the production processing queue
umbrust dlq replay --source umbrust:jobs:dlq --target umbrust:jobs:production --batch-size 500
```

---

## 4. Maintenance & Flush Operations

To flush pending tasks and reset queue states:
```bash
make redis-clear
```
