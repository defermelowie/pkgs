use std::io::{self, BufWriter, Write};
use std::iter;
use std::path::PathBuf;

use crate::manager::Package;

/// Separator between table columns.
const GAP: &str = "  ";

/// Prints packages as a `MANAGER NAME VERSION` table. Prints nothing if there are no packages.
pub fn packages(results: &[(&str, Vec<Package>)]) -> io::Result<()> {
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
