use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Snap packages.
pub struct Snap {
    exe: Executable,
}

impl Snap {
    pub const NAME: &str = "snap";

    /// Returns a `Snap` if `snap` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("snap").map(|exe| Self { exe })
    }
}

impl PackageManager for Snap {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self
            .exe
            .output(["list", "--color=never", "--unicode=never"])?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self
            .exe
            .output(["find", "--color=never", "--unicode=never", query])?;
        Ok(parse_find(&stdout))
    }
}

/// Notes marking snaps that are part of the system rather than installed by the user.
const SYSTEM_NOTES: &[&str] = &["base", "core", "snapd"];

/// Parses `snap list`: `Name Version Rev Tracking Publisher Notes` rows, skipping
/// system snaps (bases, core and snapd itself).
fn parse_list(stdout: &str) -> Vec<Package> {
    rows(stdout)
        .filter(|fields| {
            let notes = fields.get(5).copied().unwrap_or("-");
            !notes.split(',').any(|note| SYSTEM_NOTES.contains(&note))
        })
        .filter_map(to_package)
        .collect()
}

/// Parses `snap find`: `Name Version Publisher Notes Summary` rows.
fn parse_find(stdout: &str) -> Vec<Package> {
    rows(stdout).filter_map(to_package).collect()
}

/// Splits the rows below the `Name  Version  ...` header into whitespace-separated fields.
fn rows(stdout: &str) -> impl Iterator<Item = Vec<&str>> {
    stdout
        .lines()
        .skip_while(|line| !line.starts_with("Name "))
        .skip(1)
        .map(|line| line.split_whitespace().collect())
}

/// Builds a package from a row whose first two fields are name and version.
fn to_package(fields: Vec<&str>) -> Option<Package> {
    Some(Package {
        name: fields.first()?.to_string(),
        version: fields.get(1).map(|v| v.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "Name    Version   Rev    Tracking       Publisher   Notes\n\
                      core20  20240111  2182   latest/stable  canonical*  base\n\
                      core    16-2.61   16928  latest/stable  canonical*  core\n\
                      snapd   2.61.3    21759  latest/stable  canonical*  snapd\n\
                      firefox 123.0-1   3836   latest/stable  mozilla*    -\n\
                      hello   2.10      42     latest/edge    canonical*  devmode,disabled\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "firefox");
        assert_eq!(packages[0].version.as_deref(), Some("123.0-1"));
        assert_eq!(packages[1].name, "hello");
    }

    #[test]
    fn parses_find() {
        let stdout = "Name     Version  Publisher  Notes  Summary\n\
                      firefox  123.0-1  mozilla*   -      Mozilla Firefox web browser\n";
        let packages = parse_find(stdout);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "firefox");
    }

    #[test]
    fn no_header_means_no_packages() {
        assert!(parse_list("No snaps are installed yet.\n").is_empty());
    }
}
