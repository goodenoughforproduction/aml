# AML: Alexandria Markup Language

AML is a small, line-oriented markup language for documents rendered by
Alexandria. It looks like Markdown but has a smaller grammar and exactly one
parse for any input. Version 0.1 supports numbered headings, paragraphs,
reference-style links and an optional footer of references.

This repository contains the language specification ([SPEC.md](SPEC.md)) and a
Rust parser, HTML renderer and command-line tool. The parser never stops at the
first problem. It always returns a document tree plus a list of diagnostics.

```aml
# First Topic

A paragraph with a [link] to another file.

# Footer

## References

- ./world.aml
```

## Command-line usage

### Install

Requires a recent Rust toolchain (edition 2024).

```sh
git clone git@github.com:goodenoughforproduction/aml.git
cd aml
cargo install --path .
```

### Usage

```sh
aml html examples/hello.aml          # render HTML to stdout
aml check examples/hello.aml         # print diagnostics only
cat doc.aml | aml --strict html -    # read stdin, fail on errors
```

Diagnostics go to stderr as `FILE:LINE:COLUMN: SEVERITY[CODE]: MESSAGE`.

| Option | Effect |
|---|---|
| `--strict` | Exit with status 1 if any error diagnostic is reported |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print the version |

Exit status: `0` success (warnings never change it), `1` `--strict` and the
document has errors, `2` usage or I/O error.

## Library usage

### Install

Add the crate as a Git dependency in `Cargo.toml`:

```toml
[dependencies]
aml = { git = "https://github.com/goodenoughforproduction/aml" }
```

### Usage

```rust
let parsed = aml::parse("# Title\n\nSome text.\n");

for d in &parsed.diagnostics {
    eprintln!("{}:{}: {}: {}", d.span.start.line, d.span.start.column, d.code.as_str(), d.message);
}

if parsed.is_valid() {
    println!("{}", aml::to_html(&parsed.document));
}
```

- `aml::parse(&str)` and `aml::parse_bytes(&[u8])` return a `Parsed` with the
  `document` tree and the `diagnostics`. Invalid UTF-8 is reported as `E001`.
- `Parsed::is_valid()` is false when any error diagnostic is present (strict
  mode, SPEC section 9.3).
- `aml::to_html(&Document)` renders the reference HTML output.

## Specification

The full language definition, diagnostic codes and recovery rules are in
[SPEC.md](SPEC.md).

## License

Released under the [MIT License](LICENSE).

```text
MIT License

Copyright (c) 2026 goodenoughforproduction

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
