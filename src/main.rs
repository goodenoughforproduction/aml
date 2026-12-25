//! `aml` command-line tool.

use std::{
    io::{self, Read, Write},
    process::ExitCode,
};

use aml::{Diagnostic, Severity};

const USAGE: &str = "\
aml - Alexandria Markup Language tool

USAGE:
    aml [OPTIONS] <COMMAND> <FILE>

COMMANDS:
    html     Render the document to HTML on stdout
    check    Report diagnostics only

ARGS:
    <FILE>   Path to an .aml file, or `-` to read standard input

OPTIONS:
        --strict     Exit with status 1 if any error diagnostic is reported
    -h, --help       Print this help
    -V, --version    Print the version

Diagnostics are written to stderr as `FILE:LINE:COLUMN: SEVERITY[CODE]: MESSAGE`.

EXIT STATUS:
    0  success (warnings never change the status)
    1  --strict was given and the document has errors
    2  usage or I/O error
";

enum Command {
    Html,
    Check,
}

struct Args {
    command: Command,
    file: String,
    strict: bool,
}

enum Parsed {
    Run(Args),
    Exit(ExitCode),
}

fn parse_args(args: impl Iterator<Item = String>) -> Parsed {
    let mut strict = false;
    let mut positional = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Parsed::Exit(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                println!("aml {}", env!("CARGO_PKG_VERSION"));
                return Parsed::Exit(ExitCode::SUCCESS);
            }
            "--strict" => strict = true,
            s if s.starts_with('-') && s != "-" => return usage_error(&format!("unknown option `{s}`")),
            _ => positional.push(arg),
        }
    }
    let mut it = positional.into_iter();
    let command = match it.next().as_deref() {
        Some("html") => Command::Html,
        Some("check") => Command::Check,
        Some(other) => return usage_error(&format!("unknown command `{other}`")),
        None => return usage_error("missing command"),
    };
    let Some(file) = it.next() else {
        return usage_error("missing <FILE>");
    };
    if it.next().is_some() {
        return usage_error("too many arguments");
    }
    Parsed::Run(Args { command, file, strict })
}

fn usage_error(msg: &str) -> Parsed {
    eprintln!("aml: {msg}\n\nTry `aml --help`.");
    Parsed::Exit(ExitCode::from(2))
}

fn read_input(file: &str) -> io::Result<Vec<u8>> {
    if file == "-" {
        let mut buf = Vec::new();
        io::stdin().lock().read_to_end(&mut buf)?;
        Ok(buf)
    } else {
        std::fs::read(file)
    }
}

fn format_diagnostic(file: &str, d: &Diagnostic) -> String {
    let severity = match d.severity() {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    format!(
        "{}:{}:{}: {}[{}]: {}",
        if file == "-" { "<stdin>" } else { file },
        d.span.start.line,
        d.span.start.column,
        severity,
        d.code.as_str(),
        d.message
    )
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Parsed::Run(a) => a,
        Parsed::Exit(code) => return code,
    };

    let input = match read_input(&args.file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("aml: cannot read `{}`: {e}", args.file);
            return ExitCode::from(2);
        }
    };

    let parsed = aml::parse_bytes(&input);

    for d in &parsed.diagnostics {
        eprintln!("{}", format_diagnostic(&args.file, d));
    }

    if let Command::Html = args.command {
        let html = aml::to_html(&parsed.document);
        // A closed pipe (for example `aml html f | head`) is not an error.
        if let Err(e) = io::stdout().lock().write_all(html.as_bytes()) {
            if e.kind() != io::ErrorKind::BrokenPipe {
                eprintln!("aml: cannot write output: {e}");
                return ExitCode::from(2);
            }
        }
    }

    if args.strict && !parsed.is_valid() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
