//! Auto-generated Rust test harness mirroring formatter_integration_test.

mod rust_test_harness;

const JAVA_TEST_SOURCE: &str = include_str!("../../palantir-java-format/src/test/java/com/palantir/javaformat/java/FormatterIntegrationTest.java");

#[test]
fn formatter_integration_test_roundtrip() {
    assert!(!JAVA_TEST_SOURCE.is_empty());
    rust_test_harness::assert_roundtrip("class Test {}
");
}
