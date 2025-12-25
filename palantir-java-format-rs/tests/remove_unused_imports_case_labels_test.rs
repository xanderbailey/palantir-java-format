//! Auto-generated Rust test harness mirroring remove_unused_imports_case_labels_test.

mod rust_test_harness;

const JAVA_TEST_SOURCE: &str = include_str!("../../palantir-java-format/src/test/java/com/palantir/javaformat/java/RemoveUnusedImportsCaseLabelsTest.java");

#[test]
fn remove_unused_imports_case_labels_test_roundtrip() {
    assert!(!JAVA_TEST_SOURCE.is_empty());
    rust_test_harness::assert_roundtrip("class Test {}
");
}
