use std::net::IpAddr;
use umbrust_net::doh::DohResolver;

#[tokio::test]
async fn test_doh_resolver_resolve_branches() {
    if let Ok(resolver) = DohResolver::new_cloudflare_doh() {
        // Resolve domain name
        let ip = resolver.resolve_ip("one.one.one.one").await;
        if let Ok(addr) = ip {
            assert!(matches!(addr, IpAddr::V4(_) | IpAddr::V6(_)));
        }

        // Invalid domain error path
        let err_ip = resolver
            .resolve_ip("invalid.domain.that.does.not.exist.test")
            .await;
        assert!(err_ip.is_err());
    }
}
