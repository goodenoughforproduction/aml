# Alexandria Markup Language (AML) Specification

Version: 0.1.0-draft
Status: Draft

## 1. Introduction

AML is a lightweight, line-oriented markup language for authoring documents
that Alexandria renders. Its syntax is inspired by Markdown, but its grammar is
smaller and has exactly one parse for any input.

Version 0.1 defines **headings**, **paragraphs**, **links** and an optional
**footer**. Links are reference-style: a link in the text points to an entry
in the `References` subsection of the footer.

The decisions that shaped this draft are in section 11.

### 1.1 Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as described
in RFC 2119. Grammar is written in EBNF (ISO 14977 style).

### 1.2 Non-goals for 0.1

Emphasis, inline code, code blocks, block quotes, front matter, inline
(`[text](url)`) links, images, tables, and custom directives or extensions.

## 2. Files

- File extension: `.aml`.
- Encoding: UTF-8, without a byte order mark.
- Line endings: `LF` or `CRLF`. Parsers MUST treat `CRLF` as `LF`.
- Invalid UTF-8 is a diagnostic (`E001`). Each invalid byte sequence is
  replaced by U+FFFD and parsing continues.

## 3. Document structure

A document is a body followed by an optional footer. The body is a sequence of
blocks separated by blank lines. A *blank line* is a line containing only
spaces and tabs (or nothing). One or more consecutive blank lines are a single
separator. The number of blank lines has no effect on the output and produces
no diagnostic.

```ebnf
document     = { blank-line | block } , [ footer ] ;
block        = heading | paragraph ;

blank-line   = { space | tab } , newline ;
newline      = "\n" ;
space        = " " ;
tab          = "\t" ;
```

## 4. Headings

```ebnf
heading      = hashes , space , heading-text , newline ;
hashes       = "#" | "##" | "###" | "####" | "#####" | "######" ;
heading-text = non-space , { any-char-but-newline } ;
```

- The number of `#` characters is the heading level (1 to 6).
- At least one space MUST separate the `#` run from the text.
- The text is the rest of the line with trailing whitespace removed. It is
  plain text. Headings do not contain links.
- A heading MUST start at column 1. Seven or more `#` is not a heading and is
  parsed as a paragraph (`W004`).
- The line `# Footer` starts the footer (section 6) and is not an ordinary
  heading.
- A heading MAY skip levels. When a level `n` heading follows a heading of
  level `m` (or starts the document, with `m = 0`) and `n > m + 1`, the parser
  MUST insert one synthetic heading for each missing level `m+1` to `n-1`, in
  order, immediately before the heading, and report `W001`. Each synthetic
  heading has the text `Auto Generated Missing Level` and is numbered like any
  other heading (section 4.1). Example: `# A` followed by `### B` is read as
  `# A`, `## Auto Generated Missing Level`, `### B`, numbered `1.`, `1.1.`,
  `1.1.1.`.

### 4.1 Section numbers

Headings are numbered automatically. Authors MUST NOT write numbers in
heading text.

- Each level keeps a counter. A heading increments the counter of its level
  and resets the counters of all deeper levels.
- The section number is the counters of levels 1 to `n`, joined by `.` with a
  trailing `.`. Examples: `1.`, `2.1.`, `2.1.3.`.
- The footer headings (`Footer` and `References`, section 6) are not numbered
  and do not change any counter.

## 5. Paragraphs

```ebnf
paragraph      = paragraph-line , { paragraph-line } ;
paragraph-line = ( inline-text | link ) , { inline-text | link } , newline ;
```

- A paragraph is one or more consecutive non-blank lines that are not
  headings and not part of the footer.
- Line breaks inside a paragraph are soft breaks. Renderers join the lines with
  a single space.
- A paragraph ends at a blank line or at a line that starts a heading.
- Leading and trailing whitespace of the paragraph is removed.
- A line starting with `- ` in the body is ordinary paragraph text.

### 5.1 Inline content

Inline content is text and links. Nothing else is recognized.

- The characters `\`, `[` and `]` are special. A backslash escapes the next
  character: `\[`, `\]` and `\\` produce the literal character. A backslash
  before any other character is a literal backslash.
- An unescaped `]` that does not close a link is literal text and produces no
  diagnostic.
- An unescaped `[` that does not form a valid link (section 5.2) is a
  diagnostic (`E002`) and is treated as literal text. Use `\[` for a literal
  bracket.

### 5.2 Link syntax

```ebnf
link         = "[" , label , "]" ;
label        = label-char , { label-char } ;
label-char   = escaped | ? any character except "[", "]", "\" and newline ? ;
escaped      = "\" , ? any character ? ;
```

- The label MUST NOT be empty.
- Links MUST NOT nest and MUST NOT span lines.
- Links appear only in paragraphs.

## 6. Footer

The footer is optional. When present, it holds document metadata that is not
part of the main text. In 0.1 the only thing a footer can contain is the
`References` subsection.

```ebnf
footer          = "# Footer" , newline , { blank-line } , [ references ] ;
references      = "## References" , newline , { blank-line } ,
                  reference-list , { blank-line } ;
reference-list  = reference-item , { reference-item } ;
reference-item  = "- " , target , newline ;
target          = non-space , { any-char-but-newline } ;
```

- The footer starts at a level-1 heading whose text is exactly `Footer`
  (case-sensitive). The footer MUST be the last part of the document.
- A document MUST contain at most one footer.
- The footer MUST contain no blocks other than the `## References`
  subsection. The `## References` heading is matched exactly
  (case-sensitive), and a footer MUST contain at most one.
- `Footer` and `References` as headings at any other level or position are
  ordinary headings.
- If the document contains at least one link, the document MUST contain a
  footer, and the footer MUST contain a `## References` subsection.
  Section 9 defines what the parser does when this is not so.
- The target is a relative or absolute path or URL. Its meaning is not
  interpreted by the parser. Trailing whitespace is removed.

### 6.1 Resolution

Links are matched to reference items by position.

1. Number the links in the document from 1, in order of appearance
   (`[1]` is the first link, and so on).
2. Link `k` points to reference item `k`.
3. The number of links SHOULD equal the number of reference items.

The label is not compared with the target. Using the same label twice creates
two links, and each needs its own reference item.

### 6.2 Undefined links

A link with no reference item (fewer items than links, or no `References`
subsection) is an *undefined link*. The parser MUST add a synthetic reference
item for it, with the target `Undefined Link`, at the position that item `k`
would have had. Synthetic items are added to the end of the list, in link
order. The parser reports `E003` for each one.

## 7. Rendering to HTML (reference behavior)

Renderers other than HTML MAY differ. The output for `examples/hello.aml` is
shown in section 8.

| Construct | Output |
|---|---|
| Heading, level `n` | `<hn>{number} - {text}</hn>` |
| `# Footer` | `<h1>Footer</h1>` (no number, no ` - `) |
| `## References` | `<h2>References</h2>` (no number, no ` - `) |
| Paragraph | `<p>{inline}</p>` |
| Link `k` | `<a href="{target k}">{label} [{k}]</a>` |
| Reference list | `<ol>` with one `<li><a href="{target}">{target}</a></li>` per item |

- Text and attribute values MUST be HTML-escaped.
- The document is wrapped in `<html><head></head><body>…</body></html>`, with
  one block per line.
- Synthetic items (section 6.2) render like any other item. Their target is
  the text `Undefined Link`.
- A footer with no `References` renders as `<h1>Footer</h1>` alone.

## 8. Example

Input (`examples/hello.aml`):

```aml
# First Topic

First Paragraph

## First Subtopic of First Topic

First Topic Paragraph

# Second Topic

## First Subtopic of Second Topic

First Topic Paragraph

## Second Subtopic of Second Topic

This should be a [link] to a file


# Footer

## References

- ./world.aml
```

Rendered body:

```html
<h1>1. - First Topic</h1>
<p>First Paragraph</p>
<h2>1.1. - First Subtopic of First Topic</h2>
<p>First Topic Paragraph</p>
<h1>2. - Second Topic</h1>
<h2>2.1. - First Subtopic of Second Topic</h2>
<p>First Topic Paragraph</p>
<h2>2.2. - Second Subtopic of Second Topic</h2>
<p>This should be a <a href="./world.aml">link [1]</a> to a file</p>
<h1>Footer</h1>
<h2>References</h2>
<ol>
<li><a href="./world.aml">./world.aml</a></li>
</ol>
```

## 9. Diagnostics and recovery

A conforming parser MUST NOT stop at the first problem. It MUST read the whole
input, report every problem it finds as a diagnostic, and return a document
tree together with the list of diagnostics. The document tree is always
produced, even when diagnostics are present.

### 9.1 Diagnostic structure

Each diagnostic has:

- `code`: a stable identifier from the table below.
- `severity`: `error` or `warning`.
- `message`: human-readable text.
- `span`: start and end position, each as 1-based line and column (column
  counted in Unicode scalar values).

Diagnostics are ordered by start position. Diagnostics for synthetic content
use the span of the construct that caused them (for example, the link for
`E003`, or the end of the document for `E006`).

An *error* means the input broke a rule and the parser applied the listed
recovery. A *warning* means the input is valid under 0.1 but probably not what
the author intended.

### 9.2 Diagnostic codes and recovery

| Code | Severity | Condition | Recovery |
|---|---|---|---|
| `E001` | error | Invalid UTF-8 | Replace the bytes with U+FFFD. |
| `E002` | error | `[` that does not start a valid link, empty label (`[]`), or a label not closed on the same line | Treat the `[` as literal text. Parsing resumes at the next character. |
| `E003` | error | A link has no reference item | Add a synthetic reference item with the target `Undefined Link` (section 6.2). |
| `E004` | error | The footer contains something other than `## References` (a paragraph, another heading), or `## References` contains a line that is not a reference item or blank | End the footer at that line. Parse the line and what follows as normal body blocks. Numbering continues from the counters before the footer. |
| `E005` | error | More than one `# Footer`, or more than one `## References` in a footer | The first is used. Later ones are ordinary headings, and their `- ` lines are paragraph text. |
| `E006` | error | The document has links but no footer | Add a synthetic footer and an empty `References` subsection at the end of the document. `E003` then applies to every link. |
| `E007` | error | The document has links and a footer, but the footer has no `## References` | Add a synthetic `References` subsection to the footer. `E003` then applies to every link. |
| `W001` | warning | A heading skips levels | Insert the synthetic headings from section 4. |
| `W002` | warning | A reference item is not used by any link | Keep the item in the rendered list. |
| `W003` | warning | The footer has no `References`, or `References` has no items, and the document has no links | Render the headings that exist, with no list. |
| `W004` | warning | A line starts with seven or more `#` followed by a space | Treat the line as paragraph text. |

When more than one recovery could apply, the one for the earliest position in
the input applies first, and later positions are evaluated on the result.

### 9.3 Strict mode

A parser SHOULD offer a strict mode. In strict mode the parser still reports
all diagnostics, but a document with any `error` diagnostic is considered
invalid, and tools SHOULD NOT render it. Warnings do not make a document
invalid.

### 9.4 Rendering diagnostics

Renderers MAY display diagnostics. The Alexandria preview SHOULD show the
document and list the diagnostics with their line numbers.

### 9.5 Code stability

Diagnostic codes are part of the public interface.

- A code is never reused. Once assigned, it keeps its identifier forever.
- New codes take the next unused number in their series (`E` for errors, `W`
  for warnings). They are never inserted in the middle.
- A code that is no longer produced is marked *deprecated* in the table. Its
  row stays.
- A change of a code's condition or recovery is a breaking change. Before
  1.0 it requires a minor version bump (`0.x`). From 1.0 it requires a major
  version bump.
- A change of a code's severity is also a breaking change.
- Adding a new code is not breaking in itself. A new code MUST NOT change the
  tree produced for input that parsed without diagnostics.
- Changes to the message text are not breaking. Tools MUST match on `code`,
  not on `message`.

## 10. Open questions

None.

## 11. Decision log

| Topic | Decision |
|---|---|
| Section number format | Arabic numerals at every level (`1.`, `1.1.`). The `1.1.i` in the test file was a typo. |
| Link resolution | Positional (section 6.1). |
| Skipped heading levels | Insert synthetic headings titled `Auto Generated Missing Level` (section 4). |
| Error handling | Recover with diagnostics (section 9). The parser never stops at the first problem. |
| Reference section | Replaced by an optional `# Footer` containing `## References`. Required when the document has links (section 6). The `References` heading is not configurable. |
| Undefined links | A link with no reference item gets a synthetic item with the target `Undefined Link` (section 6.2). |
| Diagnostic code stability | Codes are permanent. Changes follow section 9.5. |
| Multiple blank lines | Ignored. Any number of blank lines is one separator (section 3). |
| Reserved footer names | None reserved. Only `References` is allowed in the footer for now (section 6). |
