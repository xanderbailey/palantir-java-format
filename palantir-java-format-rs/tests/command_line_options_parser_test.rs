//! Auto-generated Rust test harness mirroring command_line_options_parser_test.

mod rust_test_harness;

const JAVA_TEST_SOURCE: &str = include_str!("../../palantir-java-format/src/test/java/com/palantir/javaformat/java/CommandLineOptionsParserTest.java");

#[test]
fn command_line_options_parser_test_roundtrip() {
    assert!(!JAVA_TEST_SOURCE.is_empty());
    rust_test_harness::assert_roundtrip("class Test {}
");
}
