use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brainterm"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn usage_and_version() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--threshold"));
    let version = run(&["-V"]);
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        format!("brainterm {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn invalid_options_fail_before_rendering() {
    for args in [
        &["--threshold", "0"][..],
        &["--threshold", "256"],
        &["--threshold"],
        &["--threshold", "20"],
        &["--capture", "--tour"],
        &["--unknown"],
        &["one", "two"],
    ] {
        let output = run(args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(output.stderr.starts_with(b"brainterm:"));
    }
}

#[test]
fn redirected_output_requires_explicit_capture() {
    let output = run(&[]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Interactive terminal required"));
}
