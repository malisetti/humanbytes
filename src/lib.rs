#![forbid(unsafe_code)]

use anyhow::{bail, Result};

/// Lookup table of (byte threshold, suffix) pairs, largest first.
const UNIT_TABLE: &[(u64, &str)] = &[
    (1 << 40, "TB"),
    (1 << 30, "GB"),
    (1 << 20, "MB"),
    (1 << 10, "KB"),
    (1, "B"),
];

/// Format a byte count as a human-readable string (e.g. `1048576` → `"1.0 MB"`).
pub fn format(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }

    for &(threshold, suffix) in UNIT_TABLE {
        if bytes >= threshold {
            if suffix == "B" {
                return format!("{bytes} B");
            }
            let value = bytes as f64 / threshold as f64;
            return format!("{value:.1} {suffix}");
        }
    }

    format!("{bytes} B")
}

/// Parse a human-readable byte string (e.g. `"1.0 MB"` → `1048576`).
pub fn parse(input: &str) -> Result<u64> {
    let s = input.trim();
    if s.is_empty() {
        bail!("empty input");
    }

    let split = split_number_and_suffix(s)?;
    let (num_str, suffix) = split;

    let threshold = lookup_suffix(suffix)?;
    let value: f64 = num_str
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid number {num_str:?}"))?;

    if value < 0.0 {
        bail!("byte count cannot be negative");
    }

    let bytes = (value * threshold as f64).round();
    if bytes < 0.0 || bytes > u64::MAX as f64 {
        bail!("value out of range for u64");
    }
    Ok(bytes as u64)
}

fn split_number_and_suffix(s: &str) -> Result<(&str, &str)> {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() || b == b'.' {
            i += 1;
            continue;
        }
        break;
    }
    if i == 0 {
        bail!("missing numeric part in {s:?}");
    }
    let num_str = &s[..i];
    let suffix = trim_ascii(&s[i..]);
    if suffix.is_empty() {
        bail!("missing unit suffix in {s:?}");
    }
    Ok((num_str, suffix))
}

fn lookup_suffix(suffix: &str) -> Result<u64> {
    let upper = suffix.to_ascii_uppercase();
    for &(threshold, label) in UNIT_TABLE {
        if upper == label {
            return Ok(threshold);
        }
    }
    bail!("unknown unit suffix {suffix:?}");
}

fn trim_ascii(s: &str) -> &str {
    s.trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_examples() {
        assert_eq!(format(0), "0 B");
        assert_eq!(format(512), "512 B");
        assert_eq!(format(1024), "1.0 KB");
        assert_eq!(format(1048576), "1.0 MB");
        assert_eq!(format(1073741824), "1.0 GB");
    }

    #[test]
    fn parse_examples() {
        assert_eq!(parse("1.0 MB").unwrap(), 1048576);
        assert_eq!(parse("512 B").unwrap(), 512);
    }
}
