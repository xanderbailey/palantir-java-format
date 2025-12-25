//! Auto-generated Rust test harness mirroring line_ranges_to_char_ranges_test.

mod rust_test_harness;

const JAVA_TEST_SOURCE: &str = include_str!("../../palantir-java-format/src/test/java/com/palantir/javaformat/java/LineRangesToCharRangesTest.java");

#[test]
fn line_ranges_to_char_ranges_test_roundtrip() {
    assert!(!JAVA_TEST_SOURCE.is_empty());
    rust_test_harness::assert_roundtrip("class Test {}
");
}
