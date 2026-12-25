use aml::{Block, Code, Inline, parse, parse_bytes, to_html};

fn codes(src: &str) -> Vec<Code> {
    parse(src).diagnostics.iter().map(|d| d.code).collect()
}

fn body_html(src: &str) -> String {
    let html = to_html(&parse(src).document);
    html.strip_prefix("<html>\n<head>\n</head>\n<body>\n")
        .and_then(|h| h.strip_suffix("</body>\n</html>\n"))
        .unwrap()
        .to_string()
}

#[test]
fn hello_example_renders_as_specified() {
    let src = include_str!("../examples/hello.aml");
    let parsed = parse(src);
    assert_eq!(parsed.diagnostics, vec![]);
    assert!(parsed.is_valid());
    assert_eq!(
        body_html(src),
        "<h1>1. - First Topic</h1>
<p>First Paragraph</p>
<h2>1.1. - First Subtopic of First Topic</h2>
<p>First Topic Paragraph</p>
<h1>2. - Second Topic</h1>
<h2>2.1. - First Subtopic of Second Topic</h2>
<p>First Topic Paragraph</p>
<h2>2.2. - Second Subtopic of Second Topic</h2>
<p>This should be a <a href=\"./world.aml\">link [1]</a> to a file</p>
<h1>Footer</h1>
<h2>References</h2>
<ol>
<li><a href=\"./world.aml\">./world.aml</a></li>
</ol>
"
    );
}

#[test]
fn full_page_wrapper() {
    let html = to_html(&parse("# A\n").document);
    assert_eq!(
        html,
        "<html>\n<head>\n</head>\n<body>\n<h1>1. - A</h1>\n</body>\n</html>\n"
    );
}

#[test]
fn blank_lines_collapse_and_crlf_is_lf() {
    let a = body_html("# A\n\n\n\nText\n");
    let b = body_html("# A\r\n\r\nText\r\n");
    assert_eq!(a, b);
    assert_eq!(codes("# A\n\n\n\nText\n"), vec![]);
}

#[test]
fn paragraph_lines_join_with_one_space() {
    assert_eq!(body_html("  one\n   two  \nthree\n"), "<p>one two three</p>\n");
}

#[test]
fn numbering_resets_deeper_levels() {
    let h = body_html("# A\n\n## B\n\n## C\n\n# D\n\n## E\n");
    assert!(h.contains("<h2>1.2. - C</h2>"));
    assert!(h.contains("<h1>2. - D</h1>"));
    assert!(h.contains("<h2>2.1. - E</h2>"));
}

#[test]
fn skipped_levels_get_synthetic_headings() {
    let p = parse("# A\n\n### B\n");
    assert_eq!(p.diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(), vec![Code::W001]);
    assert_eq!(
        body_html("# A\n\n### B\n"),
        "<h1>1. - A</h1>\n<h2>1.1. - Auto Generated Missing Level</h2>\n<h3>1.1.1. - B</h3>\n"
    );
    // A document that starts below level 1 also gets filled in.
    assert_eq!(
        body_html("## A\n"),
        "<h1>1. - Auto Generated Missing Level</h1>\n<h2>1.1. - A</h2>\n"
    );
}

#[test]
fn seven_hashes_is_a_paragraph() {
    assert_eq!(codes("####### x\n"), vec![Code::W004]);
    assert_eq!(body_html("####### x\n"), "<p>####### x</p>\n");
    // No space after the hashes: plain paragraph, no diagnostic.
    assert_eq!(codes("#x\n"), vec![]);
}

#[test]
fn list_marker_in_body_is_text() {
    assert_eq!(body_html("- item\n"), "<p>- item</p>\n");
}

#[test]
fn escapes_in_text_and_labels() {
    let p = parse("a \\[b\\] \\\\ \\x\n\n# Footer\n");
    assert_eq!(p.diagnostics.len(), 1); // W003 only
    assert_eq!(body_html("a \\[b\\] \\\\ \\x\n"), "<p>a [b] \\ \\x</p>\n");

    let src = "see [a\\]b]\n\n# Footer\n\n## References\n\n- t\n";
    let p = parse(src);
    assert_eq!(p.diagnostics, vec![]);
    let Block::Paragraph(inl) = &p.document.body[0] else { panic!() };
    let Inline::Link(l) = &inl[1] else { panic!() };
    assert_eq!(l.label, "a]b");
}

#[test]
fn malformed_links_are_text_with_e002() {
    assert_eq!(codes("a [ b\n"), vec![Code::E002]);
    assert_eq!(codes("a [] b\n"), vec![Code::E002]);
    assert_eq!(body_html("a [] b\n"), "<p>a [] b</p>\n");
    // Links do not span lines.
    assert_eq!(codes("a [b\nc]\n"), vec![Code::E002]);
    // Nested: the outer `[` is text, the inner one is a link.
    let p = parse("[a [b] c]\n");
    assert_eq!(p.diagnostics[0].code, Code::E002);
    assert_eq!(p.document.body.len(), 1);
}

#[test]
fn stray_closing_bracket_is_text() {
    assert_eq!(codes("a ] b\n"), vec![]);
}

#[test]
fn links_without_footer() {
    let p = parse("A [x] and [y]\n");
    let c: Vec<_> = p.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(c, vec![Code::E003, Code::E003, Code::E006]);
    assert!(!p.is_valid());
    let f = p.document.footer.unwrap();
    assert!(f.synthetic);
    let items = f.references.unwrap().items;
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|i| i.synthetic && i.target == "Undefined Link"));
    assert_eq!(
        body_html("A [x]\n"),
        "<p>A <a href=\"Undefined Link\">x [1]</a></p>\n<h1>Footer</h1>\n<h2>References</h2>\n<ol>\n<li><a href=\"Undefined Link\">Undefined Link</a></li>\n</ol>\n"
    );
}

#[test]
fn footer_without_references_but_with_links() {
    let c = codes("[x]\n\n# Footer\n");
    // Ordered by position: the link (line 1) comes before the footer (line 3).
    assert_eq!(c, vec![Code::E003, Code::E007]);
}

#[test]
fn fewer_items_than_links() {
    let src = "[a] [b]\n\n# Footer\n\n## References\n\n- one\n";
    let p = parse(src);
    assert_eq!(p.diagnostics.len(), 1);
    assert_eq!(p.diagnostics[0].code, Code::E003);
    let items = p.document.footer.unwrap().references.unwrap().items;
    assert_eq!(items[0].target, "one");
    assert_eq!(items[1].target, "Undefined Link");
}

#[test]
fn unused_items_warn_but_stay() {
    let src = "[a]\n\n# Footer\n\n## References\n\n- one\n- two\n";
    let p = parse(src);
    assert_eq!(p.diagnostics.len(), 1);
    assert_eq!(p.diagnostics[0].code, Code::W002);
    assert_eq!(p.diagnostics[0].span.start.line, 8);
    assert!(p.is_valid());
    assert_eq!(p.document.footer.unwrap().references.unwrap().items.len(), 2);
}

#[test]
fn empty_footer_and_references_warn() {
    assert_eq!(codes("# Footer\n"), vec![Code::W003]);
    assert_eq!(codes("# Footer\n\n## References\n"), vec![Code::W003]);
    assert_eq!(body_html("# Footer\n"), "<h1>Footer</h1>\n");
}

#[test]
fn footer_with_other_content_ends_at_e004() {
    let src = "# A\n\n# Footer\n\nstray text\n\n## References\n\n- x\n";
    let p = parse(src);
    let c: Vec<_> = p.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(c[0], Code::W003);
    assert!(c.contains(&Code::E004));
    // `stray text` is now a body paragraph; the later heading is ordinary and numbered.
    assert!(body_html(src).contains("<p>stray text</p>"));
    assert!(body_html(src).contains("<h2>1.1. - References</h2>"));
}

#[test]
fn non_item_inside_references_ends_footer() {
    let src = "[a]\n\n# Footer\n\n## References\n\n- one\n\ntext after\n";
    let p = parse(src);
    let c: Vec<_> = p.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(c, vec![Code::E004]);
    assert!(body_html(src).contains("<p>text after</p>"));
}

#[test]
fn item_after_blank_line_is_not_a_reference() {
    let src = "[a]\n\n# Footer\n\n## References\n\n- one\n\n- two\n";
    let c = codes(src);
    assert_eq!(c, vec![Code::E004]);
}

#[test]
fn duplicate_footer_and_references_are_ordinary_headings() {
    let src = "# A\n\n# Footer\n\n## References\n\n## References\n\n# Footer\n";
    let p = parse(src);
    let c: Vec<_> = p.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(c.iter().filter(|c| **c == Code::E005).count(), 2);
    let h = body_html(src);
    assert!(h.contains("<h2>1.1. - References</h2>"));
    assert!(h.contains("<h1>2. - Footer</h1>"));
}

#[test]
fn footer_headings_do_not_change_numbering() {
    let src = "# A\n\n# Footer\n\n## References\n\n# B\n";
    assert!(body_html(src).contains("<h1>2. - B</h1>"));
}

#[test]
fn headings_named_footer_elsewhere_are_ordinary() {
    assert_eq!(codes("# A\n\n## Footer\n\n## References\n"), vec![]);
    assert_eq!(codes("# footer\n"), vec![]);
}

#[test]
fn invalid_utf8_is_replaced_with_e001() {
    let p = parse_bytes(b"# A\n\nbad \xFF byte\n");
    assert_eq!(p.diagnostics.len(), 1);
    assert_eq!(p.diagnostics[0].code, Code::E001);
    assert_eq!((p.diagnostics[0].span.start.line, p.diagnostics[0].span.start.column), (3, 5));
    let Block::Paragraph(inl) = &p.document.body[1] else { panic!() };
    assert_eq!(inl, &vec![Inline::Text("bad \u{FFFD} byte".into())]);
}

#[test]
fn html_is_escaped() {
    let src = "# <A&B>\n\nx \"y\" [<l>]\n\n# Footer\n\n## References\n\n- a\"b\n";
    let h = body_html(src);
    assert!(h.contains("<h1>1. - &lt;A&amp;B&gt;</h1>"));
    assert!(h.contains("<a href=\"a&quot;b\">&lt;l&gt; [1]</a>"));
}

#[test]
fn diagnostics_are_ordered_by_position() {
    let p = parse("[a]\n\n####### x\n\n[b] [\n");
    let lines: Vec<_> = p.diagnostics.iter().map(|d| d.span.start).collect();
    let mut sorted = lines.clone();
    sorted.sort();
    assert_eq!(lines, sorted);
}

#[test]
fn link_spans_use_columns_in_characters() {
    let p = parse("  é [x]\n");
    let Block::Paragraph(inl) = &p.document.body[0] else { panic!() };
    let Inline::Link(l) = &inl[1] else { panic!() };
    assert_eq!((l.span.start.line, l.span.start.column, l.span.end.column), (1, 5, 8));
}
