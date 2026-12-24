#!/usr/bin/env python3
"""Run every check the repository requires, locally and in CI.

Usage: python3 tools/check.py

Runs, in order, and stops at nothing so you see every failure:
  1. validate_song.py                (JSON example against the song schema)
  2. cargo fmt --check
  3. cargo clippy --all-targets -- -D warnings
  4. cargo test                      (library tests)
  5. tools/check_docs.py             (documentation conventions)
  6. Python unit tests in tools/tests

Exits 0 only when all checks pass. Standard library only.
"""

from __future__ import annotations

import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
TOOLS_DIRECTORY = REPOSITORY_ROOT / "tools"
PASSED_LABEL = "PASS"
FAILED_LABEL = "FAIL"


@dataclass(frozen=True)
class CheckCommand:
    """One named check and the command line that runs it."""

    check_name: str
    command_line: tuple[str, ...]


CHECK_COMMANDS = (
    CheckCommand("song schema", (sys.executable, str(TOOLS_DIRECTORY / "validate_song.py"), "examples/song.json")),
    CheckCommand("rustfmt", ("cargo", "fmt", "--check")),
    CheckCommand("clippy", ("cargo", "clippy", "--all-targets", "--", "-D", "warnings")),
    CheckCommand("cargo test", ("cargo", "test")),
    CheckCommand("docs conventions", (sys.executable, str(TOOLS_DIRECTORY / "check_docs.py"))),
    CheckCommand(
        "python tool tests",
        (
            sys.executable,
            "-m",
            "unittest",
            "discover",
            "--start-directory",
            str(TOOLS_DIRECTORY / "tests"),
            "--top-level-directory",
            str(TOOLS_DIRECTORY),
        ),
    ),
)


def run_check(check_command: CheckCommand) -> bool:
    print(f"==> {check_command.check_name}: {' '.join(check_command.command_line)}", flush=True)
    completed_process = subprocess.run(check_command.command_line, cwd=REPOSITORY_ROOT)
    return completed_process.returncode == 0


def main() -> int:
    check_results = [(check_command, run_check(check_command)) for check_command in CHECK_COMMANDS]
    print("\nSummary:")
    for check_command, check_passed in check_results:
        print(f"  {PASSED_LABEL if check_passed else FAILED_LABEL}  {check_command.check_name}")
    all_checks_passed = all(check_passed for _, check_passed in check_results)
    return 0 if all_checks_passed else 1


if __name__ == "__main__":
    sys.exit(main())
