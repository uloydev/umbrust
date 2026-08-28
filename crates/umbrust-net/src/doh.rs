use std::net::IpAddr;
use std::sync::Arc;
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use trust_dns_resolver::TokioAsyncResolver;
use umbrust_core::error::TransportError;

#[derive(Clone)]
pub struct DohResolver {
    resolver: Arc<TokioAsyncResolver>,
}

impl DohResolver {
    pub fn new_cloudflare_doh() -> Result<Self, TransportError> {
        let resolver =
            TokioAsyncResolver::tokio(ResolverConfig::cloudflare_https(), ResolverOpts::default());
        Ok(Self {
            resolver: Arc::new(resolver),
        })
    }

    pub async fn resolve_ip(&self, host: &str) -> Result<IpAddr, TransportError> {
        let response = self
            .resolver
            .lookup_ip(host)
            .await
            .map_err(|e| TransportError::DnsResolutionFailed(e.to_string()))?;

        // Prefer IPv4 for scraping reliability, fallback to IPv6 if not found
        let mut ipv4_addr = None;
        let mut ipv6_addr = None;

        for ip in response.iter() {
            match ip {
                IpAddr::V4(_) if ipv4_addr.is_none() => ipv4_addr = Some(ip),
                IpAddr::V6(_) if ipv6_addr.is_none() => ipv6_addr = Some(ip),
                _ => {}
            }
        }

        ipv4_addr.or(ipv6_addr).ok_or_else(|| {
            TransportError::DnsResolutionFailed(format!("No IP addresses found for {host}"))
        })
    }
}
