# pkgs

Package info in one place: list and search packages across all package managers on a Unix system.

## Usage

Install on Fedora from [COPR](https://copr.fedorainfracloud.org/coprs/lowide/pkgs/):

```sh
sudo dnf copr enable lowide/pkgs
sudo dnf install pkgs
```

Or install with cargo:

```sh
cargo install --git https://github.com/defermelowie/pkgs
```

List the packages you installed, across every package manager that is available:

```console
$ pkgs list
MANAGER  NAME            VERSION
dnf      bat             0.26.1-4.fc43
dnf      helix           25.07.1-13.fc43
cargo    cargo-expand    1.0.127
pipx     codespell       2.4.3
flatpak  org.gimp.GIMP   3.2.6
```

Search for packages:

```console
$ pkgs search ripgrep
MANAGER  NAME                VERSION
dnf      ripgrep
dnf      ripgrep-edit
dnf      ripgrep-edit-emacs
cargo    ripgrep             15.2.0
cargo    gist-search         1.3.2
```

Show which package managers are supported and which of them were found:

```console
$ pkgs managers
● dnf      /usr/bin/dnf
○ zypper
○ apk
● cargo    ~/.cargo/bin/cargo
● pipx     /usr/bin/pipx
...
```

| Command | Alias | Description |
|---|---|---|
| `pkgs list` | `pkgs li` | List installed packages |
| `pkgs search <query>` | `pkgs se` | Search for packages |
| `pkgs managers` | `pkgs ma` | Show which package managers are available |

Options:

- `-m, --manager <NAME>`: only use these package managers, comma-separated or repeated (`-m dnf,cargo` or `-m dnf -m cargo`).
  It can be given before or after the command. With `pkgs managers`, the exit code is 1 if any selected manager is missing.
- `-f, --format <FORMAT>` (`list` and `search`): `table` (default), `toml`, `json` or `xml`.

```console
$ pkgs -m pipx list -f toml
[pipx]
codespell = "2.4.3"
mypy = "2.0.0"
```

In the toml and json output, a package that is installed in several versions (e.g. multiple kernels) maps to an array of
versions. A package without a version (e.g. in dnf search results) has an empty version.

## Description

`pkgs` finds the supported package managers on `PATH`, runs the matching command of each of them in parallel and combines
their output. It does not install or remove anything.

| Manager | `list` shows | `search` |
|---|---|---|
| dnf | packages installed by the user, not dependencies or packages from the OS installer | yes, without versions |
| zypper | packages selected by the user | yes |
| apk | packages in `/etc/apk/world` (requires apk-tools 3) | yes, by name |
| cargo | crates installed with `cargo install` | yes |
| pipx | installed applications | no |
| uv | tools installed with `uv tool install` | no |
| opam | root packages of the current switch, not dependencies | yes |
| alr | crates installed with `alr install` in the default prefix (`~/.alire`), not dependencies | yes, by name or executable |
| npm | global packages, without the bundled `npm` and `corepack` | yes |
| flatpak | installed applications, not runtimes | yes |
| snap | installed snaps, not bases, `core` or `snapd` | yes |

Managers that cannot search are skipped by `pkgs search`. If a package manager fails, its error is printed and the others
still produce output; the exit code is then 1.

## Extending

Adding a package manager takes three steps.

**1. Implement it** in `src/manager/<name>.rs`, implementing the `PackageManager` trait. Keep the parsing specific to the
tool, and prefer output that is meant for scripts (an explicit output format, JSON or XML) over output meant for people:

```rust
use std::io;
use std::path::Path;

use super::{Package, PackageManager};
use crate::executable::Executable;

/// Packages installed with `foo`.
pub struct Foo {
    exe: Executable,
}

impl Foo {
    pub const NAME: &str = "foo";

    /// Returns a `Foo` if `foo` is available on the system.
    pub fn detect() -> Option<Self> {
        Executable::find("foo").map(|exe| Self { exe })
    }
}

impl PackageManager for Foo {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn path(&self) -> &Path {
        self.exe.path()
    }

    /// Lists the packages the user installed, not their dependencies.
    fn list(&self) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["list", "--color=never"])?;
        Ok(parse_list(&stdout))
    }

    /// Return `Err(io::ErrorKind::Unsupported.into())` if the manager cannot search.
    fn search(&self, query: &str) -> io::Result<Vec<Package>> {
        let stdout = self.exe.output(["search", "--color=never", query])?;
        Ok(parse_list(&stdout))
    }
}
```

`Executable::output` fails if the command exits with a non-zero code; use `output_accepting` if the tool uses an exit code
for e.g. "nothing found". Add unit tests for the parse functions, with sample output of the real tool.

**2. Register it** in `MANAGERS` in `src/manager.rs` (and add `mod <name>;`). Its position there is the order in which
`pkgs` queries and prints the managers.

**3. Add an integration test** in `scripts/`, which installs a few packages and checks `pkgs` against them with the helpers
in `scripts/assert.sh` (`detected`, `listed`, `unlisted`, `found`, `nothing`):

- A cross-distribution manager gets a `scripts/<name>.sh` that runs directly on GitHub's `ubuntu-latest` runner. Add it to
  the `tool` matrix in `.github/workflows/integration.yml`.
- A manager tied to one distribution gets checks in that distribution's script (or a new one), which runs in a container of
  that distribution. Add it to the `distro` matrix. These scripts also run locally:

  ```sh
  cargo build
  podman run --rm \
    -v ./target/debug/pkgs:/usr/local/bin/pkgs:ro,z \
    -v ./scripts:/scripts:ro,z \
    fedora:latest /scripts/fedora.sh
  ```

Before opening a pull request, run `cargo fmt`, `cargo clippy --all-targets` and `cargo test`.


## Releasing

Every `v*` tag is built into the [COPR](https://copr.fedorainfracloud.org/coprs/lowide/pkgs/) repository, from
`pkgs.spec` and `.copr/Makefile`, which vendors all crates so the RPM builds offline.

1. Bump `version` in `Cargo.toml` and `Version` in `pkgs.spec` (the build fails if they differ), and add a `%changelog`
   entry.
2. Commit, then tag and push: `git tag v0.2.0 && git push origin v0.2.0`.
