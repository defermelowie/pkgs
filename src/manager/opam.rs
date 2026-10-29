use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// OCaml packages explicitly installed with opam (in the current switch),
/// excluding packages only pulled in as dependencies.
pub struct Opam {
    exe: Executable,
}

impl Opam {
    pub const NAME: &str = "opam";

    /// Returns an `Opam` if `opam` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("opam").map(|exe| Self { exe })
    }
}

impl PackageManager for Opam {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output([
            "list",
            "--roots",
            "--short",
            "--columns=name,version",
            "--color=never",
        ])?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output([
            "list",
            "--all",
            "--search",
            "--short",
            "--columns=name,version",
            "--color=never",
            query,
        ])?;
        Ok(parse_list(&stdout))
    }
}

/// Parses `opam list --short --columns=name,version` output: `name   version` lines.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?;
            Some(Package {
                name: name.to_owned(),
                version: parts.next().map(str::to_owned),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "alcotest                1.9.1\nbase                    v0.17.3\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "alcotest");
        assert_eq!(packages[1].version.as_deref(), Some("v0.17.3"));
    }
}
