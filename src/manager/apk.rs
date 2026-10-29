use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Alpine Linux package manager (apk-tools 3, which added `apk query`).
pub struct Apk {
    exe: Executable,
}

impl Apk {
    pub const NAME: &str = "apk";

    /// Returns an `Apk` if `apk` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("apk").map(|exe| Self { exe })
    }

    /// Runs `apk query` with `args`, returning the matches as JSON.
    fn query<'a>(&self, args: impl IntoIterator<Item = &'a str>) -> io::Result<String> {
        let base = ["query", "--fields", "name,version", "--format", "json"];
        self.exe.output(base.into_iter().chain(args))
    }
}

/// The packages the user explicitly asked for, one constraint per line (see apk-world(5)).
const WORLD: &str = "/etc/apk/world";

impl PackageManager for Apk {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    /// Lists the packages in the world file, which excludes dependencies.
    fn list(&self) -> io::Result<Vec<Package>> {
        let world = fs::read_to_string(WORLD)?;
        let names = world_names(&world);
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let stdout = self.query(["--installed"].into_iter().chain(names))?;
        parse(&stdout)
    }

    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let pattern = format!("*{query}*");
        let stdout = self.query(["--match", "name", pattern.as_str()])?;
        parse(&stdout)
    }
}

/// Extracts the package names from world constraints like `name`, `name@tag` or
/// `name>=1.0`. Negated constraints (`!name`) are not installed packages and are skipped.
fn world_names(world: &str) -> Vec<&str> {
    world
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('!'))
        .map(|line| {
            let end = line.find(['@', '<', '>', '=', '~']).unwrap_or(line.len());
            &line[..end]
        })
        .collect()
}

/// An entry of `apk query --fields name,version --format json`.
#[derive(Deserialize)]
struct Entry {
    name: String,
    version: Option<String>,
}

/// Parses `apk query` JSON output, keeping only the first entry per name.
fn parse(stdout: &str) -> io::Result<Vec<Package>> {
    let entries: Vec<Entry> = serde_json::from_str(stdout)?;
    let mut seen = HashSet::new();
    Ok(entries
        .into_iter()
        .filter(|entry| seen.insert(entry.name.clone()))
        .map(|entry| Package {
            name: entry.name,
            version: entry.version,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_world_names() {
        let world =
            "alpine-baselayout\nbusybox\nripgrep@edge\npython3>=3.12\n!sudo\n.build-deps\n\n";
        assert_eq!(
            world_names(world),
            [
                "alpine-baselayout",
                "busybox",
                "ripgrep",
                "python3",
                ".build-deps"
            ]
        );
    }

    #[test]
    fn parses_query() {
        let stdout = r#"[
          {
            "name": "ripgrep",
            "version": "15.1.0-r0"
          }, {
            "name": "ripgrep",
            "version": "15.0.0-r0"
          }, {
            "name": "ripgrep-doc",
            "version": "15.1.0-r0"
          }
        ]"#;
        let packages = parse(stdout).unwrap();
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "ripgrep");
        assert_eq!(packages[0].version.as_deref(), Some("15.1.0-r0"));
        assert_eq!(packages[1].name, "ripgrep-doc");
    }

    #[test]
    fn parses_empty_query() {
        assert!(parse("[\n]\n").unwrap().is_empty());
    }
}
