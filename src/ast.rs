//! Document tree produced by the parser.

use crate::diagnostic::Span;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    pub body: Vec<Block>,
    pub footer: Option<Footer>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading(Heading),
    Paragraph(Vec<Inline>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    /// 1 to 6.
    pub level: u8,
    /// Automatic section number such as `2.1.`.
    pub number: String,
    pub text: String,
    /// True for headings inserted to fill a skipped level (SPEC section 4).
    pub synthetic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Link(Link),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub label: String,
    /// 1-based position of the link in the document. It selects the
    /// reference item with the same number.
    pub index: usize,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footer {
    /// True when the parser added the footer because the document has links.
    pub synthetic: bool,
    pub references: Option<References>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct References {
    pub synthetic: bool,
    pub items: Vec<Reference>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub target: String,
    /// True for the `Undefined Link` items added for undefined links.
    pub synthetic: bool,
    pub span: Span,
}

/// Target of a synthetic reference item (SPEC section 6.2).
pub const UNDEFINED_LINK: &str = "Undefined Link";
/// Text of a synthetic heading (SPEC section 4).
pub const MISSING_LEVEL_TITLE: &str = "Auto Generated Missing Level";
