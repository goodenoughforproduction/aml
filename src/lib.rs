//! Parser and renderers for the Alexandria Markup Language (AML).
//!
//! See `SPEC.md` for the language definition. Parsing never fails: it
//! returns a [`Document`] and the list of [`Diagnostic`]s found.

mod ast;
mod diagnostic;
mod html;
mod parser;

pub use ast::*;
pub use diagnostic::{Code, Diagnostic, Position, Severity, Span};
pub use html::to_html;
pub use parser::{Parsed, parse, parse_bytes};
