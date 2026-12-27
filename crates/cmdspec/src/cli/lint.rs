//! The `cmdspec lint` command.

use std::collections::BTreeMap;
use std::process::ExitCode;

use crate::cli::{Format, LintArgs};
use crate::lint::{lint, Diagnostic, Profile, Severity};
use crate::load::load_text;

/// One finding, with the file it belongs to.
struct Finding {
    file: String,
    diagnostic: Diagnostic,
}

pub fn run(args: &LintArgs) -> ExitCode {
    let mut findings: Vec<Finding> = Vec::new();
    let mut failed = false;

    for path in &args.paths {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("cmdspec: {}: {e}", path.display());
                failed = true;
                continue;
            }
        };

        let profile = args.profile.unwrap_or_else(|| Profile::from_path(path));
        let loaded = load_text(&text);
        let diagnostics = lint(&loaded, profile);

        for diagnostic in diagnostics {
            if diagnostic.severity < args.severity {
                continue;
            }
            if diagnostic.severity.fails() {
                failed = true;
            }
            findings.push(Finding {
                file: path.display().to_string(),
                diagnostic,
            });
        }
    }

    if args.stats {
        print_stats(&findings);
    } else {
        match args.format {
            Format::Text => print_text(&findings),
            Format::Json => print_json(&findings),
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_text(findings: &[Finding]) {
    for finding in findings {
        println!(
            "{}:{}:{}: {} {} {}",
            finding.file,
            finding.diagnostic.span.line,
            finding.diagnostic.span.col,
            finding.diagnostic.severity.as_str(),
            finding.diagnostic.code,
            finding.diagnostic.message
        );
    }
}

fn print_json(findings: &[Finding]) {
    print!("[");
    for (i, finding) in findings.iter().enumerate() {
        if i > 0 {
            print!(",");
        }
        print!(
            "{{\"file\":\"{}\",\"code\":\"{}\",\"severity\":\"{}\",\"line\":{},\"col\":{},\"message\":\"{}\"}}",
            escape(&finding.file),
            finding.diagnostic.code,
            finding.diagnostic.severity.as_str(),
            finding.diagnostic.span.line,
            finding.diagnostic.span.col,
            escape(&finding.diagnostic.message)
        );
    }
    println!("]");
}

fn print_stats(findings: &[Finding]) {
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for finding in findings {
        *counts
            .entry((finding.diagnostic.code, finding.diagnostic.severity.as_str()))
            .or_insert(0) += 1;
    }
    for ((code, severity), count) in counts {
        println!("{severity}\t{code}\t{count}");
    }
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

/// The severities a run may report, lowest first.
pub const SEVERITIES: [Severity; 3] = [Severity::Error, Severity::Warn, Severity::Info];
