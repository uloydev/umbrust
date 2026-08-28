# Observability & Metrics Runbook

## Overview
Umbrust provides structured JSON telemetry and Prometheus metric exporters to monitor cluster throughput, latency distributions, and browser worker health.

---

## 1. Metric Endpoints & Dashboards

- **Prometheus UI**: `http://localhost:9090`
- **Jaeger Tracing UI**: `http://localhost:16686`
- **Worker Metrics Endpoint**: `http://<node-ip>:9000/metrics`

---

## 2. Core Prometheus Metrics

| Metric Name | Type | Description |
|---|---|---|
| `umbrust_requests_total` | Counter | Total requests completed, partitioned by `status` and `domain`. |
| `umbrust_request_duration_seconds` | Histogram | Request latency distributions from socket connect to body read. |
| `umbrust_browser_rss_bytes` | Gauge | Resident Set Size (RSS) memory in bytes per supervised browser PID. |
| `umbrust_throttle_delay_ms` | Gauge | Active per-domain delay calculated by the EMA AutoThrottle engine. |
| `umbrust_bloom_items_count` | Gauge | Total unique URLs tracked in the deduplication Bloom filter. |

---

## 3. Recommended Alerting Rules

```yaml
groups:
  - name: umbrust_alerts
    rules:
      - alert: HighRateLimit429
        expr: rate(umbrust_requests_total{status="429"}[5m]) > 10
        for: 2m
        labels:
          severity: warning
        annotations:
          summary: "Domain rate limiting detected; verify AutoThrottle backoff."

      - alert: BrowserProcessRSSCeiling
        expr: umbrust_browser_rss_bytes > 750000000
        for: 1m
        labels:
          severity: warning
        annotations:
          summary: "Worker process approaching 750MB RSS limit; supervisor will recycle."
```
