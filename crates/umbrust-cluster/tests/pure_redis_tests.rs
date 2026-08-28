use redis::Value;
use umbrust_cluster::redis_queue::{
    parse_stream_payload, parse_xautoclaim_response, PoisonPolicy, RedisClusterQueueConfig,
};
use umbrust_core::traits::RequestSpec;

#[test]
fn test_parse_stream_payload_valid_and_invalid() {
    let spec = RequestSpec::new("https://example.com/test").with_header("X-Key", "Value");
    let json_bytes = serde_json::to_vec(&spec).unwrap();

    let parsed = parse_stream_payload(&json_bytes).unwrap();
    assert_eq!(parsed.url, "https://example.com/test");
    assert_eq!(parsed.headers.get("X-Key"), Some(&"Value".to_string()));

    let invalid_bytes = b"not-json-payload";
    assert!(parse_stream_payload(invalid_bytes).is_err());
}

#[test]
fn test_parse_xautoclaim_response_comprehensive() {
    let spec = RequestSpec::new("https://example.com/stream");
    let payload_bytes = serde_json::to_vec(&spec).unwrap();

    // 1. Valid entry with payload
    let valid_entry = Value::Bulk(vec![
        Value::Data(b"1700000000000-0".to_vec()),
        Value::Bulk(vec![
            Value::Data(b"payload".to_vec()),
            Value::Data(payload_bytes.clone()),
        ]),
    ]);

    // 2. Corrupt payload entry
    let corrupt_entry = Value::Bulk(vec![
        Value::Data(b"1700000000001-0".to_vec()),
        Value::Bulk(vec![
            Value::Data(b"payload".to_vec()),
            Value::Data(b"corrupt-data".to_vec()),
        ]),
    ]);

    // 3. Missing payload field entry
    let missing_payload_entry = Value::Bulk(vec![
        Value::Data(b"1700000000002-0".to_vec()),
        Value::Bulk(vec![
            Value::Data(b"other_field".to_vec()),
            Value::Data(b"some_value".to_vec()),
        ]),
    ]);

    let raw_claim_res = Value::Bulk(vec![
        Value::Data(b"0-0".to_vec()), // stream cursor
        Value::Bulk(vec![valid_entry, corrupt_entry, missing_payload_entry]),
    ]);

    let parsed = parse_xautoclaim_response(&raw_claim_res);
    assert_eq!(parsed.len(), 3);

    // Assert entry 1: Ok
    assert_eq!(parsed[0].task_id, "1700000000000-0");
    assert!(parsed[0].result.is_ok());

    // Assert entry 2: Err (corrupt)
    assert_eq!(parsed[1].task_id, "1700000000001-0");
    assert!(parsed[1].result.is_err());

    // Assert entry 3: Err (missing payload)
    assert_eq!(parsed[2].task_id, "1700000000002-0");
    assert!(parsed[2].result.is_err());

    // 4. Malformed outer structures
    assert_eq!(parse_xautoclaim_response(&Value::Nil).len(), 0);
    assert_eq!(parse_xautoclaim_response(&Value::Bulk(vec![])).len(), 0);
    assert_eq!(
        parse_xautoclaim_response(&Value::Bulk(vec![Value::Nil, Value::Nil])).len(),
        0
    );
}

#[test]
fn test_redis_cluster_queue_config_builders() {
    let cfg =
        RedisClusterQueueConfig::new("my-group").with_poison_policy(PoisonPolicy::DeadLetter {
            dlq_queue: "my-dlq".to_string(),
        });

    assert_eq!(cfg.consumer_group, "my-group");
    assert_eq!(
        cfg.poison_policy,
        PoisonPolicy::DeadLetter {
            dlq_queue: "my-dlq".to_string()
        }
    );
}
