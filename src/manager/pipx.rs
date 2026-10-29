use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Python applications installed with pipx.
pub struct Pipx {
    exe: Executable,
}

impl Pipx {
    pub const NAME: &str = "pipx";

    /// Returns a `Pipx` if `pipx` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("pipx").map(|exe| Self { exe })
    }
}

impl PackageManager for Pipx {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["list", "--short"])?;
        Ok(parse_list(&stdout))
    }

    /// pipx has no search command (and PyPI no longer offers a search API).
    fn search(&self, _query: &str) -> io::Result<Vec<Package>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Parses `pipx list --short` output: `name version` lines.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, version)| Package {
            name: name.to_owned(),
            version: Some(version.trim().to_owned()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let packages = parse_list("codespell 2.4.3\nvale 3.13.0.0\n");
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].name, "vale");
        assert_eq!(packages[1].version.as_deref(), Some("3.13.0.0"));
    }
}
