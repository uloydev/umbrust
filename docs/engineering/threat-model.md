# Umbrust Anti-Bot Threat Model & Defense Matrix

## 1. Threat Landscape

Modern Web Application Firewalls (Cloudflare, Akamai, DataDome, Kasada, PerimeterX) analyze incoming scraping traffic across multiple layers:
1. **L4/TLS Layer**: JA3/JA4 fingerprints, cipher suite order, elliptic curve parameters, extension order, session ticket behavior.
2. **L7/HTTP Layer**: HTTP/2 frame sequencing (`SETTINGS`, `WINDOW_UPDATE`), header casing and pseudo-header ordering (`:method`, `:authority`, `:scheme`, `:path`), User-Agent / Sec-CH-UA client hints consistency.
3. **Network Layer**: IP reputation, ASN classification (residential vs datacenter), DNS leakage across proxy boundaries.
4. **Behavioral & DOM Layer**: Canvas fingerprinting, WebGL hashes, CDP runtime artifacts (`navigator.webdriver`), mouse trajectory entropy, rate-limiting response patterns.

---

## 2. Umbrust Defense Matrix

| Attack / Detection Vector | WAF Detection Method | Umbrust Defense Architecture | Crate |
|---|---|---|---|
| **TLS Fingerprinting** | JA3/JA4 hash mismatch vs advertised User-Agent | Exact cipher suite list, elliptic curves, and ALPN matching modern browser releases (`Chrome128`, `Firefox124`, `Safari17`). | `umbrust-net` |
| **HTTP/2 Frame Analysis** | Default Go/Node/Python HTTP/2 settings mismatch | Fine-tuned `SETTINGS_HEADER_TABLE_SIZE`, `INITIAL_WINDOW_SIZE`, and stream concurrency limits. | `umbrust-net` |
| **DNS Proxy Leaks** | DNS queries resolved locally reveal crawler host IP | Integrated DNS-over-HTTPS (`DohResolver`) routing queries through encrypted resolvers. | `umbrust-net` |
| **Rate-Limit Triggering** | Fixed crawl frequency exceeds burst limits | Per-domain EMA AutoThrottle with immediate 3x penalty backoff upon receiving HTTP 429/503. | `umbrust-spider` |
| **IP Burn & Blocking** | Repeated requests on burned proxy subnets | Dynamic `ProxyPool` with automatic failure quarantine and healthy node selection. | `umbrust-spider` |
| **CDP Fingerprint Artifacts** | `navigator.webdriver == true`, CDP variable leaks | Headless mode via `--headless=new` with isolated user profile contexts. | `umbrust-browser` |
| **DOM Mutation Poisoning** | Layout redesign causes wrong element extraction | Typed `SchemaContract` validation checks (`validator`). Failed schemas trigger rejection. | `umbrust-dom` |
