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

#[test]
fn region_options() {
    let list = run(&["--list-regions"]);
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout)
        .lines()
        .any(|line| line == "hippocampus"));
    for (args, expected) in [
        (&["--region"][..], "requires a name"),
        (&["--region", "unknown"], "--list-regions"),
        (&["scan.nii.gz", "--region", "thalamus"], "built-in atlas"),
    ] {
        let output = run(args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
}

#[test]
fn export_rejects_conflicting_or_incomplete_options() {
    for args in [
        &["--export"][..],
        &["--export", "--tour"],
        &["--export", "test.gif", "--capture"],
        &["--tour", "--export", "test.gif"],
        &["--list-regions", "--export", "test.gif"],
        &["--export", "one.gif", "--export", "two.gif"],
        &["--export", "image.jpg"],
    ] {
        let output = run(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn headless_rotation_and_no_overwrite() {
    let dir = std::env::temp_dir().join(format!("brainterm-gif-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("test rotation.gif");
    let args = [
        "--region",
        "hippocampus",
        "--export",
        file.to_str().unwrap(),
    ];
    let result = run(&args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    let bytes = std::fs::read(&file).unwrap();
    let mut reader = gif::Decoder::new(bytes.as_slice()).unwrap();
    assert_eq!((reader.width(), reader.height()), (456, 432));
    let mut first = Vec::new();
    let mut count = 0;
    while let Some(frame) = reader.read_next_frame().unwrap() {
        assert_eq!((frame.width, frame.height, frame.delay), (456, 432, 7));
        if count == 0 {
            first = frame.buffer.to_vec();
        }
        if count == 24 {
            assert_ne!(first.as_slice(), frame.buffer.as_ref());
        }
        count += 1;
    }
    assert_eq!(count, 96);
    assert_eq!(reader.repeat(), gif::Repeat::Infinite);
    std::fs::write(&file, b"keep this file").unwrap();
    let refused = run(&args);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("already exists"));
    assert_eq!(std::fs::read(&file).unwrap(), b"keep this file");
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
