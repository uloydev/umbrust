use umbrust_spider::export::{ExportFormat, ItemExporter};

#[test]
fn test_item_exporter_xml_and_csv_edge_branches() {
    // 1. XML export with non-string and multiple nested fields
    let items = vec![
        serde_json::json!({
            "title": "Widget",
            "quantity": 100,
            "available": true,
            "rating": 4.8
        }),
        serde_json::json!({
            "title": "Gadget",
            "quantity": 0,
            "available": false,
            "rating": 3.2
        }),
    ];

    let temp_xml = std::env::temp_dir().join(format!("exp_edge_{}.xml", std::process::id()));
    ItemExporter::export_to_file(&items, &temp_xml, ExportFormat::Xml).unwrap();
    let content = std::fs::read_to_string(&temp_xml).unwrap();
    assert!(content.contains("<title>Widget</title>"));
    assert!(content.contains("<quantity>100</quantity>"));
    let _ = std::fs::remove_file(temp_xml);

    // 2. CSV with quotes and commas
    let csv_items = vec![
        serde_json::json!({ "name": "Item \"Special\", Edition", "code": 1234 }),
        serde_json::json!({ "name": "Item Normal", "code": 5678 }),
    ];
    let temp_csv = std::env::temp_dir().join(format!("exp_edge_{}.csv", std::process::id()));
    ItemExporter::export_to_file(&csv_items, &temp_csv, ExportFormat::Csv).unwrap();
    let csv_content = std::fs::read_to_string(&temp_csv).unwrap();
    assert!(csv_content.contains("\"Item \"\"Special\"\", Edition\""));
    let _ = std::fs::remove_file(temp_csv);

    // 3. JSON Lines with multiple items
    let jsonl_items = vec![
        serde_json::json!({ "k": "v1" }),
        serde_json::json!({ "k": "v2" }),
    ];
    let temp_jsonl = std::env::temp_dir().join(format!("exp_edge_{}.jsonl", std::process::id()));
    ItemExporter::export_to_file(&jsonl_items, &temp_jsonl, ExportFormat::JsonLines).unwrap();
    let jsonl_content = std::fs::read_to_string(&temp_jsonl).unwrap();
    assert!(jsonl_content.contains("{\"k\":\"v1\"}\n{\"k\":\"v2\"}\n"));
    let _ = std::fs::remove_file(temp_jsonl);

    // 4. Standard JSON Pretty
    let temp_json = std::env::temp_dir().join(format!("exp_edge_{}.json", std::process::id()));
    ItemExporter::export_to_file(&items, &temp_json, ExportFormat::Json).unwrap();
    assert!(temp_json.exists());
    let _ = std::fs::remove_file(temp_json);
}
