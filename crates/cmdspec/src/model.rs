//! The in-memory shape of a cmdspec document.
//!
//! Everything here is plain data derived from the source text. Nothing in this
//! module reads files, spawns processes, or looks at the environment.

/// A source position.
///
/// `yaml-rust2` reports the line 1-based and the column 0-based, so the line
/// is passed through and only the column is shifted. Columns are counted in
/// characters, not bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    pub line: u32,
    pub col: u32,
}

impl Span {
    /// Build from a parser mark.
    pub fn from_marker(line: usize, col: usize) -> Self {
        Span {
            line: (line as u32).max(1),
            col: (col as u32 + 1).max(1),
        }
    }

    /// The span of a whole document, used when a finding has no better place.
    pub fn start() -> Self {
        Span { line: 1, col: 1 }
    }
}

impl Default for Span {
    fn default() -> Self {
        Span::start()
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// Which language a localized field resolves in.
///
/// The corpus has exactly two. Building a general i18n layer for that would
/// be speculative, so this is a two-variant enum rather than a `String`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Cn,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        match s {
            "en" => Some(Lang::En),
            // Both spellings normalize to the same variant, matching the
            // reference implementation's behavior.
            "cn" | "zh" => Some(Lang::Cn),
            _ => None,
        }
    }

    /// The key this language prefers when resolving a localized field.
    pub fn key(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Cn => "cn",
        }
    }
}

/// A text field: either one string, or one string per language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub value: TextValue,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextValue {
    /// The same in every language.
    One(String),
    /// One entry per language key, in document order.
    Many(Vec<(String, String)>),
}

impl Text {
    /// The text for one language, falling back to English.
    pub fn resolve(&self, lang: Lang) -> Option<&str> {
        match &self.value {
            TextValue::One(s) => Some(s.as_str()),
            TextValue::Many(entries) => {
                let wanted = lang.key();
                entries
                    .iter()
                    .find(|(k, _)| k == wanted)
                    .or_else(|| entries.iter().find(|(k, _)| k == "en"))
                    .map(|(_, v)| v.as_str())
            }
        }
    }

    /// The language keys present, in document order.
    pub fn languages(&self) -> Vec<&str> {
        match &self.value {
            TextValue::One(_) => vec!["en"],
            TextValue::Many(entries) => entries.iter().map(|(k, _)| k.as_str()).collect(),
        }
    }
}

/// The `<meta>` block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Meta {
    pub version: Option<i64>,
    pub default_subcmd: Option<String>,
    pub trailing_option: Option<bool>,
    pub subcmd_help: Option<String>,
    pub span: Span,
    /// Keys that are not part of `<meta>`.
    pub unknown: Vec<(String, Span)>,
}

/// One option of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    /// The name as written in the document, e.g. `--json|-j`.
    pub raw: String,
    pub long: Option<String>,
    pub short: Option<String>,
    pub desc: Option<Text>,
    /// The completion command, if the option completes dynamically.
    pub exec: Option<String>,
    pub span: Span,
}

/// One positional argument of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arg {
    /// The 1-based position of the argument.
    pub index: u32,
    pub desc: Option<Text>,
    pub exec: Option<String>,
    pub span: Span,
}

/// One command of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The canonical name, without aliases.
    pub name: String,
    /// The aliases, without the canonical name.
    pub aliases: Vec<String>,
    pub desc: Option<Text>,
    /// The commands nested under this one.
    pub subs: Vec<Command>,
    pub options: Vec<Opt>,
    pub args: Vec<Arg>,
    /// The keys of the definition that are not part of it.
    pub unknown: Vec<(String, Span)>,
    pub span: Span,
}

impl Command {
    /// The canonical name and every alias.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.aliases.iter().map(|s| s.as_str()))
    }

    /// Every command of the tree, this one first.
    pub fn flatten(&self) -> Vec<&Command> {
        let mut out = vec![self];
        for sub in &self.subs {
            out.extend(sub.flatten());
        }
        out
    }
}

/// One example of a `<tldr>` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TldrEntry {
    pub cmd: Option<String>,
    /// The text of the example, per language.
    pub texts: Vec<(String, String)>,
    pub span: Span,
}

/// One `<subcmd:Category>` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub name: String,
    pub commands: Vec<String>,
    pub span: Span,
}

/// One `<ref>` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefEntry {
    pub uri: String,
    pub span: Span,
}

/// A whole cmdspec document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Spec {
    /// The specification version, from the `cmdspec:` key.
    pub version: Option<i64>,
    pub name: Option<Text>,
    pub meta: Option<Meta>,
    pub synopsis: Option<Text>,
    pub desc: Option<Text>,
    pub tip: Option<Text>,
    pub tldr: Vec<TldrEntry>,
    pub categories: Vec<Category>,
    pub refs: Vec<RefEntry>,
    pub commands: Vec<Command>,
    /// Whether the source used anchors, aliases or explicit tags.
    pub decorated: bool,
}

impl Spec {
    /// Every command of the tree, at every level.
    pub fn flatten(&self) -> Vec<&Command> {
        self.commands.iter().flat_map(|c| c.flatten()).collect()
    }
}
