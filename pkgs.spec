# Crates are vendored into a second source tarball, see .copr/Makefile.
%bcond check 1

Name:           pkgs
Version:        0.1.0
Release:        1%{?dist}
Summary:        List and search packages across package managers

# pkgs itself is MIT; the rest comes from statically linked crates,
# see LICENSE.dependencies in the package.
SourceLicense:  MIT
License:        MIT AND (MIT OR Apache-2.0) AND (Unlicense OR MIT)
URL:            https://github.com/defermelowie/pkgs
Source0:        %{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.gz

BuildRequires:  cargo-rpm-macros >= 26

%description
pkgs lists the packages you installed and searches for packages across every
package manager available on the system, such as dnf, flatpak, snap, cargo,
pipx, uv, npm and opam. It only reads their output and never installs or
removes anything.

%prep
%autosetup -n %{name}-%{version} -a1
%cargo_prep -v vendor

%build
%cargo_build
%{cargo_license_summary}
%{cargo_license} > LICENSE.dependencies
%{cargo_vendor_manifest}

%install
%cargo_install

%if %{with check}
%check
%cargo_test
%endif

%files
%license LICENSE LICENSE.dependencies cargo-vendor.txt
%doc README.md
%{_bindir}/pkgs

%changelog
* Mon Dec 21 2026 Lowie Deferme - 0.1.0-1
- Initial package
