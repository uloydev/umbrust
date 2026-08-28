use umbrust_core::error::{
    BrowserError, ClusterError, ExtractionError, TransportError, UmbrustError,
};

#[test]
fn test_all_error_conversions_and_from_impls() {
    let json_err = serde_json::from_str::<i32>("invalid").unwrap_err();
    let cluster_err: ClusterError = json_err.into();
    assert!(matches!(cluster_err, ClusterError::Serialization(_)));

    let t_err = TransportError::InvalidUrl("bad://url".to_string());
    let u_err_t: UmbrustError = t_err.into();
    assert!(matches!(u_err_t, UmbrustError::Transport(_)));

    let e_err = ExtractionError::SchemaInvariantViolated("bad schema".to_string());
    let u_err_e: UmbrustError = e_err.into();
    assert!(matches!(u_err_e, UmbrustError::Extraction(_)));

    let b_err = BrowserError::LaunchFailed("failed to launch".to_string());
    let u_err_b: UmbrustError = b_err.into();
    assert!(matches!(u_err_b, UmbrustError::Browser(_)));

    let b_err2 = BrowserError::WorkerRecycled {
        pid: 1234,
        reason: "OOM".to_string(),
    };
    assert!(format!("{b_err2}").contains("1234"));

    let b_err3 = BrowserError::PoolExhausted;
    assert!(format!("{b_err3}").contains("exhausted"));

    let c_err = ClusterError::BloomFilter("bloom full".to_string());
    let u_err_c: UmbrustError = c_err.into();
    assert!(matches!(u_err_c, UmbrustError::Cluster(_)));
}
