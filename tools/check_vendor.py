#!/usr/bin/env python3
"""Check that `vendor/` matches `Cargo.lock` (offline builds, DO_S02_I08).

Problems reported:
- `vendor/` does not exist;
- a locked registry package has no vendored copy (`vendor/<name>` or
  `vendor/<name>-<version>`);
- a vendored copy's `.cargo-checksum.json` `package` value differs from
  the checksum in `Cargo.lock`;
- a vendored directory belongs to no locked package.

Packages without a `checksum` in `Cargo.lock` (the workspace itself, path
dependencies) are ignored. The lock file is read as plain text.

Usage: python3 tools/check_vendor.py [REPOSITORY_ROOT]
Exits 0 when the vendor directory matches, 1 and a list of problems
otherwise. Standard library only.
"""

from __future__ import annotations

import enum
import sys
from dataclasses import dataclass
from pathlib import Path

CARGO_LOCK_FILE_NAME = "Cargo.lock"
VENDOR_DIRECTORY_NAME = "vendor"
CHECKSUM_FILE_NAME = ".cargo-checksum.json"
PACKAGE_CHECKSUM_KEY = "package"
PACKAGE_TABLE_HEADER = "[[package]]"


class VendorViolation(enum.Enum):
    """One way `vendor/` can disagree with `Cargo.lock`."""

    MISSING_VENDOR_DIRECTORY = "the vendor directory does not exist"
    MISSING_PACKAGE = "a locked package has no vendored copy"
    CHECKSUM_MISMATCH = "a vendored package's checksum differs from Cargo.lock"
    UNEXPECTED_PACKAGE = "a vendored directory is not in Cargo.lock"


@dataclass(frozen=True)
class LockedPackage:
    """A registry package listed in `Cargo.lock`."""

    package_name: str
    package_version: str
    package_checksum: str


@dataclass(frozen=True)
class VendorProblem:
    """One violation and the package or directory it is about.

    `subject` is `<name>-<version>` for a locked package and the directory
    name for an unexpected vendored directory.
    """

    violation: VendorViolation
    subject: str


def parse_locked_packages(cargo_lock_text: str) -> list[LockedPackage]:
    """Return the packages that have a checksum, in lock file order."""
    raise NotImplementedError("DO_S02_I08: implemented in the next commit")


def find_vendor_problems(repository_root: Path) -> list[VendorProblem]:
    """Compare `vendor/` under `repository_root` with its `Cargo.lock`.

    Problems come in order: a missing vendor directory (alone), then per
    locked package in lock order (missing or mismatching), then unexpected
    directories sorted by name.
    """
    raise NotImplementedError("DO_S02_I08: implemented in the next commit")


def main() -> int:
    """Command line entry point; returns the process exit code."""
    raise NotImplementedError("DO_S02_I08: implemented in the next commit")


if __name__ == "__main__":
    sys.exit(main())
