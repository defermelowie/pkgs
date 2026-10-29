use std::collections::HashSet;
use std::io;
use std::path::Path;

use serde::Deserialize;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// openSUSE/SLES package manager.
pub struct Zypper {
    exe: Executable,
}

impl Zypper {
    pub const NAME: &str = "zypper";

    /// Returns a `Zypper` if `zypper` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("zypper").map(|exe| Self { exe })
    }
}

/// Exit code zypper uses when nothing matched (`ZYPPER_EXIT_INF_CAP_NOT_FOUND`).
const NOTHING_FOUND: i32 = 104;

impl PackageManager for Zypper {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    /// Lists packages the user explicitly selected, which excludes dependencies.
    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output_accepting(
            [
                "--non-interactive",
                "--quiet",
                "--terse",
                "--no-refresh",
                "packages",
                "--userinstalled",
            ],
            &[NOTHING_FOUND],
        )?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output_accepting(
            [
                "--non-interactive",
                "--quiet",
                "--xmlout",
                "search",
                "--details",
                "--type",
                "package",
                query,
            ],
            &[NOTHING_FOUND],
        )?;
        parse_search(&stdout)
    }
}

/// Parses the terse `zypper packages` table: `S | Repository | Name | Version | Arch` rows
/// below a header and a `---+---` separator. Only installed (`i`, `i+`) rows are kept.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter_map(|line| {
            let columns: Vec<&str> = line.split('|').map(str::trim).collect();
            let [status, _repository, name, version, ..] = columns[..] else {
                return None;
            };
            status.starts_with('i').then(|| Package {
                name: name.to_owned(),
                version: Some(version.to_owned()),
            })
        })
        .collect()
}

/// `<stream>` root of `zypper --xmlout` output.
#[derive(Deserialize)]
struct Stream {
    #[serde(rename = "search-result")]
    search_result: Option<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    #[serde(rename = "solvable-list")]
    solvable_list: SolvableList,
}

#[derive(Deserialize)]
struct SolvableList {
    #[serde(rename = "solvable", default)]
    solvables: Vec<Solvable>,
}

#[derive(Deserialize)]
struct Solvable {
    #[serde(rename = "@name")]
    name: String,
    #[serde(rename = "@edition")]
    edition: Option<String>,
}

/// Parses `zypper --xmlout search --details` output. With `--details` every version and
/// architecture is a separate solvable, so only the first one per name is kept.
fn parse_search(stdout: &str) -> io::Result<Vec<Package>> {
    let stream: Stream = quick_xml::de::from_str(stdout).map_err(io::Error::other)?;
    let solvables = stream
        .search_result
        .map(|result| result.solvable_list.solvables)
        .unwrap_or_default();
    let mut seen = HashSet::new();
    Ok(solvables
        .into_iter()
        .filter(|solvable| seen.insert(solvable.name.clone()))
        .map(|solvable| Package {
            name: solvable.name,
            version: solvable.edition,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "S  | Repository              | Name    | Version     | Arch\n\
                      ---+-------------------------+---------+-------------+-------\n\
                      i+ | openSUSE-Tumbleweed-Oss | bash    | 5.3.20-10.1 | x86_64\n\
                      i+ | openSUSE-Tumbleweed-Oss | ripgrep | 15.2.0-1.3  | x86_64\n\
                      v  | openSUSE-Tumbleweed-Oss | ripgrep | 15.3.0-1.1  | x86_64\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].name, "ripgrep");
        assert_eq!(packages[1].version.as_deref(), Some("15.2.0-1.3"));
    }

    #[test]
    fn parses_search() {
        let stdout = r#"<?xml version='1.0'?>
<stream>
<progress id="raw-refresh" name="Retrieving repository metadata"/>
<search-result version="0.0">
<solvable-list>
<solvable status="installed" name="ripgrep" kind="package" edition="15.2.0-1.3" arch="x86_64" repository="openSUSE-Tumbleweed-Oss"/>
<solvable status="not-installed" name="ripgrep" kind="package" edition="15.2.0-1.3" arch="i586" repository="openSUSE-Tumbleweed-Oss"/>
<solvable status="not-installed" name="ripgrep-bash-completion" kind="package" edition="15.2.0-1.3" arch="noarch" repository="openSUSE-Tumbleweed-Oss"/>
</solvable-list>
</search-result>
</stream>"#;
        let packages = parse_search(stdout).unwrap();
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "ripgrep");
        assert_eq!(packages[0].version.as_deref(), Some("15.2.0-1.3"));
        assert_eq!(packages[1].name, "ripgrep-bash-completion");
    }

    #[test]
    fn parses_search_without_matches() {
        let stdout = r#"<?xml version='1.0'?>
<stream>
<message type="info">No matching items found.</message>
</stream>"#;
        assert!(parse_search(stdout).unwrap().is_empty());
    }
}
