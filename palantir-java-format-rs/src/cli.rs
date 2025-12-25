use crate::formatter::Formatter;
use crate::line_ranges::{CharacterRange, LineRange, LineRanges};
use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLineOptions {
    files: Vec<String>,
    stdin: bool,
    aosp: bool,
    help: bool,
    lengths: Vec<usize>,
    lines: LineRanges,
    offsets: Vec<usize>,
    in_place: bool,
    version: bool,
    sort_imports: bool,
    remove_unused_imports: bool,
    dry_run: bool,
    set_exit_if_changed: bool,
    reflow_long_strings: bool,
    character_ranges: Vec<CharacterRange>,
    assume_filename: Option<String>,
    output_replacements: bool,
    fix_imports_only: bool,
    palantir_style: bool,
}

impl Default for CommandLineOptions {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            stdin: false,
            aosp: false,
            help: false,
            lengths: Vec::new(),
            lines: LineRanges::default(),
            offsets: Vec::new(),
            in_place: false,
            version: false,
            sort_imports: true,
            remove_unused_imports: true,
            dry_run: false,
            set_exit_if_changed: false,
            reflow_long_strings: true,
            character_ranges: Vec::new(),
            assume_filename: None,
            output_replacements: false,
            fix_imports_only: false,
            palantir_style: false,
        }
    }
}

impl CommandLineOptions {
    pub fn files(&self) -> &[String] {
        &self.files
    }

    pub fn stdin(&self) -> bool {
        self.stdin
    }

    pub fn aosp(&self) -> bool {
        self.aosp
    }

    pub fn help(&self) -> bool {
        self.help
    }

    pub fn lengths(&self) -> &[usize] {
        &self.lengths
    }

    pub fn lines(&self) -> &LineRanges {
        &self.lines
    }

    pub fn offsets(&self) -> &[usize] {
        &self.offsets
    }

    pub fn in_place(&self) -> bool {
        self.in_place
    }

    pub fn version(&self) -> bool {
        self.version
    }

    pub fn sort_imports(&self) -> bool {
        self.sort_imports
    }

    pub fn remove_unused_imports(&self) -> bool {
        self.remove_unused_imports
    }

    pub fn dry_run(&self) -> bool {
        self.dry_run
    }

    pub fn set_exit_if_changed(&self) -> bool {
        self.set_exit_if_changed
    }

    pub fn reflow_long_strings(&self) -> bool {
        self.reflow_long_strings
    }

    pub fn character_ranges(&self) -> &[CharacterRange] {
        &self.character_ranges
    }

    pub fn assume_filename(&self) -> Option<&str> {
        self.assume_filename.as_deref()
    }

    pub fn output_replacements(&self) -> bool {
        self.output_replacements
    }

    pub fn fix_imports_only(&self) -> bool {
        self.fix_imports_only
    }

    pub fn palantir_style(&self) -> bool {
        self.palantir_style
    }
}

#[derive(Debug)]
pub struct UsageError {
    message: String,
}

impl UsageError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

pub struct CommandLineOptionsParser;

impl CommandLineOptionsParser {
    pub fn parse<I, S>(args: I) -> Result<CommandLineOptions, UsageError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let expanded = expand_params_files(args)?;
        let mut options = CommandLineOptions::default();
        let mut iter = expanded.into_iter().peekable();
        while let Some(option) = iter.next() {
            if !option.starts_with('-') {
                options.files.push(option);
                options.files.extend(iter.map(|value| value));
                break;
            }
            let (flag, value) = split_flag_value(&option);
            match flag.as_str() {
                "-i" | "-r" | "-replace" | "--replace" => {
                    options.in_place = true;
                }
                "--lines" | "-lines" | "--line" | "-line" => {
                    let raw = get_value(flag, value, &mut iter)?;
                    parse_line_ranges(&mut options.lines, &raw)?;
                }
                "--character-ranges" | "-character-ranges" | "--character-range" | "-character-range" => {
                    let raw = get_value(flag, value, &mut iter)?;
                    parse_character_ranges(&mut options.character_ranges, &raw)?;
                }
                "--offset" | "-offset" => {
                    options.offsets.push(parse_integer(flag, value, &mut iter)?);
                }
                "--length" | "-length" => {
                    options.lengths.push(parse_integer(flag, value, &mut iter)?);
                }
                "--aosp" | "-aosp" | "-a" => {
                    options.aosp = true;
                }
                "--palantir" | "-palantir" => {
                    options.palantir_style = true;
                }
                "--version" | "-version" | "-v" => {
                    options.version = true;
                }
                "--help" | "-help" | "-h" => {
                    options.help = true;
                }
                "--fix-imports-only" => {
                    options.fix_imports_only = true;
                }
                "--skip-sorting-imports" => {
                    options.sort_imports = false;
                }
                "--skip-removing-unused-imports" => {
                    options.remove_unused_imports = false;
                }
                "--skip-reflowing-long-strings" => {
                    options.reflow_long_strings = false;
                }
                "-" => {
                    options.stdin = true;
                }
                "-n" | "--dry-run" => {
                    options.dry_run = true;
                }
                "--set-exit-if-changed" => {
                    options.set_exit_if_changed = true;
                }
                "-assume-filename" | "--assume-filename" => {
                    let raw = get_value(flag, value, &mut iter)?;
                    options.assume_filename = Some(raw);
                }
                "-output-replacements" | "--output-replacements" => {
                    options.output_replacements = true;
                }
                _ => {
                    return Err(UsageError::new(format!("unexpected flag: {flag}")));
                }
            }
        }
        Ok(options)
    }
}

pub struct Main {
    stdout: Box<dyn Write + Send>,
    stderr: Box<dyn Write + Send>,
}

impl Main {
    pub fn new() -> Self {
        Self {
            stdout: Box::new(std::io::stdout()),
            stderr: Box::new(std::io::stderr()),
        }
    }

    pub fn with_writers(stdout: Box<dyn Write + Send>, stderr: Box<dyn Write + Send>) -> Self {
        Self { stdout, stderr }
    }

    pub fn format<I, S>(&mut self, args: I) -> Result<i32, UsageError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args = args
            .into_iter()
            .map(|value| value.as_ref().to_string_lossy().into_owned())
            .collect::<Vec<String>>();
        let options = CommandLineOptionsParser::parse(args.clone())?;
        if options.help {
            writeln!(self.stderr, "Usage: palantir-java-format [files]")
                .map_err(|err| UsageError::new(format!("Failed to write usage: {err}")))?;
            return Err(UsageError::new("help"));
        }
        if options.version {
            writeln!(self.stderr, "palantir-java-format-rs: Version 0.1.0")
                .map_err(|err| UsageError::new(format!("Failed to write version: {err}")))?;
            return Ok(0);
        }
        let formatter = Formatter::create();
        if options.stdin {
            let mut input = String::new();
            std::io::stdin()
                .read_to_string(&mut input)
                .map_err(|err| UsageError::new(format!("Failed to read stdin: {err}")))?;
            let formatted = formatter
                .format_source(&input)
                .map_err(|err| UsageError::new(err.message()))?;
            self.stdout
                .write_all(formatted.as_bytes())
                .map_err(|err| UsageError::new(format!("Failed to write stdout: {err}")))?;
            return Ok(0);
        }
        if options.files.is_empty() {
            writeln!(self.stderr, "No files provided")
                .map_err(|err| UsageError::new(format!("Failed to write stderr: {err}")))?;
            return Ok(0);
        }
        for path in options.files {
            let content = fs::read_to_string(&path)
                .map_err(|err| UsageError::new(format!("{path}: could not read file: {err}")))?;
            let formatted = formatter
                .format_source(&content)
                .map_err(|err| UsageError::new(err.message()))?;
            if options.in_place {
                fs::write(&path, formatted.as_bytes())
                    .map_err(|err| UsageError::new(format!("{path}: could not write file: {err}")))?;
            } else {
                self.stdout
                    .write_all(formatted.as_bytes())
                    .map_err(|err| UsageError::new(format!("Failed to write stdout: {err}")))?;
            }
        }
        Ok(0)
    }
}

fn split_flag_value(option: &str) -> (String, Option<String>) {
    if let Some((flag, value)) = option.split_once('=') {
        (flag.to_string(), Some(value.to_string()))
    } else {
        (option.to_string(), None)
    }
}

fn get_value<I>(flag: String, value: Option<String>, iter: &mut I) -> Result<String, UsageError>
where
    I: Iterator<Item = String>,
{
    if let Some(value) = value {
        return Ok(value);
    }
    iter.next().ok_or_else(|| {
        UsageError::new(format!("required value was not provided for: {flag}"))
    })
}

fn parse_integer<I>(flag: String, value: Option<String>, iter: &mut I) -> Result<usize, UsageError>
where
    I: Iterator<Item = String>,
{
    let raw = get_value(flag.clone(), value, iter)?;
    raw.parse::<usize>().map_err(|_| {
        UsageError::new(format!("invalid integer value for {flag}: {raw}"))
    })
}

fn parse_line_ranges(line_ranges: &mut LineRanges, raw: &str) -> Result<(), UsageError> {
    for segment in raw.split(',') {
        let values: Vec<&str> = segment.split(':').collect();
        let range = match values.as_slice() {
            [single] => {
                let line = parse_line_index(single)?;
                LineRange::new(line, line + 1)
            }
            [start, end] => {
                let start = parse_line_index(start)?;
                let end = parse_line_index(end)? + 1;
                LineRange::new(start, end)
            }
            _ => {
                return Err(UsageError::new(format!("invalid line range: {segment}")));
            }
        };
        line_ranges.add_range(range)?;
    }
    Ok(())
}

fn parse_line_index(raw: &str) -> Result<usize, UsageError> {
    let parsed = raw
        .parse::<isize>()
        .map_err(|_| UsageError::new(format!("invalid line range: {raw}")))?;
    if parsed <= 0 {
        return Err(UsageError::new(format!("invalid line range: {raw}")));
    }
    Ok((parsed - 1) as usize)
}

fn parse_character_ranges(target: &mut Vec<CharacterRange>, raw: &str) -> Result<(), UsageError> {
    for segment in raw.split(',') {
        let values: Vec<&str> = segment.split(':').collect();
        let range = match values.as_slice() {
            [single] => {
                let value = parse_character_index(single)?;
                CharacterRange::new(value, value)
            }
            [start, end] => {
                let start = parse_character_index(start)?;
                let end = parse_character_index(end)?;
                CharacterRange::new(start, end)
            }
            _ => {
                return Err(UsageError::new(format!("invalid character range: {segment}")));
            }
        };
        target.push(range);
    }
    Ok(())
}

fn parse_character_index(raw: &str) -> Result<usize, UsageError> {
    raw.parse::<usize>()
        .map_err(|_| UsageError::new(format!("invalid character range: {raw}")))
}

fn expand_params_files<I, S>(args: I) -> Result<Vec<String>, UsageError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut expanded = Vec::new();
    for arg in args {
        let arg = arg.as_ref();
        if arg.is_empty() {
            continue;
        }
        if !arg.starts_with('@') {
            expanded.push(arg.to_string());
            continue;
        }
        if arg.starts_with("@@") {
            expanded.push(arg[1..].to_string());
            continue;
        }
        let path = PathBuf::from(&arg[1..]);
        let contents = fs::read_to_string(&path)
            .map_err(|err| UsageError::new(format!("{path:?}: could not read file: {err}")))?;
        let nested = contents
            .split_whitespace()
            .map(|value| value.to_string())
            .collect::<Vec<String>>();
        let nested_expanded = expand_params_files(nested)?;
        expanded.extend(nested_expanded);
    }
    Ok(expanded)
}
