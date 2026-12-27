//! cmdspec — tooling for command declarations.
//!
//! A cmdspec file describes a command tree: which words are subcommands, which
//! are options, which options belong to which level, what they take. This crate
//! reads those files, checks them, and turns them into shell completion.
//!
//! The library is deliberately free of `std::fs`, `std::process`, `std::env`
//! and terminal detection so that it can be compiled to wasm32 and called from
//! JS or Go without shelling out. Everything that needs the outside world
//! arrives through [`load::SourceProvider`].

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The spec version a conforming file should declare.
///
/// Encoded in a path rather than a git tag: adding a command to the corpus
/// does not change the spec, so nothing about the spec needs versioning up.
pub const SCHEMA_URL: &str = "https://cmdspec.org/schema/v1";

pub mod cli;
pub mod lint;
pub mod load;
pub mod model;
pub mod node;
