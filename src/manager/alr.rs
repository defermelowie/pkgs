use std::io;
use std::path::Path;

use serde::Deserialize;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Ada crates installed with `alr install` (Alire), in the default prefix.
pub struct Alr {
    exe: Executable,
}

impl Alr {
    pub const NAME: &str = "alr";

    /// Returns an `Alr` if `alr` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("alr").map(|exe| Self { exe })
    }
}

impl PackageManager for Alr {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        // `install` does not support `--format`.
        let stdout = self.exe.output(["-n", "install", "--info"])?;
        Ok(parse_list(&stdout))
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["-n", "--format=JSON", "search", query])?;
        parse_search(&stdout)
    }
}

/// An entry of `alr --format=JSON search`.
#[derive(Deserialize)]
struct SearchResult {
    name: String,
    version: Option<String>,
    /// Comma-separated properties that matched, e.g. `"Description, Name, Tag"`.
    #[serde(default)]
    matches: String,
}

/// Properties a search result must match on to be reported. `alr search` also matches
/// descriptions, tags, websites, ..., which returns many unrelated crates.
const RELEVANT_MATCHES: &[&str] = &["Name", "Executable"];

impl SearchResult {
    fn is_relevant(&self) -> bool {
        self.matches
            .split(',')
            .any(|property| RELEVANT_MATCHES.contains(&property.trim()))
    }
}

/// Parses `alr install --info`: a header followed by indented `name=version` lines, or a
/// single "There is no installation at prefix ..." line. Dependencies are not listed.
fn parse_list(stdout: &str) -> Vec<Package> {
    stdout
        .lines()
        .filter(|line| line.starts_with(char::is_whitespace))
        .filter_map(|line| {
            let (name, version) = line.trim().split_once('=')?;
            Some(Package {
                name: name.to_owned(),
                version: Some(version.to_owned()),
            })
        })
        .collect()
}

/// Parses `alr --format=JSON search`, which prints nothing at all when nothing matches,
/// keeping only results that match on name or executable.
fn parse_search(stdout: &str) -> io::Result<Vec<Package>> {
    if stdout.trim().is_empty() {
        return Ok(Vec::new());
    }
    let results: Vec<SearchResult> = serde_json::from_str(stdout)?;
    Ok(results
        .into_iter()
        .filter(SearchResult::is_relevant)
        .map(|result| Package {
            name: result.name,
            version: result.version.filter(|v| !v.is_empty()),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = "Installation prefix found at /home/user/.alire\n\
                      Contents:\n   hello=1.0.2\n   ada_toml=0.5.0\n";
        let packages = parse_list(stdout);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "hello");
        assert_eq!(packages[0].version.as_deref(), Some("1.0.2"));
        assert_eq!(packages[1].name, "ada_toml");
        assert_eq!(packages[1].version.as_deref(), Some("0.5.0"));
    }

    #[test]
    fn parses_list_without_installation() {
        let stdout = "There is no installation at prefix /home/user/.alire\n";
        assert!(parse_list(stdout).is_empty());
    }

    #[test]
    fn parses_search() {
        let stdout = r#"[
  {
    "name": "ada_toml",
    "status": "",
    "version": "0.5.0",
    "description": "TOML parser for Ada",
    "notes": "",
    "matches": "Description, GPR Scenario, Long_Description, Name, Project_File"
  },
  {
    "name": "bare_runtime",
    "status": "",
    "version": "15.0.0",
    "description": "Bare runtime",
    "notes": "",
    "matches": "Long_Description"
  },
  {
    "name": "learnadainy",
    "status": "",
    "version": "0.2.0",
    "description": "Learn Ada in Y Minutes",
    "notes": "",
    "matches": "Executable"
  },
  {
    "name": "hello",
    "status": "?",
    "version": "1.0.2",
    "description": "'Hello, world!' demonstration project",
    "notes": "",
    "matches": "Description, Executable, Name, Tag, Website"
  }
]"#;
        let packages = parse_search(stdout).unwrap();
        assert_eq!(packages.len(), 3);
        assert_eq!(packages[0].name, "ada_toml");
        assert_eq!(packages[0].version.as_deref(), Some("0.5.0"));
        assert_eq!(packages[1].name, "learnadainy");
        assert_eq!(packages[2].name, "hello");
    }

    #[test]
    fn parses_empty_search() {
        assert!(parse_search("").unwrap().is_empty());
    }
}
