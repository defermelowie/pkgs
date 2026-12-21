# Builds the source RPM for COPR's "make srpm" SCM method, see
# https://docs.pagure.org/copr.copr/user_documentation.html#make-srpm
# COPR runs this as root, with network access, in a clean Fedora chroot:
#   make -f .copr/Makefile srpm outdir=<dir> spec=<spec>
# The binary build that follows runs offline, so every crate is vendored here.

top := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
outdir ?= $(top)
version := $(shell sed -n 's/^version = "\(.*\)"/\1/p' $(top)/Cargo.toml | head -n1)
spec_version := $(shell sed -n 's/^Version: *//p' $(top)/pkgs.spec)
work := $(shell mktemp -d)

.PHONY: srpm
srpm:
	@test "$(version)" = "$(spec_version)" || \
		{ echo "Cargo.toml version $(version) does not match pkgs.spec version $(spec_version)" >&2; exit 1; }
	command -v cargo >/dev/null && command -v rpmbuild >/dev/null && command -v git >/dev/null || \
		dnf -y install cargo rpm-build git
	git config --global --add safe.directory $(top)
	git -C $(top) archive --format=tar.gz --prefix=pkgs-$(version)/ -o $(work)/pkgs-$(version).tar.gz HEAD
	cd $(top) && cargo vendor --locked --versioned-dirs $(work)/vendor >/dev/null
	tar -C $(work) -czf $(work)/pkgs-$(version)-vendor.tar.gz vendor
	rpmbuild -bs $(top)/pkgs.spec \
		--define "_sourcedir $(work)" --define "_srcrpmdir $(outdir)"
	rm -rf $(work)
