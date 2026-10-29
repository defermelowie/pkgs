#[cfg(not(unix))]
compile_error!("pkgs only supports Unix-like systems");

mod executable;
mod manager;
mod output;

use std::io;
use std::panic;
use std::process::ExitCode;
use std::thread;

use clap::builder::PossibleValuesParser;
use clap::{Args, Parser, Subcommand};

use manager::{Package, PackageManager};
use output::Format;

#[derive(Parser)]
#[command(version, about = "Package info in one place")]
struct Cli {
    #[command(flatten)]
    selection: Selection,

    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// List installed packages
    #[command(visible_alias = "li")]
    List {
        #[command(flatten)]
        options: Options,
    },
    /// Search for packages
    #[command(visible_alias = "se")]
    Search {
        /// Search query
        query: String,
        #[command(flatten)]
        options: Options,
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
        global = true,
        value_name = "NAME",
        value_delimiter = ',',
        value_parser = PossibleValuesParser::new(manager::names()),
    )]
    managers: Vec<String>,
}

impl Selection {
    /// The selected manager names, or all supported ones if none were given.
    fn names(&self) -> Vec<&str> {
        if self.managers.is_empty() {
            manager::names().collect()
        } else {
            self.managers.iter().map(String::as_str).collect()
        }
    }
}

#[derive(Args)]
struct Options {
    /// Output format
    #[arg(short, long, value_enum, default_value = "table")]
    format: Format,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let selection = &cli.selection;
    match cli.action {
        Action::List { options } => run(selection, &options, |pm| pm.list()),
        Action::Search { query, options } => run(selection, &options, |pm| pm.search(&query)),
        Action::Managers => managers(selection),
    }
}

/// Runs `op` on every selected and detected package manager in parallel and prints the results.
fn run(
    selection: &Selection,
    options: &Options,
    op: impl Fn(&dyn PackageManager) -> io::Result<Vec<Package>> + Sync,
) -> ExitCode {
    let managers = manager::detect(&selection.names());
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
    for (pm, outcome) in managers.iter().zip(in_parallel(&managers, &op)) {
        match outcome {
            Ok(packages) => results.push((pm.name(), packages)),
            // Operation not offered by this package manager, skip it.
            Err(err) if err.kind() == io::ErrorKind::Unsupported => {}
            Err(err) => {
                eprintln!("Failed to query {}: {err}", pm.name());
                status = ExitCode::FAILURE;
            }
        }
    }
    finish(output::packages(&results, options.format), status)
}

/// Runs `op` on every manager on its own thread, returning the outcomes in the same order.
fn in_parallel<T: Send>(
    managers: &[Box<dyn PackageManager>],
    op: &(impl Fn(&dyn PackageManager) -> T + Sync),
) -> Vec<T> {
    thread::scope(|scope| {
        let handles: Vec<_> = managers
            .iter()
            .map(|pm| scope.spawn(|| op(pm.as_ref())))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|err| panic::resume_unwind(err))
            })
            .collect()
    })
}

/// Prints the availability of the selected package managers.
///
/// Fails if any explicitly selected package manager is not available.
fn managers(selection: &Selection) -> ExitCode {
    let availability = manager::availability(&selection.names());
    let missing = availability.iter().any(|(_, path)| path.is_none());
    let status = if !selection.managers.is_empty() && missing {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };
    finish(output::managers(&availability), status)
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
