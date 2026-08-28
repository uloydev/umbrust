# Umbrust Helm Chart

Production-grade Kubernetes deployment chart for the **Umbrust Distributed Web Scraping Engine**.

## Architecture & Components
- **Worker Deployment**: Rust-based worker pool connecting to Redis Streams.
- **KEDA ScaledObject**: Automatically scales worker pods from 1 to 50 based on Redis Streams queue lag / `XPENDING` count.
- **Prometheus ServiceMonitor**: Automatically exposes Prometheus metrics at `:9000/metrics`.

## Installation

```bash
# Lint the chart
helm lint deploy/k8s/umbrust

# Dry-run template generation
helm template umbrust deploy/k8s/umbrust

# Install in Kubernetes cluster
helm install umbrust deploy/k8s/umbrust --namespace umbrust --create-namespace
```
