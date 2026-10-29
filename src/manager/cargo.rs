use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Rust crates installed with `cargo install`.
pub struct Cargo {
    exe: Executable,
}

impl Cargo {
    pub const NAME: &str = "cargo";

    /// Returns a `Cargo` if `cargo` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("cargo").map(|exe| Self { exe })
    }
}

impl PackageManager for Cargo {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["install", "--list", "--color", "never"])?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["search", "--color", "never", query])?;
        Ok(parse_search(&stdout))
    }
}

/// Parses `cargo install --list` output: `name vX.Y.Z[ (source)]:` lines,
/// each followed by indented binary names.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter(|line| !line.starts_with(char::is_whitespace))
        .filter_map(|line| {
            let mut parts = line.trim_end_matches(':').split_whitespace();
            let name = parts.next()?;
            let version = parts.next().map(|v| v.trim_start_matches('v').to_owned());
            Some(Package {
                name: name.to_owned(),
                version,
            })
        })
        .collect()
}

/// Parses `cargo search` output: `name = "version"    # description` lines.
fn parse_search(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(" = \"")?;
            let (version, _) = rest.split_once('"')?;
            Some(Package {
                name: name.to_owned(),
                version: Some(version.to_owned()),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "binsider v0.3.2:\n    binsider\n\
                      pkg v0.1.0 (/home/user/pkg):\n    pkg\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "binsider");
        assert_eq!(packages[0].version.as_deref(), Some("0.3.2"));
        assert_eq!(packages[1].name, "pkg");
        assert_eq!(packages[1].version.as_deref(), Some("0.1.0"));
    }

    #[test]
    fn parses_search() {
        let stdout = "ripgrep = \"15.2.0\"         # line-oriented search tool\n\
                      cgx = \"0.2.0\"              # Rust equivalent of uvx\n\
                      ... and 120 crates more (use --limit N to see more)\n";
        let packages = parse_search(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "ripgrep");
        assert_eq!(packages[0].version.as_deref(), Some("15.2.0"));
        assert_eq!(packages[1].name, "cgx");
    }
}
