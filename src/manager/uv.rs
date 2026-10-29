use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Python tools installed with `uv tool install`.
pub struct Uv {
    exe: Executable,
}

impl Uv {
    pub const NAME: &str = "uv";

    /// Returns a `Uv` if `uv` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("uv").map(|exe| Self { exe })
    }
}

impl PackageManager for Uv {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["tool", "list", "--color=never"])?;
        Ok(parse_list(&stdout))
    }

    /// uv has no search command (and PyPI no longer offers a search API).
    fn search(&self, _query: &str) -> io::Result<Vec<Package>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Parses `uv tool list` output: `name vX.Y.Z[ extras]` lines, each followed by
/// `- executable` lines.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter(|line| !line.starts_with('-'))
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?;
            let version = parts.next().map(|v| v.trim_start_matches('v').to_owned());
            Some(Package {
                name: name.to_owned(),
                version,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "black v24.2.0 [extras: d]\n- black\n- blackd\n\
                      ruff v0.3.0\n- ruff\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "black");
        assert_eq!(packages[0].version.as_deref(), Some("24.2.0"));
        assert_eq!(packages[1].name, "ruff");
        assert_eq!(packages[1].version.as_deref(), Some("0.3.0"));
    }

    #[test]
    fn no_tools() {
        assert!(parse_list("").is_empty());
    }
}
