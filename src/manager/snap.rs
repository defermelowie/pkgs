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
        let stdout = self.exe.output(["list", "--color=never", "--unicode=never"])?;
        Ok(parse(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self
            .exe
            .output(["find", "--color=never", "--unicode=never", query])?;
        Ok(parse(&stdout))
    }
}

/// Parses `snap list` / `snap find` tables: a `Name  Version  ...` header
/// followed by rows whose first two columns are name and version.
fn parse(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .skip_while(|line| !line.starts_with("Name "))
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            Some(Package {
                name: parts.next()?.to_owned(),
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
        let stdout = "Name    Version   Rev    Tracking       Publisher   Notes\n\
                      core20  20240111  2182   latest/stable  canonical*  base\n\
                      firefox 123.0-1   3836   latest/stable  mozilla*    -\n";
        let packages = parse(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].name, "firefox");
        assert_eq!(packages[1].version.as_deref(), Some("123.0-1"));
    }

    #[test]
    fn parses_find() {
        let stdout = "Name     Version  Publisher  Notes  Summary\n\
                      firefox  123.0-1  mozilla*   -      Mozilla Firefox web browser\n";
        let packages = parse(stdout);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "firefox");
    }

    #[test]
    fn no_header_means_no_packages() {
        assert!(parse("No snaps are installed yet.\n").is_empty());
    }
}
