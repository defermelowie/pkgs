use std::collections::HashSet;
use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Flatpak applications (runtimes are not included).
pub struct Flatpak {
    exe: Executable,
}

impl Flatpak {
    pub const NAME: &str = "flatpak";

    /// Returns a `Flatpak` if `flatpak` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("flatpak").map(|exe| Self { exe })
    }
}

impl PackageManager for Flatpak {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self
            .exe
            .output(["list", "--app", "--columns=application,version"])?;
        Ok(parse(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self
            .exe
            .output(["search", "--columns=application,version", query])?;
        Ok(parse(&stdout))
    }
}

/// Parses `application<TAB>version` lines. The same app can be offered by
/// multiple remotes, so only the first occurrence is kept.
fn parse(stdout: &str) -> Vec<Package> {
    let mut seen = HashSet::new();
    stdout
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(name, _)| seen.insert(*name))
        .map(|(name, version)| Package {
            name: name.to_owned(),
            version: Some(version.trim())
                .filter(|v| !v.is_empty())
                .map(str::to_owned),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_output() {
        let stdout = "com.slack.Slack\t4.52.182\n\
                      org.example.NoVersion\t\n\
                      com.slack.Slack\t4.50.0\n";
        let packages = parse(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "com.slack.Slack");
        assert_eq!(packages[0].version.as_deref(), Some("4.52.182"));
        assert_eq!(packages[1].version, None);
    }

    #[test]
    fn no_matches() {
        assert!(parse("No matches found\n").is_empty());
    }
}
