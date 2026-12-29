use kafka::client::{Compression, FetchOffset, KafkaClient, RequiredAcks};

#[test]
fn compression_is_comparable() {
    let client = KafkaClient::new(vec![]);
    assert_eq!(client.compression(), Compression::NONE);
}

#[test]
fn fetch_offset_is_comparable() {
    fn assert_eq_impl<T: Eq>() {}
    assert_eq_impl::<FetchOffset>();

    assert_eq!(FetchOffset::Latest, FetchOffset::Latest);
    assert_ne!(FetchOffset::Earliest, FetchOffset::Latest);
    assert_eq!(FetchOffset::ByTime(1), FetchOffset::ByTime(1));
    assert_ne!(FetchOffset::ByTime(1), FetchOffset::ByTime(2));
}

#[test]
fn required_acks_is_comparable() {
    fn assert_eq_impl<T: Eq>() {}
    assert_eq_impl::<RequiredAcks>();

    assert_eq!(RequiredAcks::One, RequiredAcks::One);
    assert_ne!(RequiredAcks::None, RequiredAcks::All);
}
