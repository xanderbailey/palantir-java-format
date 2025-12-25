#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JavaFormatterStyle {
    Aosp,
    Google,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatterOptions {
    style: JavaFormatterStyle,
    reflow_long_strings: bool,
}

impl Default for FormatterOptions {
    fn default() -> Self {
        Self {
            style: JavaFormatterStyle::Google,
            reflow_long_strings: true,
        }
    }
}

impl FormatterOptions {
    pub fn with_style(style: JavaFormatterStyle) -> Self {
        Self {
            style,
            reflow_long_strings: true,
        }
    }

    pub fn style(&self) -> JavaFormatterStyle {
        self.style
    }

    pub fn reflow_long_strings(&self) -> bool {
        self.reflow_long_strings
    }

    pub fn set_reflow_long_strings(mut self, value: bool) -> Self {
        self.reflow_long_strings = value;
        self
    }
}

#[derive(Debug)]
pub struct Formatter {
    options: FormatterOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatterError {
    message: String,
}

impl FormatterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Formatter {
    pub fn create() -> Self {
        Self {
            options: FormatterOptions::default(),
        }
    }

    pub fn with_options(options: FormatterOptions) -> Self {
        Self { options }
    }

    pub fn options(&self) -> &FormatterOptions {
        &self.options
    }

    pub fn format_source(&self, input: &str) -> Result<String, FormatterError> {
        let mut parser = JavaParser::new().map_err(|err| FormatterError::new(err.message()))?;
        parser.parse(input).map_err(|err| FormatterError::new(err.message()))?;
        Ok(input.to_string())
    }
}
use crate::parser::JavaParser;
