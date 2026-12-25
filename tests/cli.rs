use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

const HELLO: &str = "examples/hello.aml";

fn aml(args: &[&str], stdin: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_aml"));
    cmd.args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let mut stdin_pipe = child.stdin.take().unwrap();
    if let Some(s) = stdin {
        stdin_pipe.write_all(s.as_bytes()).unwrap();
    }
    drop(stdin_pipe);
    child.wait_with_output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn html_renders_file() {
    let o = aml(&["html", HELLO], None);
    assert_eq!(o.status.code(), Some(0));
    assert!(out(&o).starts_with("<html>\n<head>\n</head>\n<body>\n<h1>1. - First Topic</h1>"));
    assert_eq!(err(&o), "");
}

#[test]
fn check_prints_nothing_for_valid_file() {
    let o = aml(&["check", HELLO], None);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), "");
    assert_eq!(err(&o), "");
}

#[test]
fn reads_stdin_and_reports_diagnostics() {
    let o = aml(&["check", "-"], Some("a [x]\n"));
    assert_eq!(o.status.code(), Some(0));
    let e = err(&o);
    assert!(e.contains("<stdin>:1:3: error[E003]:"), "{e}");
    assert!(e.contains("error[E006]"), "{e}");
}

#[test]
fn strict_fails_on_errors_but_not_warnings() {
    let o = aml(&["--strict", "check", "-"], Some("a [x]\n"));
    assert_eq!(o.status.code(), Some(1));

    let o = aml(&["--strict", "check", "-"], Some("# Footer\n"));
    assert_eq!(o.status.code(), Some(0));
    assert!(err(&o).contains("warning[W003]"));
}

#[test]
fn html_still_printed_when_strict_fails() {
    let o = aml(&["html", "--strict", "-"], Some("a [x]\n"));
    assert_eq!(o.status.code(), Some(1));
    assert!(out(&o).contains("Undefined Link"));
}

#[test]
fn usage_and_io_errors_exit_2() {
    assert_eq!(aml(&[], None).status.code(), Some(2));
    assert_eq!(aml(&["bogus", "x"], None).status.code(), Some(2));
    assert_eq!(aml(&["html"], None).status.code(), Some(2));
    assert_eq!(aml(&["--nope", "html", "x"], None).status.code(), Some(2));
    assert_eq!(aml(&["html", "a", "b"], None).status.code(), Some(2));
    let o = aml(&["html", "does-not-exist.aml"], None);
    assert_eq!(o.status.code(), Some(2));
    assert!(err(&o).contains("cannot read"));
}

#[test]
fn help_and_version() {
    let o = aml(&["--help"], None);
    assert_eq!(o.status.code(), Some(0));
    assert!(out(&o).contains("USAGE:"));
    assert_eq!(out(&aml(&["-V"], None)), "aml 0.1.0\n");
}
