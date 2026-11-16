mod alr;
mod apk;
mod cargo;
mod dnf;
mod flatpak;
mod npm;
mod opam;
mod pipx;
mod snap;
mod uv;
mod zypper;

use std::io;
use std::path::{Path, PathBuf};

/// A package as reported by a package manager.
#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    /// Not every package manager reports a version (e.g. in search results).
    pub version: Option<String>,
}

/// Common interface for package managers (dnf, flatpak, cargo, ...).
///
/// To add a new package manager, implement this trait and register it in [`MANAGERS`].
/// Package managers are queried from multiple threads, hence the `Sync` bound.
pub trait PackageManager: Sync {
    /// Display name of the package manager.
    fn name(&self) -> &str;

    /// Path of the executable backing this package manager.
    fn path(&self) -> &Path;

    /// Lists installed packages.
    fn list(&self) -> io::Result<Vec<Package>>;

    /// Searches available packages matching `query`.
    ///
    /// Returns an [`io::ErrorKind::Unsupported`] error if the package manager cannot search.
    fn search(&self, query: &str) -> io::Result<Vec<Package>>;
}

/// A supported package manager and how to detect it.
struct Entry {
    name: &'static str,
    detect: fn() -> Option<Box<dyn PackageManager>>,
}

/// All supported package managers.
const MANAGERS: &[Entry] = &[
    Entry {
        name: dnf::Dnf::NAME,
        detect: || boxed(dnf::Dnf::detect()),
    },
    Entry {
        name: zypper::Zypper::NAME,
        detect: || boxed(zypper::Zypper::detect()),
    },
    Entry {
        name: apk::Apk::NAME,
        detect: || boxed(apk::Apk::detect()),
    },
    Entry {
        name: cargo::Cargo::NAME,
        detect: || boxed(cargo::Cargo::detect()),
    },
    Entry {
        name: pipx::Pipx::NAME,
        detect: || boxed(pipx::Pipx::detect()),
    },
    Entry {
        name: uv::Uv::NAME,
        detect: || boxed(uv::Uv::detect()),
    },
    Entry {
        name: opam::Opam::NAME,
        detect: || boxed(opam::Opam::detect()),
    },
    Entry {
        name: alr::Alr::NAME,
        detect: || boxed(alr::Alr::detect()),
    },
    Entry {
        name: npm::Npm::NAME,
        detect: || boxed(npm::Npm::detect()),
    },
    Entry {
        name: flatpak::Flatpak::NAME,
        detect: || boxed(flatpak::Flatpak::detect()),
    },
    Entry {
        name: snap::Snap::NAME,
        detect: || boxed(snap::Snap::detect()),
    },
];

/// Names of all supported package managers.
pub fn names() -> impl Iterator<Item = &'static str> {
    MANAGERS.iter().map(|m| m.name)
}

/// Returns the package managers named in `names` that are available on this system.
pub fn detect(names: &[&str]) -> Vec<Box<dyn PackageManager>> {
    selected(names).filter_map(|m| (m.detect)()).collect()
}

/// Returns the name of each package manager in `names` and, if it is available on this
/// system, the path of its executable.
pub fn availability(names: &[&str]) -> Vec<(&'static str, Option<PathBuf>)> {
    selected(names)
        .map(|m| (m.name, (m.detect)().map(|pm| pm.path().to_path_buf())))
        .collect()
}

/// The registry entries for the package managers named in `names`, in registry order.
fn selected<'a>(names: &'a [&str]) -> impl Iterator<Item = &'static Entry> + 'a {
    MANAGERS.iter().filter(|m| names.contains(&m.name))
}

fn boxed<M: PackageManager + 'static>(manager: Option<M>) -> Option<Box<dyn PackageManager>> {
    manager.map(|m| Box::new(m) as _)
}
