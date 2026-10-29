#[cfg(not(unix))]
compile_error!("pkgs only supports Unix-like systems");

mod executable;
mod manager;
mod output;

use std::io;
use std::process::ExitCode;

use clap::builder::PossibleValuesParser;
use clap::{Args, Parser};

use manager::{Package, PackageManager};

#[derive(Parser)]
#[command(version, about = "Package info in one place")]
enum Cli {
    /// List installed packages
    #[command(visible_alias = "li")]
    List {
        #[command(flatten)]
        selection: Selection,
    },
    /// Search for packages
    #[command(visible_alias = "se")]
    Search {
        /// Search query
        query: String,
        #[command(flatten)]
        selection: Selection,
    },
    /// Show which package managers are available
    #[command(visible_alias = "ma")]
    Managers,
}

#[derive(Args)]
struct Selection {
    /// Only use these package managers (comma-separated or repeated)
    #[arg(
        short,
        long = "manager",
        value_name = "NAME",
        value_delimiter = ',',
        value_parser = PossibleValuesParser::new(manager::names()),
    )]
    managers: Vec<String>,
}

fn main() -> ExitCode {
    match Cli::parse() {
        Cli::List { selection } => run(&selection, |pm| pm.list()),
        Cli::Search { query, selection } => run(&selection, |pm| pm.search(&query)),
        Cli::Managers => managers(),
    }
}

/// Runs `op` on every selected and detected package manager and prints the results.
fn run(
    selection: &Selection,
    op: impl Fn(&dyn PackageManager) -> io::Result<Vec<Package>>,
) -> ExitCode {
    let names: Vec<&str> = if selection.managers.is_empty() {
        manager::names().collect()
    } else {
        selection.managers.iter().map(String::as_str).collect()
    };
    let managers = manager::detect(&names);
    let mut status = ExitCode::SUCCESS;

    // Explicitly requested managers that are not available.
    for name in &selection.managers {
        if !managers.iter().any(|pm| pm.name() == name) {
            eprintln!("Package manager not found: {name}");
            status = ExitCode::FAILURE;
        }
    }
    if managers.is_empty() {
        eprintln!("No supported package manager found");
        return ExitCode::FAILURE;
    }

    let mut results = Vec::new();
    for pm in &managers {
        match op(pm.as_ref()) {
            Ok(packages) => results.push((pm.name(), packages)),
            // Operation not offered by this package manager, skip it.
            Err(err) if err.kind() == io::ErrorKind::Unsupported => {}
            Err(err) => {
                eprintln!("Failed to query {}: {err}", pm.name());
                status = ExitCode::FAILURE;
            }
        }
    }
    finish(output::packages(&results), status)
}

fn managers() -> ExitCode {
    finish(output::managers(&manager::availability()), ExitCode::SUCCESS)
}

/// Turns the result of printing into the exit code, reporting write errors.
fn finish(printed: io::Result<()>, status: ExitCode) -> ExitCode {
    match printed {
        Ok(()) => status,
        // Reader went away (e.g. `pkgs list | head`), nothing more to print.
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => status,
        Err(err) => {
            eprintln!("Failed to write output: {err}");
            ExitCode::FAILURE
        }
    }
}
