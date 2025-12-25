use palantir_java_format::Formatter;

pub fn assert_roundtrip(input: &str) {
    let formatter = Formatter::create();
    let output = formatter.format_source(input).expect("formatting failed");
    assert_eq!(output, input);
}
