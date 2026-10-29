use std::collections::BTreeMap;
use std::io::{self, BufWriter, Write};
use std::iter;
use std::path::PathBuf;

use clap::ValueEnum;
use serde::Serialize;

use crate::manager::Package;

/// How package results are printed.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Format {
    /// Aligned MANAGER, NAME and VERSION columns
    Table,
    /// A [manager] table per package manager with name = "version" entries
    Toml,
}

/// Separator between table columns.
const GAP: &str = "  ";

/// Prints the packages found per package manager in the given `format`.
pub fn packages(results: &[(&str, Vec<Package>)], format: Format) -> io::Result<()> {
    match format {
        Format::Table => packages_table(results),
        Format::Toml => packages_toml(results),
    }
}

/// Prints packages as a `MANAGER NAME VERSION` table. Prints nothing if there are no packages.
fn packages_table(results: &[(&str, Vec<Package>)]) -> io::Result<()> {
    let rows: Vec<[&str; 3]> = results
        .iter()
        .flat_map(|(manager, packages)| {
            packages.iter().map(move |pkg| {
                [
                    *manager,
                    pkg.name.as_str(),
                    pkg.version.as_deref().unwrap_or(""),
                ]
            })
        })
        .collect();
    if rows.is_empty() {
        return Ok(());
    }
    table(["MANAGER", "NAME", "VERSION"], &rows)
}

/// Prints packages as TOML, with a table per package manager.
fn packages_toml(results: &[(&str, Vec<Package>)]) -> io::Result<()> {
    let toml = toml::to_string(&document(results)).map_err(io::Error::other)?;
    let mut out = io::stdout().lock();
    out.write_all(toml.as_bytes())?;
    out.flush()
}

/// Package names and their version(s) per package manager, sorted by name.
type Document<'a> = BTreeMap<&'a str, BTreeMap<&'a str, Versions<'a>>>;

/// The version of a package, or all versions if it is installed more than once
/// (e.g. multiple kernels), as TOML forbids duplicate keys.
#[derive(Debug, PartialEq, Serialize)]
#[serde(untagged)]
enum Versions<'a> {
    One(&'a str),
    Many(Vec<&'a str>),
}

/// Groups `results` into a [`Document`]. A missing version becomes `""`.
fn document<'a>(results: &'a [(&'a str, Vec<Package>)]) -> Document<'a> {
    let mut document = Document::new();
    for (manager, packages) in results {
        let table = document.entry(*manager).or_default();
        for pkg in packages {
            let version = pkg.version.as_deref().unwrap_or("");
            match table.get_mut(pkg.name.as_str()) {
                None => {
                    table.insert(&pkg.name, Versions::One(version));
                }
                Some(Versions::One(first)) => {
                    let first = *first;
                    table.insert(&pkg.name, Versions::Many(vec![first, version]));
                }
                Some(Versions::Many(versions)) => versions.push(version),
            }
        }
    }
    document
}

/// Prints supported package managers, marking available ones with `●` and their path.
pub fn managers(availability: &[(&str, Option<PathBuf>)]) -> io::Result<()> {
    let width = availability
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or(0);

    let mut out = BufWriter::new(io::stdout().lock());
    for (name, path) in availability {
        match path {
            Some(path) => writeln!(out, "● {name:<width$}  {}", path.display())?,
            None => writeln!(out, "○ {name}")?,
        }
    }
    out.flush()
}

/// Prints `header` and `rows` as left-aligned columns.
fn table<const N: usize>(header: [&str; N], rows: &[[&str; N]]) -> io::Result<()> {
    let mut widths = header.map(|cell| cell.chars().count());
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }

    let mut out = BufWriter::new(io::stdout().lock());
    for row in iter::once(&header).chain(rows) {
        let line: Vec<String> = row
            .iter()
            .zip(widths)
            .map(|(cell, width)| format!("{cell:<width$}"))
            .collect();
        writeln!(out, "{}", line.join(GAP).trim_end())?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(name: &str, version: Option<&str>) -> Package {
        Package {
            name: name.to_owned(),
            version: version.map(str::to_owned),
        }
    }

    #[test]
    fn groups_repeated_names() {
        let results = vec![(
            "dnf",
            vec![
                package("kernel", Some("1")),
                package("bat", None),
                package("kernel", Some("2")),
                package("kernel", Some("3")),
            ],
        )];
        let document = document(&results);
        let dnf = &document["dnf"];
        assert_eq!(dnf.keys().copied().collect::<Vec<_>>(), ["bat", "kernel"]);
        assert_eq!(dnf["kernel"], Versions::Many(vec!["1", "2", "3"]));
        assert_eq!(dnf["bat"], Versions::One(""));
    }

    #[test]
    fn serializes_to_toml() {
        let results = vec![
            ("flatpak", vec![package("com.slack.Slack", Some("4.52"))]),
            ("pipx", vec![]),
        ];
        let toml = toml::to_string(&document(&results)).unwrap();
        let parsed: toml::Table = toml.parse().unwrap();
        assert_eq!(parsed["flatpak"]["com.slack.Slack"].as_str(), Some("4.52"));
        assert!(parsed["pipx"].as_table().unwrap().is_empty());
    }
}
