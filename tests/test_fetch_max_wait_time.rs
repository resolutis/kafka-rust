use std::time::Duration;

use kafka::client::KafkaClient;

fn stored_wait_time(d: Duration) -> Duration {
    let mut client = KafkaClient::new(vec![]);
    client.set_fetch_max_wait_time(d).unwrap();
    client.fetch_max_wait_time()
}

#[test]
fn sub_millisecond_fetch_max_wait_time_rounds_up() {
    for d in [
        Duration::from_nanos(1),
        Duration::from_micros(900),
        Duration::from_nanos(999_999),
    ] {
        assert_eq!(stored_wait_time(d), Duration::from_millis(1), "{d:?}");
    }
}

#[test]
fn zero_and_whole_millisecond_fetch_max_wait_time_unchanged() {
    assert_eq!(stored_wait_time(Duration::ZERO), Duration::ZERO);
    assert_eq!(
        stored_wait_time(Duration::from_millis(1)),
        Duration::from_millis(1)
    );
    assert_eq!(
        stored_wait_time(Duration::from_micros(1500)),
        Duration::from_millis(1)
    );
}
