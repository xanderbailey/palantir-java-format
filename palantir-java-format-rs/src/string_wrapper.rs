use crate::formatter::{Formatter, FormatterError};

pub struct StringWrapper;

impl StringWrapper {
    pub fn wrap(
        _line_limit: usize,
        input: &str,
        formatter: &Formatter,
    ) -> Result<String, FormatterError> {
        formatter.format_source(input)
    }
}
