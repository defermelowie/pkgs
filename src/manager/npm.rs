use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::Deserialize;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Packages installed globally with `npm install -g`.
pub struct Npm {
    exe: Executable,
}

impl Npm {
    pub const NAME: &str = "npm";

    /// Returns an `Npm` if `npm` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("npm").map(|exe| Self { exe })
    }
}

impl PackageManager for Npm {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["ls", "--global", "--depth=0", "--json"])?;
        parse_list(&stdout)
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["search", "--json", query])?;
        parse_search(&stdout)
    }
}

/// Packages that ship with Node.js itself rather than being installed by the user.
const BUNDLED: &[&str] = &["npm", "corepack"];

/// Output of `npm ls --json`.
#[derive(Deserialize)]
struct Tree {
    #[serde(default)]
    dependencies: BTreeMap<String, Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    version: Option<String>,
}

/// An entry of `npm search --json`.
#[derive(Deserialize)]
struct SearchResult {
    name: String,
    version: Option<String>,
}

/// Parses `npm ls --global --depth=0 --json`, skipping packages bundled with Node.js.
fn parse_list(stdout: &str) -> io::Result<Vec<Package>> {
    let tree: Tree = serde_json::from_str(stdout)?;
    Ok(tree
        .dependencies
        .into_iter()
        .filter(|(name, _)| !BUNDLED.contains(&name.as_str()))
        .map(|(name, dependency)| Package {
            name,
            version: dependency.version,
        })
        .collect())
}

/// Parses `npm search --json`.
fn parse_search(stdout: &str) -> io::Result<Vec<Package>> {
    let results: Vec<SearchResult> = serde_json::from_str(stdout)?;
    Ok(results
        .into_iter()
        .map(|result| Package {
            name: result.name,
            version: result.version,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let stdout = r#"{
            "name": "lib",
            "dependencies": {
                "corepack": { "version": "0.29.4", "overridden": false },
                "npm": { "version": "10.9.0", "overridden": false },
                "typescript": { "version": "5.6.3", "overridden": false },
                "@vue/cli": { "version": "5.0.8", "overridden": false }
            }
        }"#;
        let packages = parse_list(stdout).unwrap();
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "@vue/cli");
        assert_eq!(packages[1].name, "typescript");
        assert_eq!(packages[1].version.as_deref(), Some("5.6.3"));
    }

    #[test]
    fn parses_empty_list() {
        assert!(parse_list(r#"{ "name": "lib" }"#).unwrap().is_empty());
    }

    #[test]
    fn parses_search() {
        let stdout = r#"[
            { "name": "typescript", "version": "5.6.3", "description": "TypeScript" },
            { "name": "ts-node", "version": "10.9.2", "description": "TS for Node" }
        ]"#;
        let packages = parse_search(stdout).unwrap();
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[1].name, "ts-node");
        assert_eq!(packages[1].version.as_deref(), Some("10.9.2"));
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(parse_search("not json").is_err());
    }
}
