use std::path::Path;
use std::process::Command;

/// The compiler on `PATH`. Lessons describe the language. This says which
/// syntax that compiler can actually build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toolchain {
    pub version: String,
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub edition: &'static str,
}

impl Toolchain {
    pub fn detect(rustc: &Path) -> Result<Self, String> {
        let output = Command::new(rustc)
            .arg("--version")
            .output()
            .map_err(|err| format!("rustc --version: {err}"))?;
        if !output.status.success() {
            return Err(format!(
                "rustc --version: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let version = text
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| format!("could not read a version from `{text}`"))?;
        let (major, minor, patch) = parse_version(version)?;
        Ok(Self {
            edition: edition_for(major, minor),
            version: version.to_string(),
            major,
            minor,
            patch,
        })
    }

    pub fn is_older_than(&self, major: u32, minor: u32) -> bool {
        (self.major, self.minor) < (major, minor)
    }
}

/// Newest edition this compiler can compile. Edition 2024 shipped in Rust 1.85,
/// 2021 in 1.56, 2018 in 1.31.
pub fn edition_for(major: u32, minor: u32) -> &'static str {
    if major > 1 || (major == 1 && minor >= 85) {
        "2024"
    } else if major == 1 && minor >= 56 {
        "2021"
    } else if major == 1 && minor >= 31 {
        "2018"
    } else {
        "2015"
    }
}

pub fn parse_version(text: &str) -> Result<(u32, u32, u32), String> {
    let numeric: String = text
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    if numeric.is_empty() {
        return Err(format!("not a rustc version: {text}"));
    }
    let mut parts = numeric.split('.');
    let major = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let minor = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let patch = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Ok((major, minor, patch))
}

/// Highest `Since Rust 1.N` in the lesson. That phrase means the syntax will
/// not compile on an older compiler. The concept around it still holds.
pub fn since_rust_minor(text: &str) -> Option<u32> {
    let needle = "Since Rust 1.";
    let mut rest = text;
    let mut best = None;
    while let Some(index) = rest.find(needle) {
        let after = &rest[index + needle.len()..];
        let mut number = 0u32;
        let mut digits = 0u32;
        for ch in after.chars() {
            if let Some(digit) = ch.to_digit(10) {
                number = number.saturating_mul(10).saturating_add(digit);
                digits += 1;
            } else {
                break;
            }
        }
        if digits > 0 {
            best = Some(best.map_or(number, |current: u32| current.max(number)));
        }
        rest = &rest[index + needle.len()..];
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_newest_edition_the_compiler_knows() {
        assert_eq!(edition_for(1, 76), "2021");
        assert_eq!(edition_for(1, 85), "2024");
        assert_eq!(edition_for(1, 95), "2024");
        assert_eq!(edition_for(1, 31), "2018");
        assert_eq!(edition_for(1, 20), "2015");
        assert_eq!(edition_for(2, 0), "2024");
    }

    #[test]
    fn reads_a_version_and_a_since_marker() {
        assert_eq!(parse_version("1.95.0").unwrap(), (1, 95, 0));
        assert_eq!(parse_version("1.100.1-nightly").unwrap(), (1, 100, 1));
        let text = "Since Rust 1.88, edition 2024.\nSince Rust 1.95, a guard can be if let.";
        assert_eq!(since_rust_minor(text), Some(95));
        assert_eq!(since_rust_minor("ownership has one owner"), None);
    }
}
