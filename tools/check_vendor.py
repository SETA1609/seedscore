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
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path

CARGO_LOCK_FILE_NAME = "Cargo.lock"
VENDOR_DIRECTORY_NAME = "vendor"
CHECKSUM_FILE_NAME = ".cargo-checksum.json"
PACKAGE_CHECKSUM_KEY = "package"
PACKAGE_TABLE_HEADER = "[[package]]"
LOCK_NAME_KEY = "name"
LOCK_VERSION_KEY = "version"
LOCK_CHECKSUM_KEY = "checksum"
TABLE_HEADER_START_CHARACTER = "["
TOML_STRING_ASSIGNMENT_PATTERN = re.compile(r'^([A-Za-z_][A-Za-z0-9_-]*) = "([^"]*)"$')
PACKAGE_NAME_VERSION_SEPARATOR = "-"
VENDOR_OK_MESSAGE = "Vendor directory: OK"
COMMAND_LINE_ROOT_ARGUMENT_INDEX = 1
SUCCESS_EXIT_CODE = 0
PROBLEMS_EXIT_CODE = 1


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
    package_tables: list[dict[str, str]] = []
    current_package_table: dict[str, str] | None = None
    for raw_line in cargo_lock_text.splitlines():
        if raw_line.startswith(TABLE_HEADER_START_CHARACTER):
            # An unindented table header ends the previous table.
            if raw_line.strip() == PACKAGE_TABLE_HEADER:
                current_package_table = {}
                package_tables.append(current_package_table)
            else:
                current_package_table = None
            continue
        if current_package_table is None:
            continue
        assignment_match = TOML_STRING_ASSIGNMENT_PATTERN.match(raw_line.strip())
        if assignment_match is not None:
            current_package_table[assignment_match.group(1)] = assignment_match.group(2)
    return [
        LockedPackage(
            package_name=package_table[LOCK_NAME_KEY],
            package_version=package_table[LOCK_VERSION_KEY],
            package_checksum=package_table[LOCK_CHECKSUM_KEY],
        )
        for package_table in package_tables
        if LOCK_NAME_KEY in package_table
        and LOCK_VERSION_KEY in package_table
        and LOCK_CHECKSUM_KEY in package_table
    ]


def build_package_subject(package: LockedPackage) -> str:
    """Return `<name>-<version>` for a locked package."""
    return f"{package.package_name}{PACKAGE_NAME_VERSION_SEPARATOR}{package.package_version}"


def find_vendored_directory(vendor_directory: Path, package: LockedPackage) -> Path | None:
    """Return the vendored directory of `package`, if any.

    The versioned name `<name>-<version>` is preferred over `<name>`.
    """
    candidate_directory_names = [build_package_subject(package), package.package_name]
    for candidate_directory_name in candidate_directory_names:
        candidate_directory = vendor_directory / candidate_directory_name
        if candidate_directory.is_dir():
            return candidate_directory
    return None


def read_vendored_package_checksum(package_directory: Path) -> str | None:
    """Return the `package` value of a vendored directory's checksum file.

    Returns None when the file is missing, unreadable, not valid JSON, not an
    object, or has no string `package` value.
    """
    checksum_file_path = package_directory / CHECKSUM_FILE_NAME
    try:
        checksum_document = json.loads(checksum_file_path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    if not isinstance(checksum_document, dict):
        return None
    package_checksum = checksum_document.get(PACKAGE_CHECKSUM_KEY)
    return package_checksum if isinstance(package_checksum, str) else None


def find_vendor_problems(repository_root: Path) -> list[VendorProblem]:
    """Compare `vendor/` under `repository_root` with its `Cargo.lock`.

    Problems come in order: a missing vendor directory (alone), then per
    locked package in lock order (missing or mismatching), then unexpected
    directories sorted by name.
    """
    vendor_directory = repository_root / VENDOR_DIRECTORY_NAME
    if not vendor_directory.is_dir():
        return [VendorProblem(VendorViolation.MISSING_VENDOR_DIRECTORY, VENDOR_DIRECTORY_NAME)]

    cargo_lock_path = repository_root / CARGO_LOCK_FILE_NAME
    if cargo_lock_path.is_file():
        locked_packages = parse_locked_packages(cargo_lock_path.read_text(encoding="utf-8"))
    else:
        locked_packages = []

    problems: list[VendorProblem] = []
    claimed_directory_names: set[str] = set()
    for package in locked_packages:
        package_subject = build_package_subject(package)
        found_directory = find_vendored_directory(vendor_directory, package)
        if found_directory is None:
            problems.append(VendorProblem(VendorViolation.MISSING_PACKAGE, package_subject))
            continue
        claimed_directory_names.add(found_directory.name)
        if read_vendored_package_checksum(found_directory) != package.package_checksum:
            problems.append(VendorProblem(VendorViolation.CHECKSUM_MISMATCH, package_subject))

    unclaimed_directories = sorted(
        (
            entry
            for entry in vendor_directory.iterdir()
            if entry.is_dir() and entry.name not in claimed_directory_names
        ),
        key=lambda entry: entry.name,
    )
    for unclaimed_directory in unclaimed_directories:
        problems.append(VendorProblem(VendorViolation.UNEXPECTED_PACKAGE, unclaimed_directory.name))
    return problems


def main() -> int:
    """Command line entry point; returns the process exit code."""
    if len(sys.argv) > COMMAND_LINE_ROOT_ARGUMENT_INDEX:
        repository_root = Path(sys.argv[COMMAND_LINE_ROOT_ARGUMENT_INDEX])
    else:
        repository_root = Path(__file__).resolve().parent.parent
    problems = find_vendor_problems(repository_root)
    if not problems:
        print(VENDOR_OK_MESSAGE)
        return SUCCESS_EXIT_CODE
    for problem in problems:
        print(f"{problem.violation.value}: {problem.subject}")
    return PROBLEMS_EXIT_CODE


if __name__ == "__main__":
    sys.exit(main())
