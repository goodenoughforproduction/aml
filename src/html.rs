//! HTML rendering (SPEC section 7).

use crate::ast::{Block, Document, Inline, UNDEFINED_LINK};

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
}

pub fn to_html(doc: &Document) -> String {
    let targets: Vec<&str> = doc
        .footer
        .as_ref()
        .and_then(|f| f.references.as_ref())
        .map(|r| r.items.iter().map(|i| i.target.as_str()).collect())
        .unwrap_or_default();

    let mut out = String::from("<html>\n<head>\n</head>\n<body>\n");
    for block in &doc.body {
        match block {
            Block::Heading(h) => {
                out.push_str(&format!("<h{}>{} - ", h.level, h.number));
                escape(&h.text, &mut out);
                out.push_str(&format!("</h{}>\n", h.level));
            }
            Block::Paragraph(inlines) => {
                out.push_str("<p>");
                for inline in inlines {
                    match inline {
                        Inline::Text(t) => escape(t, &mut out),
                        Inline::Link(l) => {
                            out.push_str("<a href=\"");
                            escape(targets.get(l.index - 1).copied().unwrap_or(UNDEFINED_LINK), &mut out);
                            out.push_str("\">");
                            escape(&l.label, &mut out);
                            out.push_str(&format!(" [{}]</a>", l.index));
                        }
                    }
                }
                out.push_str("</p>\n");
            }
        }
    }
    if let Some(footer) = &doc.footer {
        out.push_str("<h1>Footer</h1>\n");
        if let Some(refs) = &footer.references {
            out.push_str("<h2>References</h2>\n");
            if !refs.items.is_empty() {
                out.push_str("<ol>\n");
                for item in &refs.items {
                    out.push_str("<li><a href=\"");
                    escape(&item.target, &mut out);
                    out.push_str("\">");
                    escape(&item.target, &mut out);
                    out.push_str("</a></li>\n");
                }
                out.push_str("</ol>\n");
            }
        }
    }
    out.push_str("</body>\n</html>\n");
    out
}
