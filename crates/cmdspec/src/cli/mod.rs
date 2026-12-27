//! Command line parsing.
//!
//! Hand-written, deliberately. cmdspec argues that a CLI should not have to
//! adopt a framework to get completion and help, so building cmdspec itself on
//! one would undercut the argument -- and it would put a dependency in the way
//! of compiling the library to wasm32. Four subcommands do not need more than
//! this.

use std::path::PathBuf;
use std::process::ExitCode;

use crate::lint::{Profile, Severity};

pub mod lint;

pub const USAGE: &str = "\
cmdspec — check command declarations

Usage:
    cmdspec lint <path>... [options]
    cmdspec help
    cmdspec version

Options:
    --severity <level>   The lowest severity to report: error, warn, info.
                         Defaults to error.
    --format <format>    text or json. Defaults to text.
    --profile <profile>  cmdspec or advise. Defaults to cmdspec; a file under
                         an adv/ directory is read as advise.
    --stats              Report per-rule hit counts instead of findings.

Run `cmdspec lint --help` for more.
";

/// Everything the command line can say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Lint(LintArgs),
    Help,
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LintArgs {
    pub paths: Vec<PathBuf>,
    /// Lowest severity to report. Defaults to `Error`.
    pub severity: Severity,
    pub format: Format,
    pub profile: Option<Profile>,
    pub baseline: Option<PathBuf>,
    /// Report per-rule hit counts across the whole corpus instead of findings.
    pub stats: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    #[default]
    Text,
    Json,
}

/// What went wrong parsing the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
}

impl ParseError {
    fn new(message: impl Into<String>) -> ParseError {
        ParseError {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// Parse arguments, excluding the program name.
pub fn parse<I, S>(argv: I) -> Result<Command, ParseError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut args = argv.into_iter().map(|s| s.into());
    let Some(first) = args.next() else {
        return Ok(Command::Help);
    };

    match first.as_str() {
        "-V" | "--version" | "version" => Ok(Command::Version),
        "-h" | "--help" | "help" => Ok(Command::Help),
        "lint" => parse_lint(args).map(Command::Lint),
        other => Err(ParseError::new(format!(
            "unknown command {other}; run 'cmdspec help'"
        ))),
    }
}

fn parse_lint<I, S>(args: I) -> Result<LintArgs, ParseError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut out = LintArgs::default();
    let mut args = args.into_iter().map(|s| s.into()).peekable();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--severity" => {
                let value = args.next().ok_or_else(|| {
                    ParseError::new("--severity needs a level: error, warn, info")
                })?;
                out.severity = Severity::parse(&value).ok_or_else(|| {
                    ParseError::new(format!("{value} is not a severity: error, warn, info"))
                })?;
            }
            "--format" => {
                let value = args
                    .next()
                    .ok_or_else(|| ParseError::new("--format needs text or json"))?;
                out.format = match value.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    _ => return Err(ParseError::new(format!("{value} is not a format"))),
                };
            }
            "--profile" => {
                let value = args
                    .next()
                    .ok_or_else(|| ParseError::new("--profile needs cmdspec or advise"))?;
                out.profile = Some(Profile::parse(&value).ok_or_else(|| {
                    ParseError::new(format!("{value} is not a profile: cmdspec, advise"))
                })?);
            }
            "--baseline" => {
                let value = args
                    .next()
                    .ok_or_else(|| ParseError::new("--baseline needs a file"))?;
                out.baseline = Some(PathBuf::from(value));
            }
            "--stats" => out.stats = true,
            "-h" | "--help" => return Err(ParseError::new("lint --help")),
            other if other.starts_with('-') => {
                return Err(ParseError::new(format!("unknown option {other}")))
            }
            other => out.paths.push(PathBuf::from(other)),
        }
    }

    if out.paths.is_empty() {
        return Err(ParseError::new("lint needs at least one path"));
    }

    Ok(out)
}

/// Run the command line.
pub fn run() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse(argv) {
        Ok(Command::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("cmdspec {}", crate::VERSION);
            ExitCode::SUCCESS
        }
        Ok(Command::Lint(args)) => lint::run(&args),
        Err(e) => {
            eprintln!("cmdspec: {e}");
            ExitCode::FAILURE
        }
    }
}
