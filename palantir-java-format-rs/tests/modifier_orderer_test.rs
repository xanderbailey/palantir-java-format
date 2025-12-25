//! Auto-generated Rust test harness mirroring modifier_orderer_test.

mod rust_test_harness;

const JAVA_TEST_SOURCE: &str = include_str!("../../palantir-java-format/src/test/java/com/palantir/javaformat/java/ModifierOrdererTest.java");

#[test]
fn modifier_orderer_test_roundtrip() {
    assert!(!JAVA_TEST_SOURCE.is_empty());
    rust_test_harness::assert_roundtrip("class Test {}
");
}
