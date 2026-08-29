# ADR-0006: Raw BoringSSL/JA4 Fingerprint Transport with Optional Pure-Rustls Fallback

## Status
Accepted

## Context
Standard Web PKI clients (like default reqwest/hyper) exhibit rigid TLS ClientHello signatures (cipher suite orders, extension sequencing, GREASE values, and ALPN tokens) that trigger immediate detection on modern Cloudflare, Akamai, and Datadome bot protection systems. Rustls provides high safety and performance but does not expose fine-grained control over raw TLS ClientHello extension ordering or frame injection required for bit-for-bit browser JA3/JA4 mimicry.

## Decision
We implement a dual-engine architecture in `umbrust-net`:
1. **Primary High-Fidelity Anti-Bot Engine**: Direct BoringSSL bindings (`boring` / `boring-sys`) to achieve byte-level JA3/JA4 fingerprint matching (Chrome 128+, Firefox 124+, Safari 17) and HTTP/2 `SETTINGS`/`WINDOW_UPDATE` frame sequencing.
2. **Pure-Rust Fallback Engine**: Keep the `rustls` + `reqwest` transport available for environments where C/C++ compilation toolchains (CMake, Perl, NASM/Clang) are restricted or cross-compilation simplicity is paramount.

## Consequences
- Requires C compiler and CMake dependencies when building the full BoringSSL profile.
- High resilience against L4/L7 TLS fingerprinting engines.
- Maintains zero-cost fallback for pure-Rust container environments.
