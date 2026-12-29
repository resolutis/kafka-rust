#![cfg(any(feature = "security-rustls", feature = "security-openssl"))]

use kafka::client::SecurityConfig;

#[test]
fn sasl_config_debug_redacts_password() {
    let cfg = SecurityConfig::new().with_sasl_plain("alice".to_owned(), "s3cret-pw".to_owned());
    let sasl = cfg.sasl_config().unwrap();

    assert_eq!(
        format!("{sasl:?}"),
        r#"SaslConfig { mechanism: "PLAIN", username: "alice", password: "<redacted>" }"#
    );
    assert!(!format!("{sasl:#?}").contains("s3cret-pw"));
    assert!(!format!("{:?}", sasl.clone()).contains("s3cret-pw"));
}
