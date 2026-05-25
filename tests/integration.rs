use std::process::Command;

const ROUNDTRIP_VALUES: &[u64] = &[0, 512, 1024, 1048576, 1073741824];

fn bin() -> String {
    env!("CARGO_BIN_EXE_humanbytes").to_string()
}

#[test]
fn format_parse_roundtrip() {
    for &n in ROUNDTRIP_VALUES {
        let formatted = humanbytes::format(n);
        let parsed = humanbytes::parse(&formatted).unwrap_or_else(|e| {
            panic!("parse {:?} failed for formatted {formatted:?}: {e}", formatted)
        });
        assert_eq!(parsed, n, "roundtrip failed for {n}: {formatted}");
    }
}

#[test]
fn cli_format_megabyte() {
    let output = Command::new(bin())
        .arg("1048576")
        .output()
        .expect("spawn humanbytes");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "1.0 MB"
    );
}

#[test]
fn cli_parse_megabyte() {
    let output = Command::new(bin())
        .arg("parse")
        .arg("1.0 MB")
        .output()
        .expect("spawn humanbytes");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "1048576"
    );
}
