//! `kafka::client::TimestampedPartitionOffset`, the type returned by
//! `KafkaClient::list_offsets`, is part of the public API. No broker needed.

use std::collections::HashMap;

use kafka::client::{KafkaClient, TimestampedPartitionOffset};
use kafka::error::Result;

fn latest(xs: &[TimestampedPartitionOffset]) -> Option<i64> {
    xs.iter().map(|x| x.offset).max()
}

#[test]
fn can_be_named_in_a_function_signature() {
    let xs = [
        TimestampedPartitionOffset {
            offset: 20,
            partition: 0,
            time: 1,
        },
        TimestampedPartitionOffset {
            offset: 7,
            partition: 1,
            time: 2,
        },
    ];
    assert_eq!(latest(&xs), Some(20));
    assert_eq!(latest(&[]), None);
}

#[test]
fn can_be_built_and_read_through_public_fields() {
    let x = TimestampedPartitionOffset {
        offset: 20,
        partition: 0,
        time: 1,
    };
    assert_eq!(x.offset, 20);
    assert_eq!(x.partition, 0);
    assert_eq!(x.time, 1);
}

#[test]
fn names_the_return_type_of_list_offsets() {
    // Compile-time check: with no hosts loaded there is nothing to query.
    let mut client = KafkaClient::new(Vec::new());
    let topics: [&str; 0] = [];
    let res: Result<HashMap<String, Vec<TimestampedPartitionOffset>>> =
        client.list_offsets(&topics, kafka::client::FetchOffset::Latest);
    assert!(res.unwrap().is_empty());
}
