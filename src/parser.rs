//! Line-oriented AML parser with diagnostics and recovery (SPEC section 9).

use crate::ast::*;
use crate::diagnostic::{Code, Diagnostic, Span};

/// Result of parsing: the tree is always present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub document: Document,
    /// Ordered by start position.
    pub diagnostics: Vec<Diagnostic>,
}

impl Parsed {
    /// True when no `error` diagnostic was reported (SPEC section 9.3).
    pub fn is_valid(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.severity() == crate::Severity::Error)
    }
}

/// Parses raw bytes. Invalid UTF-8 is replaced and reported as `E001`.
pub fn parse_bytes(input: &[u8]) -> Parsed {
    let mut diagnostics = Vec::new();
    let text = decode(input, &mut diagnostics);
    run(&text, diagnostics)
}

/// Parses text that is already valid UTF-8.
pub fn parse(input: &str) -> Parsed {
    run(input, Vec::new())
}

fn decode(input: &[u8], diags: &mut Vec<Diagnostic>) -> String {
    let mut out = String::with_capacity(input.len());
    let (mut line, mut col) = (1usize, 1usize);
    for chunk in input.utf8_chunks() {
        for c in chunk.valid().chars() {
            out.push(c);
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        if !chunk.invalid().is_empty() {
            diags.push(Diagnostic {
                code: Code::E001,
                message: "invalid UTF-8 replaced with U+FFFD".into(),
                span: Span::new(line, col, col + 1),
            });
            out.push('\u{FFFD}');
            col += 1;
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    Blank,
    Heading { level: u8, text: &'a str },
    /// Seven or more `#` followed by a space.
    TooManyHashes,
    Other,
}

fn classify(line: &str) -> Kind<'_> {
    if line.trim().is_empty() {
        return Kind::Blank;
    }
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if hashes > 0 && line[hashes..].starts_with(' ') {
        if hashes > 6 {
            return Kind::TooManyHashes;
        }
        let text = line[hashes..].trim();
        if !text.is_empty() {
            return Kind::Heading { level: hashes as u8, text };
        }
    }
    Kind::Other
}

fn is_footer_heading(k: Kind) -> bool {
    matches!(k, Kind::Heading { level: 1, text: "Footer" })
}

fn is_references_heading(k: Kind) -> bool {
    matches!(k, Kind::Heading { level: 2, text: "References" })
}

fn reference_target(line: &str) -> Option<&str> {
    let target = line.strip_prefix("- ")?.trim();
    (!target.is_empty()).then_some(target)
}

struct Parser<'a> {
    lines: Vec<&'a str>,
    diags: Vec<Diagnostic>,
    body: Vec<Block>,
    counters: [u32; 6],
    last_level: u8,
    footer: Option<Footer>,
    footer_seen: bool,
    link_count: usize,
    link_spans: Vec<Span>,
}

fn run(text: &str, diagnostics: Vec<Diagnostic>) -> Parsed {
    let lines = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let mut p = Parser {
        lines,
        diags: diagnostics,
        body: Vec::new(),
        counters: [0; 6],
        last_level: 0,
        footer: None,
        footer_seen: false,
        link_count: 0,
        link_spans: Vec::new(),
    };
    p.parse_lines();
    p.resolve_references();
    p.diags.sort_by_key(|d| d.span.start);
    Parsed {
        document: Document { body: p.body, footer: p.footer },
        diagnostics: p.diags,
    }
}

impl<'a> Parser<'a> {
    fn report(&mut self, code: Code, message: impl Into<String>, span: Span) {
        self.diags.push(Diagnostic { code, message: message.into(), span });
    }

    fn line_span(&self, idx: usize) -> Span {
        Span::line(idx + 1, self.lines[idx].chars().count())
    }

    fn parse_lines(&mut self) {
        let mut i = 0;
        let mut in_footer = false;
        // True while reference items may follow (no blank line since the
        // last item).
        let mut list_open = false;

        while i < self.lines.len() {
            let line = self.lines[i];
            let kind = classify(line);

            if kind == Kind::Blank {
                if in_footer && self.has_items() {
                    list_open = false;
                }
                i += 1;
                continue;
            }

            if in_footer {
                if is_references_heading(kind) {
                    if self.footer.as_ref().is_some_and(|f| f.references.is_some()) {
                        let span = self.line_span(i);
                        self.report(
                            Code::E005,
                            "more than one `## References` in the footer; treated as an ordinary heading",
                            span,
                        );
                        in_footer = false;
                    } else {
                        let span = self.line_span(i);
                        if let Some(f) = self.footer.as_mut() {
                            f.references = Some(References { synthetic: false, items: Vec::new(), span });
                        }
                        list_open = true;
                        i += 1;
                        continue;
                    }
                } else if is_footer_heading(kind) {
                    // Reported as E005 by the body branch below.
                    in_footer = false;
                } else if let (true, Some(target)) = (list_open, reference_target(line)) {
                    let span = self.line_span(i);
                    if let Some(refs) = self.footer.as_mut().and_then(|f| f.references.as_mut()) {
                        refs.items.push(Reference { target: target.to_string(), synthetic: false, span });
                    }
                    i += 1;
                    continue;
                } else {
                    let span = self.line_span(i);
                    self.report(
                        Code::E004,
                        "only `## References` with reference items is allowed in the footer; the footer ends here",
                        span,
                    );
                    in_footer = false;
                }
            }

            // Body.
            match kind {
                Kind::Heading { level: 1, text: "Footer" } if !self.footer_seen => {
                    self.footer_seen = true;
                    self.footer = Some(Footer {
                        synthetic: false,
                        references: None,
                        span: self.line_span(i),
                    });
                    in_footer = true;
                    list_open = false;
                    i += 1;
                }
                Kind::Heading { level, text } => {
                    if is_footer_heading(kind) {
                        let span = self.line_span(i);
                        self.report(
                            Code::E005,
                            "more than one `# Footer`; treated as an ordinary heading",
                            span,
                        );
                    }
                    let span = self.line_span(i);
                    self.add_heading(level, text, span);
                    i += 1;
                }
                _ => i = self.paragraph(i),
            }
        }
    }

    fn has_items(&self) -> bool {
        self.footer
            .as_ref()
            .and_then(|f| f.references.as_ref())
            .is_some_and(|r| !r.items.is_empty())
    }

    fn push_heading(&mut self, level: u8, text: &str, synthetic: bool) {
        let l = level as usize;
        self.counters[l - 1] += 1;
        for c in &mut self.counters[l..] {
            *c = 0;
        }
        let number: Vec<String> = self.counters[..l].iter().map(u32::to_string).collect();
        self.body.push(Block::Heading(Heading {
            level,
            number: format!("{}.", number.join(".")),
            text: text.to_string(),
            synthetic,
        }));
        self.last_level = level;
    }

    fn add_heading(&mut self, level: u8, text: &str, span: Span) {
        if level > self.last_level + 1 {
            self.report(
                Code::W001,
                format!(
                    "heading level {} follows level {}; inserted {} missing level(s)",
                    level,
                    self.last_level,
                    level - self.last_level - 1
                ),
                span,
            );
            for missing in self.last_level + 1..level {
                self.push_heading(missing, MISSING_LEVEL_TITLE, true);
            }
        }
        self.push_heading(level, text, false);
    }

    /// Parses the paragraph starting at line `start`. Returns the next line.
    fn paragraph(&mut self, start: usize) -> usize {
        let mut inlines = InlineBuilder::default();
        let mut i = start;
        while i < self.lines.len() {
            let line = self.lines[i];
            match classify(line) {
                Kind::Blank | Kind::Heading { .. } => break,
                Kind::TooManyHashes => {
                    let span = self.line_span(i);
                    self.report(
                        Code::W004,
                        "more than six `#`; treated as paragraph text",
                        span,
                    );
                }
                Kind::Other => {}
            }
            if i > start {
                inlines.text.push(' ');
            }
            let lead = line.chars().take_while(|c| c.is_whitespace()).count();
            self.inline(line.trim(), i + 1, lead, &mut inlines);
            i += 1;
        }
        self.body.push(Block::Paragraph(inlines.finish()));
        i
    }

    fn inline(&mut self, line: &str, ln: usize, lead: usize, out: &mut InlineBuilder) {
        let chars: Vec<char> = line.chars().collect();
        let mut k = 0;
        while k < chars.len() {
            match chars[k] {
                '\\' => {
                    if let Some(&n) = chars.get(k + 1).filter(|c| matches!(c, '[' | ']' | '\\')) {
                        out.text.push(n);
                        k += 2;
                    } else {
                        out.text.push('\\');
                        k += 1;
                    }
                }
                '[' => match scan_link(&chars, k) {
                    Ok((label, end)) => {
                        out.flush();
                        self.link_count += 1;
                        let span = Span::new(ln, lead + k + 1, lead + end + 2);
                        self.link_spans.push(span);
                        out.inlines.push(Inline::Link(Link {
                            label,
                            index: self.link_count,
                            span,
                        }));
                        k = end + 1;
                    }
                    Err(end) => {
                        self.report(
                            Code::E002,
                            "`[` does not start a valid link; treated as text",
                            Span::new(ln, lead + k + 1, lead + end + 1),
                        );
                        out.text.push('[');
                        k += 1;
                    }
                },
                c => {
                    out.text.push(c);
                    k += 1;
                }
            }
        }
    }

    /// Applies the footer and link rules of SPEC sections 6 and 9.
    fn resolve_references(&mut self) {
        let links = self.link_count;

        if links > 0 && self.footer.is_none() {
            let span = self.end_span();
            self.report(
                Code::E006,
                "document has links but no `# Footer`; added one",
                span,
            );
            self.footer = Some(Footer { synthetic: true, references: None, span });
        }
        if links > 0 && self.footer.as_ref().is_some_and(|f| f.references.is_none()) {
            let footer_span = self.footer.as_ref().map(|f| f.span).unwrap();
            let synthetic_footer = self.footer.as_ref().is_some_and(|f| f.synthetic);
            if !synthetic_footer {
                self.report(
                    Code::E007,
                    "document has links but the footer has no `## References`; added one",
                    footer_span,
                );
            }
            if let Some(f) = self.footer.as_mut() {
                f.references = Some(References { synthetic: true, items: Vec::new(), span: footer_span });
            }
        }

        let Some(refs) = self.footer.as_mut().and_then(|f| f.references.as_mut()) else {
            if links == 0 && self.footer.is_some() {
                let span = self.footer.as_ref().unwrap().span;
                self.report(Code::W003, "footer has no `## References`", span);
            }
            return;
        };

        let declared = refs.items.len();
        let refs_span = refs.span;
        let mut new_diags = Vec::new();
        for k in declared..links {
            refs.items.push(Reference {
                target: UNDEFINED_LINK.to_string(),
                synthetic: true,
                span: self.link_spans[k],
            });
            new_diags.push(Diagnostic {
                code: Code::E003,
                message: format!("link {} has no reference item; using `{UNDEFINED_LINK}`", k + 1),
                span: self.link_spans[k],
            });
        }
        for item in refs.items.iter().skip(links).filter(|i| !i.synthetic) {
            new_diags.push(Diagnostic {
                code: Code::W002,
                message: "reference item is not used by any link".into(),
                span: item.span,
            });
        }
        if links == 0 && declared == 0 {
            new_diags.push(Diagnostic {
                code: Code::W003,
                message: "`## References` has no items".into(),
                span: refs_span,
            });
        }
        self.diags.extend(new_diags);
    }

    /// Position just after the last non-blank line.
    fn end_span(&self) -> Span {
        let idx = self
            .lines
            .iter()
            .rposition(|l| !l.trim().is_empty())
            .unwrap_or(0);
        let len = self.lines[idx].chars().count();
        Span::new(idx + 1, len + 1, len + 1)
    }
}

/// Reads a link starting at `chars[k] == '['`. On success returns the label
/// and the index of the closing `]`. On failure returns the exclusive end
/// index of the offending range.
fn scan_link(chars: &[char], k: usize) -> Result<(String, usize), usize> {
    let mut label = String::new();
    let mut j = k + 1;
    while j < chars.len() {
        match chars[j] {
            '\\' => {
                if let Some(&n) = chars.get(j + 1).filter(|c| matches!(c, '[' | ']' | '\\')) {
                    label.push(n);
                    j += 2;
                } else {
                    label.push('\\');
                    j += 1;
                }
            }
            ']' => {
                return if label.is_empty() { Err(j + 1) } else { Ok((label, j)) };
            }
            '[' => return Err(k + 1),
            c => {
                label.push(c);
                j += 1;
            }
        }
    }
    Err(chars.len())
}

#[derive(Default)]
struct InlineBuilder {
    inlines: Vec<Inline>,
    text: String,
}

impl InlineBuilder {
    fn flush(&mut self) {
        if !self.text.is_empty() {
            self.inlines.push(Inline::Text(std::mem::take(&mut self.text)));
        }
    }

    fn finish(mut self) -> Vec<Inline> {
        self.flush();
        self.inlines
    }
}
