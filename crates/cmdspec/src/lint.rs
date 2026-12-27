//! Checking cmdspec documents against the spec.

use std::collections::HashSet;

use crate::load::{self, Loaded};
use crate::model::*;

/// How much a finding matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Severity {
    /// The file does not conform. Fails the run.
    #[default]
    Error,
    /// Conformance is questionable but the file still works.
    Warn,
    /// Worth knowing, not worth failing over.
    Info,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warn => "warn",
            Severity::Info => "info",
        }
    }

    pub fn parse(s: &str) -> Option<Severity> {
        match s {
            "error" => Some(Severity::Error),
            "warn" => Some(Severity::Warn),
            "info" => Some(Severity::Info),
            _ => None,
        }
    }

    /// Whether a finding at this severity should fail the run.
    pub fn fails(self) -> bool {
        self == Severity::Error
    }
}

/// One finding about one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
}

/// Which dialect a document is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    /// cmdspec proper.
    #[default]
    Cmdspec,
    /// The x-cmd advise profile.
    Advise,
}

impl Profile {
    pub fn parse(s: &str) -> Option<Profile> {
        match s {
            "cmdspec" => Some(Profile::Cmdspec),
            "advise" => Some(Profile::Advise),
            _ => None,
        }
    }

    /// Guess the profile from where the file lives.
    ///
    /// A file under an `adv/` directory belongs to the advise profile. This is
    /// a guess, and `--profile` overrides it.
    pub fn from_path(path: &std::path::Path) -> Profile {
        if path.components().any(|c| c.as_os_str() == "adv") {
            Profile::Advise
        } else {
            Profile::Cmdspec
        }
    }
}

/// Check a document against the spec.
pub fn lint(loaded: &Loaded, profile: Profile) -> Vec<Diagnostic> {
    let mut out = loaded.diagnostics.clone();
    let spec = &loaded.spec;

    if spec.name.is_none() {
        out.push(Diagnostic {
            code: "CM002",
            severity: Severity::Error,
            span: Span::start(),
            message: "the document has no <name>".into(),
        });
    }

    if spec.commands.is_empty() {
        out.push(Diagnostic {
            code: "CM020",
            severity: Severity::Error,
            span: Span::start(),
            message: "the document declares no command".into(),
        });
    }

    // Names, at every level.
    let mut seen_at_level: HashSet<String> = HashSet::new();
    for command in &spec.commands {
        for name in command.names() {
            if !is_valid_command_name(name) {
                out.push(Diagnostic {
                    code: "CM001",
                    severity: Severity::Error,
                    span: command.span,
                    message: format!("{name} is not a valid command name"),
                });
            }
            if !seen_at_level.insert(name.to_string()) {
                out.push(Diagnostic {
                    code: "CM007",
                    severity: Severity::Error,
                    span: command.span,
                    message: format!("{name} is defined twice at this level"),
                });
            }
        }
    }

    for text in [&spec.name, &spec.synopsis, &spec.desc, &spec.tip]
        .into_iter()
        .flatten()
    {
        lint_text(text, &mut out);
    }

    for command in spec.flatten() {
        lint_command(command, &mut out);
    }

    lint_meta(spec, &mut out);
    lint_tldr(spec, &mut out);
    lint_categories(spec, &mut out);
    lint_refs(spec, profile, &mut out);

    if spec.decorated {
        out.push(Diagnostic {
            code: "CM028",
            severity: Severity::Warn,
            span: Span::start(),
            message: "the document uses YAML anchors, aliases or tags; v1 does not define them"
                .into(),
        });
    }

    if profile == Profile::Advise {
        lint_advise(spec, &mut out);
    }

    out.sort_by(|a, b| {
        a.span
            .cmp(&b.span)
            .then_with(|| a.code.cmp(b.code))
            .then_with(|| a.message.cmp(&b.message))
    });
    out
}

fn lint_command(command: &Command, out: &mut Vec<Diagnostic>) {
    match &command.desc {
        None => out.push(Diagnostic {
            code: "CM023",
            severity: Severity::Warn,
            span: command.span,
            message: format!("{} has no <desc>", command.name),
        }),
        Some(desc) => {
            lint_text(desc, out);
            if desc.resolve(Lang::En).map(|t| t.trim().is_empty()) == Some(true) {
                out.push(Diagnostic {
                    code: "CM012",
                    severity: Severity::Error,
                    span: desc.span,
                    message: format!("the <desc> of {} is empty", command.name),
                });
            }
        }
    }

    for (field, span) in &command.unknown {
        out.push(Diagnostic {
            code: "CM018",
            severity: Severity::Error,
            span: *span,
            message: format!("{field} is not a field of a command"),
        });
    }

    // Options.
    let mut longs: HashSet<String> = HashSet::new();
    let mut shorts: HashSet<String> = HashSet::new();
    for opt in &command.options {
        let long_ok = opt
            .long
            .as_ref()
            .map(|l| l.starts_with("--") && l.len() > 2)
            .unwrap_or(true);
        let short_ok = opt
            .short
            .as_ref()
            .map(|s| s.starts_with('-') && s.len() == 2)
            .unwrap_or(true);
        if !long_ok || !short_ok {
            out.push(Diagnostic {
                code: "CM009",
                severity: Severity::Error,
                span: opt.span,
                message: format!("{} is not a valid option name", opt.raw),
            });
        }
        if let Some(long) = &opt.long {
            if !longs.insert(long.clone()) {
                out.push(Diagnostic {
                    code: "CM010",
                    severity: Severity::Error,
                    span: opt.span,
                    message: format!("{long} is defined twice at this level"),
                });
            }
        }
        if let Some(short) = &opt.short {
            if !shorts.insert(short.clone()) {
                out.push(Diagnostic {
                    code: "CM010",
                    severity: Severity::Error,
                    span: opt.span,
                    message: format!("{short} is defined twice at this level"),
                });
            }
        }
        match &opt.desc {
            None => out.push(Diagnostic {
                code: "CM023",
                severity: Severity::Warn,
                span: opt.span,
                message: format!("the option {} has no <desc>", opt.raw),
            }),
            Some(desc) => lint_text(desc, out),
        }
    }

    // Arguments.
    let mut indices: Vec<u32> = command.args.iter().map(|a| a.index).collect();
    indices.sort_unstable();
    let expected: Vec<u32> = (1..=indices.len() as u32).collect();
    if indices != expected {
        out.push(Diagnostic {
            code: "CM011",
            severity: Severity::Error,
            span: command.span,
            message: format!(
                "the arguments of {} are numbered {:?}; they must be 1..{}",
                command.name,
                indices,
                indices.len()
            ),
        });
    }
    for arg in &command.args {
        match &arg.desc {
            None => out.push(Diagnostic {
                code: "CM023",
                severity: Severity::Warn,
                span: arg.span,
                message: format!("the argument <{}> of {} has no <desc>", arg.index, command.name),
            }),
            Some(desc) => lint_text(desc, out),
        }
    }

    if command.options.is_empty() && command.args.is_empty() && command.subs.is_empty() {
        out.push(Diagnostic {
            code: "CM032",
            severity: Severity::Info,
            span: command.span,
            message: format!("{} takes nothing", command.name),
        });
    }
}

fn lint_text(text: &Text, out: &mut Vec<Diagnostic>) {
    match &text.value {
        TextValue::One(_) => {}
        TextValue::Many(entries) => {
            let langs: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
            if !langs.contains(&"en") {
                out.push(Diagnostic {
                    code: "CM013",
                    severity: Severity::Error,
                    span: text.span,
                    message: "the text has no en".into(),
                });
            }
            if !langs.contains(&"cn") && !langs.contains(&"zh") {
                out.push(Diagnostic {
                    code: "CM024",
                    severity: Severity::Warn,
                    span: text.span,
                    message: "the text has no cn".into(),
                });
            }
            for (lang, _) in entries {
                if Lang::parse(lang).is_none() {
                    out.push(Diagnostic {
                        code: "CM027",
                        severity: Severity::Warn,
                        span: text.span,
                        message: format!("{lang} is not a language of this specification"),
                    });
                }
            }
        }
    }
}

fn lint_meta(spec: &Spec, out: &mut Vec<Diagnostic>) {
    let Some(meta) = &spec.meta else {
        return;
    };
    for (key, span) in &meta.unknown {
        out.push(Diagnostic {
            code: "CM005",
            severity: Severity::Error,
            span: *span,
            message: format!("{key} is not a field of <meta>"),
        });
    }
    if let Some(default) = &meta.default_subcmd {
        let known = spec.commands.iter().any(|c| c.names().any(|n| n == default));
        if !known {
            out.push(Diagnostic {
                code: "CM008",
                severity: Severity::Error,
                span: meta.span,
                message: format!("default-subcmd names {default}, which is not a command"),
            });
        }
    }
    if let Some(value) = &meta.subcmd_help {
        if value != "enable" && value != "disable" {
            out.push(Diagnostic {
                code: "CM029",
                severity: Severity::Warn,
                span: meta.span,
                message: format!("subcmd-help is {value}; it must be enable or disable"),
            });
        }
    }
}

fn lint_tldr(spec: &Spec, out: &mut Vec<Diagnostic>) {
    for entry in &spec.tldr {
        if entry.cmd.is_none() {
            out.push(Diagnostic {
                code: "CM014",
                severity: Severity::Error,
                span: entry.span,
                message: "a <tldr> example has no cmd".into(),
            });
        }
        let langs: Vec<&str> = entry.texts.iter().map(|(k, _)| k.as_str()).collect();
        if !langs.contains(&"en") {
            out.push(Diagnostic {
                code: "CM014",
                severity: Severity::Error,
                span: entry.span,
                message: "a <tldr> example has no en".into(),
            });
        }
        if !langs.contains(&"cn") && !langs.contains(&"zh") {
            out.push(Diagnostic {
                code: "CM025",
                severity: Severity::Warn,
                span: entry.span,
                message: "a <tldr> example has no cn".into(),
            });
        }
        for (_, text) in &entry.texts {
            if text.contains(':') {
                out.push(Diagnostic {
                    code: "CM030",
                    severity: Severity::Info,
                    span: entry.span,
                    message: "the text of a <tldr> example contains a colon; quote it".into(),
                });
            }
        }
    }
}

fn lint_categories(spec: &Spec, out: &mut Vec<Diagnostic>) {
    let mut seen: HashSet<String> = HashSet::new();
    let command_names: HashSet<&str> = spec
        .commands
        .iter()
        .flat_map(|c| c.names())
        .collect();

    for category in &spec.categories {
        if !seen.insert(category.name.clone()) {
            out.push(Diagnostic {
                code: "CM016",
                severity: Severity::Error,
                span: category.span,
                message: format!("the category {} is used twice", category.name),
            });
        }
        for name in &category.commands {
            if !command_names.contains(name.as_str()) {
                out.push(Diagnostic {
                    code: "CM015",
                    severity: Severity::Error,
                    span: category.span,
                    message: format!("the category {} lists {name}, which is not a command", category.name),
                });
            }
        }
        if category.commands.len() == command_names.len() && !command_names.is_empty() {
            out.push(Diagnostic {
                code: "CM031",
                severity: Severity::Info,
                span: category.span,
                message: format!("the category {} lists every command", category.name),
            });
        }
    }
}

fn lint_refs(spec: &Spec, profile: Profile, out: &mut Vec<Diagnostic>) {
    for entry in &spec.refs {
        let target = load::RefTarget::parse(&entry.uri);
        if target.is_none() {
            out.push(Diagnostic {
                code: "CM017",
                severity: Severity::Error,
                span: entry.span,
                message: format!("{} is not a reference", entry.uri),
            });
            continue;
        }
        if profile == Profile::Advise {
            if !entry.uri.starts_with("x-cmd-advise://") && !entry.uri.starts_with("x-advise://") {
                out.push(Diagnostic {
                    code: "AP002",
                    severity: Severity::Error,
                    span: entry.span,
                    message: format!(
                        "the advise profile references other modules with x-cmd-advise://, not {}",
                        entry.uri
                    ),
                });
            }
        } else if !entry.uri.starts_with("cmdspec://") {
            out.push(Diagnostic {
                code: "CM026",
                severity: Severity::Warn,
                span: entry.span,
                message: format!("{} is not written with cmdspec://", entry.uri),
            });
        }
    }
}

fn lint_advise(spec: &Spec, out: &mut Vec<Diagnostic>) {
    let mut in_dev: HashSet<&str> = HashSet::new();
    let mut category_of: Vec<(&str, &str)> = Vec::new();
    for category in &spec.categories {
        for name in &category.commands {
            category_of.push((name.as_str(), category.name.as_str()));
            if category.name == "dev" {
                in_dev.insert(name.as_str());
            }
        }
    }

    for command in spec.flatten() {
        if !command.subs.is_empty() {
            out.push(Diagnostic {
                code: "AP001",
                severity: Severity::Error,
                span: command.span,
                message: format!("the advise profile is flat; {} has nested commands", command.name),
            });
        }
        if command.name.ends_with('_') && !in_dev.contains(command.name.as_str()) {
            out.push(Diagnostic {
                code: "AP003",
                severity: Severity::Error,
                span: command.span,
                message: format!(
                    "{} is an internal command and must be listed in <subcmd:dev>",
                    command.name
                ),
            });
        }
    }

    for (name, _) in &category_of {
        let count = category_of.iter().filter(|(n, _)| n == name).count();
        if count > 1 {
            out.push(Diagnostic {
                code: "AP004",
                severity: Severity::Error,
                span: Span::start(),
                message: format!("{name} is listed in more than one category"),
            });
        }
    }
}

/// Whether a name may be used as a command.
pub fn is_valid_command_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    name.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
}
