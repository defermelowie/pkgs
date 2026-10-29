use std::collections::HashMap;
use std::io::{self, BufWriter, Write};
use std::iter;
use std::path::PathBuf;

use clap::ValueEnum;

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
///
/// A missing version is written as `""`. Names that occur more than once (e.g. multiple
/// installed kernel versions) get an array of versions, as TOML forbids duplicate keys.
fn packages_toml(results: &[(&str, Vec<Package>)]) -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for (i, (manager, packages)) in results.iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
        }
        writeln!(out, "[{}]", toml_key(manager))?;

        // Versions grouped by name, in order of first occurrence.
        let mut entries: Vec<(&str, Vec<&str>)> = Vec::new();
        let mut index = HashMap::new();
        for pkg in packages {
            let version = pkg.version.as_deref().unwrap_or("");
            let i = *index.entry(pkg.name.as_str()).or_insert_with(|| {
                entries.push((pkg.name.as_str(), Vec::new()));
                entries.len() - 1
            });
            entries[i].1.push(version);
        }

        for (name, versions) in entries {
            let value = match versions.as_slice() {
                [version] => toml_string(version),
                _ => {
                    let items: Vec<String> = versions.iter().map(|v| toml_string(v)).collect();
                    format!("[{}]", items.join(", "))
                }
            };
            writeln!(out, "{} = {value}", toml_key(name))?;
        }
    }
    out.flush()
}

/// Formats `key` as a bare TOML key if possible, otherwise as a quoted one.
fn toml_key(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if bare { key.to_owned() } else { toml_string(key) }
}

/// Formats `value` as a TOML basic string.
fn toml_string(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for c in value.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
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

    #[test]
    fn bare_and_quoted_keys() {
        assert_eq!(toml_key("ripgrep"), "ripgrep");
        assert_eq!(toml_key("kernel-core_x"), "kernel-core_x");
        assert_eq!(toml_key("com.slack.Slack"), "\"com.slack.Slack\"");
        assert_eq!(toml_key("GraphicsMagick-c++"), "\"GraphicsMagick-c++\"");
    }

    #[test]
    fn escapes_strings() {
        assert_eq!(toml_string(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(toml_string("tab\there"), r#""tab\u0009here""#);
    }
}
