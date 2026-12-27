//! Reading cmdspec documents into [`crate::model`].
//!
//! The filesystem lives here and nowhere else in the library. Callers that
//! have no filesystem -- wasm, a language server holding a buffer -- use
//! [`SourceProvider`] instead.

use std::path::{Path, PathBuf};

use crate::lint::{Diagnostic, Severity};
use crate::model::*;
use crate::node::{self, Node};

/// The fixed top-level keys of a cmdspec document.
const FIXED_KEYS: &[&str] = &[
    "cmdspec",
    "<name>",
    "<meta>",
    "<synopsis>",
    "<desc>",
    "<tip>",
    "<tldr>",
    "<ref>",
];

/// Supplies the text of things a spec points at but does not contain.
///
/// A cmdspec document can `<ref>` another file to pull in extra commands. On
/// a native build that is a file read; in wasm it is nothing at all. Modelling
/// both as one trait means the loader has no `cfg` in it and the wasm default
/// is a three-line impl rather than a second code path.
pub trait SourceProvider {
    /// Return the source text for a reference, or `None` if it cannot be
    /// resolved. Returning `None` is normal and expected: references point at
    /// files that are frequently not shipped alongside the spec.
    fn load(&self, ref_target: &RefTarget) -> Option<String>;
}

/// A reference to another spec fragment, normalized.
///
/// The wire format in existing corpora uses two different URI schemes, and one
/// of them embeds a word from the tool that wrote it. The raw URI is parsed
/// once and discarded: it never reaches `Spec`, so it cannot reach a terminal
/// or a CI log either. Everything user-visible renders through [`RefTarget`]'s
/// `Display`, which always emits `cmdspec://`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefTarget {
    pub module: String,
    pub path: String,
}

impl RefTarget {
    /// Parse a reference URI, accepting both historical schemes.
    ///
    /// Returns `None` for anything unrecognized rather than erroring: an
    /// unparseable reference is a lint finding, not a load failure.
    pub fn parse(uri: &str) -> Option<RefTarget> {
        let rest = uri
            .strip_prefix("cmdspec://")
            .or_else(|| uri.strip_prefix("x-cmd-advise://"))
            .or_else(|| uri.strip_prefix("x-advise://"))?;
        let (module, path) = rest.split_once('/')?;
        if module.is_empty() || path.is_empty() {
            return None;
        }
        Some(RefTarget {
            module: module.to_string(),
            path: path.to_string(),
        })
    }

    /// The scheme the reference was written with, if it is not the current one.
    pub fn legacy_scheme(uri: &str) -> bool {
        uri.starts_with("x-cmd-advise://") || uri.starts_with("x-advise://")
    }
}

impl std::fmt::Display for RefTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "cmdspec://{}/{}", self.module, self.path)
    }
}

/// A provider that resolves nothing.
///
/// The correct provider for wasm, and for any lint run that should not touch
/// the filesystem.
pub struct NoExternal;

impl SourceProvider for NoExternal {
    fn load(&self, _ref_target: &RefTarget) -> Option<String> {
        None
    }
}

/// A provider backed by a directory on disk.
pub struct FsRoot {
    pub root: PathBuf,
}

impl FsRoot {
    pub fn new(root: impl AsRef<Path>) -> FsRoot {
        FsRoot {
            root: root.as_ref().to_path_buf(),
        }
    }
}

impl SourceProvider for FsRoot {
    fn load(&self, ref_target: &RefTarget) -> Option<String> {
        let path = self
            .root
            .join(&ref_target.module)
            .join("adv")
            .join(&ref_target.path);
        std::fs::read_to_string(path).ok()
    }
}

/// A loaded document: the model, plus what was already wrong with it.
#[derive(Debug, Clone, Default)]
pub struct Loaded {
    pub spec: Spec,
    pub diagnostics: Vec<Diagnostic>,
}

impl Loaded {
    fn error(&mut self, code: &'static str, span: Span, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic {
            code,
            severity: Severity::Error,
            span,
            message: message.into(),
        });
    }
}

/// Load a document from text.
pub fn load_text(text: &str) -> Loaded {
    let mut loaded = Loaded::default();

    let document = match node::parse(text) {
        Ok(d) => d,
        Err(e) => {
            loaded.error("CM000", Span::start(), format!("cannot parse the document: {e}"));
            return loaded;
        }
    };
    loaded.spec.decorated = document.decorated;

    let Some(entries) = document.root.as_map() else {
        loaded.error(
            "CM000",
            document.root.span(),
            "the document must be a mapping at the top level",
        );
        return loaded;
    };

    for (key_node, value) in entries {
        let Some(key) = key_node.key_str() else {
            loaded.error("CM018", key_node.span(), "a top-level key must be a string");
            continue;
        };

        match key {
            "cmdspec" => match value.as_str().and_then(|s| s.parse::<i64>().ok()) {
                Some(1) => loaded.spec.version = Some(1),
                Some(other) => {
                    loaded.error(
                        "CM004",
                        value.span(),
                        format!("unsupported cmdspec version {other}; this tool reads version 1"),
                    );
                }
                None => loaded.error("CM004", value.span(), "cmdspec must be a version number"),
            },
            "<name>" => loaded.spec.name = load_text_field(&mut loaded, key_node, value),
            "<synopsis>" => loaded.spec.synopsis = load_text_field(&mut loaded, key_node, value),
            "<desc>" => loaded.spec.desc = load_text_field(&mut loaded, key_node, value),
            "<tip>" => loaded.spec.tip = load_text_field(&mut loaded, key_node, value),
            "<meta>" => loaded.spec.meta = load_meta(&mut loaded, value),
            "<tldr>" => loaded.spec.tldr = load_tldr(&mut loaded, value),
            "<ref>" => loaded.spec.refs = load_refs(&mut loaded, value),
            _ if key.starts_with("<subcmd:") => {
                let category = load_category(&mut loaded, key_node, value);
                loaded.spec.categories.push(category);
            }
            _ => {
                let command = load_command(&mut loaded, key_node, value);
                loaded.spec.commands.push(command);
            }
        }
    }

    loaded
}

fn load_text_field(loaded: &mut Loaded, key: &Node, value: &Node) -> Option<Text> {
    match value {
        Node::Scalar { value: s, span, .. } => Some(Text {
            value: TextValue::One(s.clone()),
            span: *span,
        }),
        Node::Map { entries, .. } => {
            let mut langs = Vec::new();
            for (k, v) in entries {
                let Some(lang) = k.key_str() else {
                    loaded.error("CM006", k.span(), "a language key must be a string");
                    continue;
                };
                let Some(text) = v.as_str() else {
                    loaded.error("CM006", v.span(), "the text of a language must be a string");
                    continue;
                };
                langs.push((lang.to_string(), text.to_string()));
            }
            Some(Text {
                value: TextValue::Many(langs),
                span: value.span(),
            })
        }
        _ => {
            loaded.error(
                "CM006",
                value.span(),
                format!(
                    "{} must be a string or a map of language keys",
                    key.key_str().unwrap_or("<text>")
                ),
            );
            None
        }
    }
}

fn load_meta(loaded: &mut Loaded, value: &Node) -> Option<Meta> {
    let Some(entries) = value.as_map() else {
        loaded.error("CM005", value.span(), "<meta> must be a mapping");
        return None;
    };
    let mut meta = Meta {
        span: value.span(),
        ..Meta::default()
    };
    for (k, v) in entries {
        let Some(key) = k.key_str() else {
            loaded.error("CM005", k.span(), "a meta key must be a string");
            continue;
        };
        match key {
            "version" => meta.version = v.as_str().and_then(|s| s.parse::<i64>().ok()),
            "default-subcmd" => meta.default_subcmd = v.as_str().map(|s| s.to_string()),
            "trailing-option" => match v {
                Node::Scalar { value, .. } => match value.as_str() {
                    "true" => meta.trailing_option = Some(true),
                    "false" => meta.trailing_option = Some(false),
                    _ => loaded.error(
                        "CM005",
                        v.span(),
                        "trailing-option must be true or false",
                    ),
                },
                _ => loaded.error("CM005", v.span(), "trailing-option must be true or false"),
            },
            "subcmd-help" => meta.subcmd_help = v.as_str().map(|s| s.to_string()),
            _ => meta.unknown.push((key.to_string(), k.span())),
        }
    }
    Some(meta)
}

fn load_tldr(loaded: &mut Loaded, value: &Node) -> Vec<TldrEntry> {
    let Some(items) = value.as_seq() else {
        loaded.error("CM019", value.span(), "<tldr> must be a list");
        return Vec::new();
    };
    let mut entries = Vec::new();
    for item in items {
        let Some(fields) = item.as_map() else {
            loaded.error("CM019", item.span(), "a <tldr> entry must be a mapping");
            continue;
        };
        let mut entry = TldrEntry {
            cmd: None,
            texts: Vec::new(),
            span: item.span(),
        };
        for (k, v) in fields {
            let Some(key) = k.key_str() else {
                loaded.error("CM019", k.span(), "a <tldr> key must be a string");
                continue;
            };
            if key == "cmd" {
                entry.cmd = v.as_str().map(|s| s.to_string());
            } else {
                match v.as_str() {
                    Some(text) => entry.texts.push((key.to_string(), text.to_string())),
                    None => loaded.error(
                        "CM019",
                        v.span(),
                        "the text of a <tldr> example must be a string",
                    ),
                }
            }
        }
        entries.push(entry);
    }
    entries
}

fn load_category(loaded: &mut Loaded, key: &Node, value: &Node) -> Category {
    let name = key.key_str().unwrap_or_default().to_string();
    let name = name.trim_start_matches("<subcmd:").trim_end_matches('>').to_string();
    let mut commands = Vec::new();
    match value.as_seq() {
        Some(items) => {
            for item in items {
                match item.as_str() {
                    Some(s) => commands.push(s.to_string()),
                    None => loaded.error(
                        "CM015",
                        item.span(),
                        "a category lists command names, as strings",
                    ),
                }
            }
        }
        None => loaded.error(
            "CM015",
            value.span(),
            "a category must be a list of command names",
        ),
    }
    Category {
        name,
        commands,
        span: key.span(),
    }
}

fn load_refs(loaded: &mut Loaded, value: &Node) -> Vec<RefEntry> {
    let mut refs = Vec::new();
    match value {
        Node::Scalar { value: s, span, .. } => refs.push(RefEntry {
            uri: s.clone(),
            span: *span,
        }),
        Node::Seq { items, .. } => {
            for item in items {
                match item.as_str() {
                    Some(s) => refs.push(RefEntry {
                        uri: s.to_string(),
                        span: item.span(),
                    }),
                    None => loaded.error("CM017", item.span(), "a reference must be a string"),
                }
            }
        }
        _ => loaded.error(
            "CM017",
            value.span(),
            "<ref> must be a URI, or a list of URIs",
        ),
    }
    refs
}

fn load_command(loaded: &mut Loaded, key: &Node, value: &Node) -> Command {
    let raw = key.key_str().unwrap_or_default().to_string();
    let mut names = raw.split('|');
    let name = names.next().unwrap_or_default().to_string();
    let aliases: Vec<String> = names.map(|s| s.to_string()).collect();

    let mut command = Command {
        name,
        aliases,
        desc: None,
        subs: Vec::new(),
        options: Vec::new(),
        args: Vec::new(),
        unknown: Vec::new(),
        span: key.span(),
    };

    let Some(entries) = value.as_map() else {
        loaded.error(
            "CM018",
            value.span(),
            format!("the definition of {raw} must be a mapping"),
        );
        return command;
    };

    for (k, v) in entries {
        let Some(field) = k.key_str() else {
            loaded.error("CM018", k.span(), "a key of a command must be a string");
            continue;
        };
        match field {
            "<desc>" => command.desc = load_text_field(loaded, k, v),
            "sub" => {
                let Some(subs) = v.as_map() else {
                    loaded.error("CM018", v.span(), "sub must be a mapping of commands");
                    continue;
                };
                for (sk, sv) in subs {
                    let sub = load_command(loaded, sk, sv);
                    command.subs.push(sub);
                }
            }
            _ if field.starts_with('-') => {
                let opt = load_option(loaded, k, v);
                command.options.push(opt);
            }
            _ if is_argument(field) => {
                let index: u32 = field
                    .trim_start_matches('<')
                    .trim_end_matches('>')
                    .parse()
                    .unwrap_or(0);
                let mut desc = None;
                let mut exec = None;
                for (ak, av) in v.as_map().unwrap_or(&[]) {
                    match ak.key_str() {
                        Some("<desc>") => desc = load_text_field(loaded, ak, av),
                        Some("<exec>") | Some("<exec:stdout>") => {
                            exec = av.as_str().map(|s| s.to_string())
                        }
                        Some(other) => loaded.error(
                            "CM018",
                            ak.span(),
                            format!("{other} is not a field of an argument"),
                        ),
                        None => loaded.error("CM018", ak.span(), "a key must be a string"),
                    }
                }
                command.args.push(Arg {
                    index,
                    desc,
                    exec,
                    span: k.span(),
                });
            }
            _ => command.unknown.push((field.to_string(), k.span())),
        }
    }

    command
}

fn load_option(loaded: &mut Loaded, key: &Node, value: &Node) -> Opt {
    let raw = key.key_str().unwrap_or_default().to_string();
    let mut names = raw.split('|');
    let first = names.next().unwrap_or_default().to_string();
    let second = names.next().map(|s| s.to_string());
    let (long, short) = match second {
        Some(second) => {
            if first.starts_with("--") {
                (Some(first), Some(second))
            } else {
                (Some(second), Some(first))
            }
        }
        None => {
            if first.starts_with("--") {
                (Some(first), None)
            } else {
                (None, Some(first))
            }
        }
    };

    let mut opt = Opt {
        raw,
        long,
        short,
        desc: None,
        exec: None,
        span: key.span(),
    };

    for (k, v) in value.as_map().unwrap_or(&[]) {
        match k.key_str() {
            Some("<desc>") => opt.desc = load_text_field(loaded, k, v),
            Some("<exec>") | Some("<exec:stdout>") => {
                opt.exec = v.as_str().map(|s| s.to_string());
            }
            Some(other) => loaded.error(
                "CM018",
                k.span(),
                format!("{other} is not a field of an option"),
            ),
            None => loaded.error("CM018", k.span(), "a key must be a string"),
        }
    }

    opt
}

/// Whether a key names a positional argument, e.g. `<1>`.
pub fn is_argument(key: &str) -> bool {
    let Some(inner) = key.strip_prefix('<').and_then(|k| k.strip_suffix('>')) else {
        return false;
    };
    !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit())
}

/// Whether a key is one of the fixed top-level keys.
pub fn is_fixed_key(key: &str) -> bool {
    FIXED_KEYS.contains(&key) || key.starts_with("<subcmd:")
}
