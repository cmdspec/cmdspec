//! A YAML tree that keeps the position of every node.
//!
//! `yaml-rust2` gives an event stream with a marker per event. This module
//! turns that stream into a tree of [`Node`]s, so that a diagnostic can say
//! which line is wrong instead of only that something is wrong.

use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::Marker;

use crate::model::Span;

/// One node of a YAML document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Scalar {
        value: String,
        span: Span,
        /// The scalar carried an anchor or an explicit tag.
        decorated: bool,
    },
    Seq {
        items: Vec<Node>,
        span: Span,
    },
    Map {
        entries: Vec<(Node, Node)>,
        span: Span,
    },
    Alias {
        span: Span,
    },
}

impl Node {
    pub fn span(&self) -> Span {
        match self {
            Node::Scalar { span, .. } => *span,
            Node::Seq { span, .. } => *span,
            Node::Map { span, .. } => *span,
            Node::Alias { span } => *span,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::Scalar { value, .. } => Some(value),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&[(Node, Node)]> {
        match self {
            Node::Map { entries, .. } => Some(entries),
            _ => None,
        }
    }

    pub fn as_seq(&self) -> Option<&[Node]> {
        match self {
            Node::Seq { items, .. } => Some(items),
            _ => None,
        }
    }

    /// The key of a map entry, when the key is a plain string.
    pub fn key_str(&self) -> Option<&str> {
        self.as_str()
    }
}

/// A parsed document.
#[derive(Debug, Clone)]
pub struct Document {
    pub root: Node,
    /// Whether the document used anchors, aliases or explicit tags.
    pub decorated: bool,
}

/// Parse a YAML document.
///
/// A parse failure is not a lint finding: a file that cannot be parsed cannot
/// be checked. It is returned as an error so the caller can say so.
pub fn parse(text: &str) -> Result<Document, String> {
    let mut events: Vec<(Event, Marker)> = Vec::new();
    {
        struct Collector<'a> {
            events: &'a mut Vec<(Event, Marker)>,
        }
        impl MarkedEventReceiver for Collector<'_> {
            fn on_event(&mut self, ev: Event, mark: Marker) {
                self.events.push((ev, mark));
            }
        }
        let mut collector = Collector {
            events: &mut events,
        };
        let mut parser = Parser::new_from_str(text);
        parser
            .load(&mut collector, true)
            .map_err(|e| format!("{e}"))?;
    }

    let mut cursor = 0usize;
    let mut decorated = false;
    // Skip the stream and document markers: the root is what follows them.
    while let Some((event, _)) = events.get(cursor) {
        match event {
            Event::StreamStart | Event::DocumentStart | Event::Nothing => cursor += 1,
            _ => break,
        }
    }
    let root = parse_node(&events, &mut cursor, &mut decorated)?;

    Ok(Document { root, decorated })
}

fn span_of(mark: &Marker) -> Span {
    Span::from_marker(mark.line(), mark.col())
}

fn parse_node(
    events: &[(Event, Marker)],
    cursor: &mut usize,
    decorated: &mut bool,
) -> Result<Node, String> {
    let Some((event, mark)) = events.get(*cursor).cloned() else {
        return Err("unexpected end of document".into());
    };
    *cursor += 1;

    match event {
        Event::Scalar(value, _style, anchor, tag) => {
            if anchor != 0 || tag.is_some() {
                *decorated = true;
            }
            Ok(Node::Scalar {
                value,
                span: span_of(&mark),
                decorated: anchor != 0 || tag.is_some(),
            })
        }
        Event::Alias(_) => {
            *decorated = true;
            Ok(Node::Alias {
                span: span_of(&mark),
            })
        }
        Event::SequenceStart(anchor, _) => {
            if anchor != 0 {
                *decorated = true;
            }
            let span = span_of(&mark);
            let mut items = Vec::new();
            loop {
                match events.get(*cursor) {
                    Some((Event::SequenceEnd, _)) => {
                        *cursor += 1;
                        break;
                    }
                    None => return Err("unterminated sequence".into()),
                    _ => items.push(parse_node(events, cursor, decorated)?),
                }
            }
            Ok(Node::Seq { items, span })
        }
        Event::MappingStart(anchor, _) => {
            if anchor != 0 {
                *decorated = true;
            }
            let span = span_of(&mark);
            let mut entries = Vec::new();
            loop {
                match events.get(*cursor) {
                    Some((Event::MappingEnd, _)) => {
                        *cursor += 1;
                        break;
                    }
                    None => return Err("unterminated mapping".into()),
                    _ => {
                        let key = parse_node(events, cursor, decorated)?;
                        let value = parse_node(events, cursor, decorated)?;
                        entries.push((key, value));
                    }
                }
            }
            Ok(Node::Map { entries, span })
        }
        other => Err(format!("unexpected event {other:?}")),
    }
}
