use kafka::producer::Record;

#[test]
fn record_debug_quotes_topic() {
    let rec = Record::from_key_value("my topic, partition: 9", "k", "v");
    assert_eq!(
        format!("{rec:?}"),
        r#"Record { topic: "my topic, partition: 9", partition: -1, key: "k", value: "v" }"#
    );
}

#[test]
fn record_debug_ordinary_record() {
    let rec = Record::from_value("t", "v").with_partition(3);
    assert_eq!(
        format!("{rec:?}"),
        r#"Record { topic: "t", partition: 3, key: (), value: "v" }"#
    );
}
