use std::collections::HashSet;
use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Fedora/RHEL package manager (dnf5, also works with dnf4).
pub struct Dnf {
    exe: Executable,
}

impl Dnf {
    pub const NAME: &str = "dnf";

    /// Returns a `Dnf` if `dnf` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("dnf").map(|exe| Self { exe })
    }
}

impl PackageManager for Dnf {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output([
            "repoquery",
            "--installed",
            "--quiet",
            "--queryformat",
            "%{reason}\t%{name}\t%{version}-%{release}\n",
        ])?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["search", "--quiet", query])?;
        Ok(parse_search(&stdout))
    }
}

/// Parses `reason<TAB>name<TAB>version` lines, keeping only packages the user installed
/// explicitly. This excludes dependencies, but also packages pulled in through groups
/// (e.g. by the OS installer) or installed outside of dnf.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let reason = fields.next()?;
            let name = fields.next()?;
            let version = fields.next()?;
            reason.eq_ignore_ascii_case("user").then(|| Package {
                name: name.to_owned(),
                version: Some(version.to_owned()),
            })
        })
        .collect()
}

/// Parses `dnf search` output, which has `name.arch<sep>summary` lines
/// grouped under headers. The version is not part of the output.
fn parse_search(stdout: &str) -> Vec<Package> {
    let mut seen = HashSet::new();
    stdout
        .lines()
        .filter(|line| !line.starts_with("Matched fields") && !line.starts_with('='))
        .filter_map(|line| line.split_whitespace().next())
        .filter_map(|name_arch| name_arch.rsplit_once('.').map(|(name, _arch)| name))
        .filter(|name| seen.insert(*name))
        .map(|name| Package {
            name: name.to_owned(),
            version: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(packages: &[Package]) -> Vec<&str> {
        packages.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn parses_list() {
        let stdout = "User\tbat\t0.25.0-3.fc43\n\
                      Dependency\tacl\t2.4.0-1.fc43\n\
                      Group\tbash\t5.3.0-2.fc43\n\
                      External User\talsa-lib\t1.2.15-1.fc43\n\
                      Weak Dependency\tgvfs\t1.58.0-1.fc43\n\
                      user\thelix\t25.07.1-2.fc43\n";
        let packages = parse_list(stdout);
        assert_eq!(names(&packages), ["bat", "helix"]);
        assert_eq!(packages[0].version.as_deref(), Some("0.25.0-3.fc43"));
    }

    #[test]
    fn parses_dnf5_search() {
        let stdout = "Matched fields: name (exact)\n \
                      ripgrep.x86_64\tLine-oriented search tool\n\
                      Matched fields: name, summary\n \
                      ripgrep-edit.x86_64\tEdit ripgrep search results\n \
                      ripgrep-edit.i686\tEdit ripgrep search results\n";
        assert_eq!(names(&parse_search(stdout)), ["ripgrep", "ripgrep-edit"]);
    }

    #[test]
    fn parses_dnf4_search() {
        let stdout = "===== Name Exactly Matched: ripgrep =====\n\
                      ripgrep.x86_64 : Line-oriented search tool\n";
        assert_eq!(names(&parse_search(stdout)), ["ripgrep"]);
    }
}
