use umbrust_core::error::{ClusterError, ExtractionError, TransportError, UmbrustError};

#[test]
fn test_all_core_error_formatting() {
    let io_err = UmbrustError::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "file not found",
    ));
    assert!(format!("{io_err}").contains("file not found"));

    let cluster_err = UmbrustError::Cluster(ClusterError::Redis("NOGROUP".to_string()));
    assert!(format!("{cluster_err}").contains("NOGROUP"));

    let spider_err = UmbrustError::Spider("spider failure".to_string());
    assert!(format!("{spider_err}").contains("spider failure"));

    let general_err = UmbrustError::General("general failure".to_string());
    assert!(format!("{general_err}").contains("general failure"));

    let tls_err = UmbrustError::Transport(TransportError::TlsHandshakeFailed(
        "handshake fail".to_string(),
    ));
    assert!(format!("{tls_err}").contains("handshake fail"));

    let dns_err =
        UmbrustError::Transport(TransportError::DnsResolutionFailed("dns fail".to_string()));
    assert!(format!("{dns_err}").contains("dns fail"));

    let h2_err = UmbrustError::Transport(TransportError::Http2ProtocolError("h2 fail".to_string()));
    assert!(format!("{h2_err}").contains("h2 fail"));

    let waf_err = UmbrustError::Transport(TransportError::ChallengeTriggered(403));
    assert!(format!("{waf_err}").contains("403"));

    let sim_err = UmbrustError::Extraction(ExtractionError::SimilarityThresholdUnmet {
        actual: 0.2,
        required: 0.8,
    });
    assert!(format!("{sim_err}").contains("0.200"));
}
