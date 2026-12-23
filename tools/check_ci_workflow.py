#!/usr/bin/env python3
"""Check that the GitHub Actions workflow only calls the Python checks.

Rules (AGENTS.md section 10: CI logic stays in Python):
- `.github/workflows/ci.yml` exists;
- it triggers on `pull_request`;
- it checks out the repository with `actions/checkout`;
- it runs `python3 tools/check.py`;
- no `run:` line starts a `cargo` command (cargo runs inside the tool).

Commented-out lines never count. The workflow is read as plain text, so
this tool needs no YAML library.

Usage: python3 tools/check_ci_workflow.py [REPOSITORY_ROOT]
Exits 0 when the workflow passes, 1 and a list of violations otherwise.
Standard library only.
"""

from __future__ import annotations

import enum
import sys
from pathlib import Path

CI_WORKFLOW_RELATIVE_PATH = ".github/workflows/ci.yml"
REQUIRED_CHECK_COMMAND = "python3 tools/check.py"
PULL_REQUEST_TRIGGER = "pull_request"
CHECKOUT_ACTION = "actions/checkout"
RUN_LINE_PREFIX = "run:"
CARGO_COMMAND_PREFIX = "cargo"
COMMENT_PREFIX = "#"


class WorkflowViolation(enum.Enum):
    """One way the CI workflow can break the rules in the module docstring."""

    MISSING_WORKFLOW_FILE = "the workflow file does not exist"
    MISSING_PULL_REQUEST_TRIGGER = "the workflow does not trigger on pull_request"
    MISSING_CHECKOUT_STEP = "the workflow does not check out the repository"
    MISSING_CHECK_STEP = "the workflow does not run python3 tools/check.py"
    CARGO_COMMAND_IN_RUN_LINE = "a run line calls cargo directly instead of tools/check.py"


def find_workflow_violations(workflow_text: str) -> list[WorkflowViolation]:
    """Return every rule the workflow text breaks, in enum order."""
    raise NotImplementedError("DO_S02_I07: implemented in the next commit")


def find_repository_violations(repository_root: Path) -> list[WorkflowViolation]:
    """Read the workflow under `repository_root` and check it."""
    raise NotImplementedError("DO_S02_I07: implemented in the next commit")


def main() -> int:
    """Command line entry point; returns the process exit code."""
    raise NotImplementedError("DO_S02_I07: implemented in the next commit")


if __name__ == "__main__":
    sys.exit(main())
