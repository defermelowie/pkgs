#[cfg(not(unix))]
compile_error!("pkgs only supports Unix-like systems");

mod executable;
mod manager;

use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;

use manager::{Package, PackageManager};

#[derive(Parser)]
#[command(version, about = "Package info in one place")]
enum Cli {
    /// List installed packages
    #[command(visible_alias = "li")]
    List,
    /// Search for packages
    #[command(visible_alias = "se")]
    Search {
        /// Search query
        query: String,
    },
    /// Show which package managers are available
    #[command(visible_alias = "ma")]
    Managers,
}

fn main() -> ExitCode {
    match Cli::parse() {
        Cli::List => run(|pm| pm.list()),
        Cli::Search { query } => run(|pm| pm.search(&query)),
        Cli::Managers => managers(),
    }
}

/// Runs `op` on every detected package manager and prints the results.
fn run(op: impl Fn(&dyn PackageManager) -> io::Result<Vec<Package>>) -> ExitCode {
    let managers = manager::detect();
    if managers.is_empty() {
        eprintln!("No supported package manager found");
        return ExitCode::FAILURE;
    }

    let mut status = ExitCode::SUCCESS;
    for pm in &managers {
        match op(pm.as_ref()) {
            Ok(packages) => match print_packages(pm.name(), &packages) {
                Ok(()) => {}
                // Reader went away (e.g. `pkgs list | head`), nothing more to print.
                Err(err) if err.kind() == io::ErrorKind::BrokenPipe => return status,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::FAILURE;
                }
            },
            // Operation not offered by this package manager, skip it.
            Err(err) if err.kind() == io::ErrorKind::Unsupported => {}
            Err(err) => {
                eprintln!("{}: {err}", pm.name());
                status = ExitCode::FAILURE;
            }
        }
    }
    status
}

fn managers() -> ExitCode {
    for (name, path) in manager::availability() {
        match path {
            Some(path) => println!("● {name:<8} {}", path.display()),
            None => println!("○ {name}"),
        }
    }
    ExitCode::SUCCESS
}

fn print_packages(manager: &str, packages: &[Package]) -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    writeln!(out, "[{manager}]")?;
    for pkg in packages {
        match &pkg.version {
            Some(version) => writeln!(out, "{} {version}", pkg.name)?,
            None => writeln!(out, "{}", pkg.name)?,
        }
    }
    out.flush()
}
