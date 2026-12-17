#!/usr/bin/env python3
"""Run every check the repository requires, locally and in CI.

Usage: python3 tools/check.py

Runs, in order, and stops at nothing so you see every failure:
  1. cargo fmt --check
  2. cargo clippy --all-targets -- -D warnings
  3. cargo test                      (library tests)
  4. tools/check_docs.py             (documentation conventions)
  5. Python unit tests in tools/tests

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
    raise NotImplementedError  # implemented in the next commit


def main() -> int:
    raise NotImplementedError  # implemented in the next commit


if __name__ == "__main__":
    sys.exit(main())
