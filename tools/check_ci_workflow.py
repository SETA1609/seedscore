#!/usr/bin/env python3
"""Check that the GitHub Actions workflow only calls the Python checks.

Rules (AGENTS.md section 10: CI logic stays in Python):
- `.github/workflows/ci.yml` exists;
- it triggers on `pull_request`;
- it checks out the repository with `actions/checkout`;
- it runs `python3 tools/check.py`;
- it sets `GIT_DEFAULT_HASH: sha256`, because this repository uses SHA-256
  object ids and `actions/checkout` fails without it (actions/checkout#1843);
- no `run:` line starts a `cargo` command (cargo runs inside the tool).

Commented-out lines never count. The workflow is read as plain text, so
this tool needs no YAML library.

Usage: python3 tools/check_ci_workflow.py [REPOSITORY_ROOT]
Exits 0 when the workflow passes, 1 and a list of violations otherwise.
Standard library only.
"""

from __future__ import annotations

import enum
import re
import sys
from pathlib import Path

CI_WORKFLOW_RELATIVE_PATH = ".github/workflows/ci.yml"
REQUIRED_CHECK_COMMAND = "python3 tools/check.py"
PULL_REQUEST_TRIGGER = "pull_request"
PULL_REQUEST_TRIGGER_KEY = "pull_request:"
INLINE_TRIGGER_KEY = "on:"
CHECKOUT_ACTION = "actions/checkout"
RUN_LINE_PREFIX = "run:"
LIST_ITEM_PREFIX = "- "
CARGO_COMMAND_PREFIX = "cargo"
COMMENT_PREFIX = "#"
SHA256_OBJECT_FORMAT_SETTING = "GIT_DEFAULT_HASH: sha256"
INLINE_TRIGGER_SEPARATOR_PATTERN = r"[\s,\[\]]+"
DEFAULT_REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
EXIT_CODE_SUCCESS = 0
EXIT_CODE_FAILURE = 1
CI_WORKFLOW_OK_MESSAGE = "CI workflow: OK"


class WorkflowViolation(enum.Enum):
    """One way the CI workflow can break the rules in the module docstring."""

    MISSING_WORKFLOW_FILE = "the workflow file does not exist"
    MISSING_PULL_REQUEST_TRIGGER = "the workflow does not trigger on pull_request"
    MISSING_CHECKOUT_STEP = "the workflow does not check out the repository"
    MISSING_CHECK_STEP = "the workflow does not run python3 tools/check.py"
    MISSING_SHA256_OBJECT_FORMAT = "the workflow does not set GIT_DEFAULT_HASH: sha256"
    CARGO_COMMAND_IN_RUN_LINE = "a run line calls cargo directly instead of tools/check.py"


def list_active_stripped_lines(workflow_text: str) -> list[str]:
    """Return the stripped lines of the workflow, without blank or commented-out lines."""
    active_stripped_lines: list[str] = []
    for raw_line in workflow_text.splitlines():
        stripped_line = raw_line.strip()
        if not stripped_line or stripped_line.startswith(COMMENT_PREFIX):
            continue
        active_stripped_lines.append(stripped_line)
    return active_stripped_lines


def read_run_command_value(stripped_line: str) -> str | None:
    """Return the command after `run:` on a line, or None if the line is not a run line."""
    without_list_item = stripped_line
    if without_list_item.startswith(LIST_ITEM_PREFIX):
        without_list_item = without_list_item[len(LIST_ITEM_PREFIX):].lstrip()
    if not without_list_item.startswith(RUN_LINE_PREFIX):
        return None
    return without_list_item[len(RUN_LINE_PREFIX):].strip()


def declares_pull_request_trigger(stripped_line: str) -> bool:
    """Return True if the line is an inline `on:` list naming pull_request, or a `pull_request:` key."""
    if stripped_line.startswith(PULL_REQUEST_TRIGGER_KEY):
        return True
    if not stripped_line.startswith(INLINE_TRIGGER_KEY):
        return False
    inline_value = stripped_line[len(INLINE_TRIGGER_KEY):]
    inline_tokens = re.split(INLINE_TRIGGER_SEPARATOR_PATTERN, inline_value)
    return PULL_REQUEST_TRIGGER in inline_tokens


def starts_with_cargo_command(run_command_value: str) -> bool:
    """Return True if the run command's first word is `cargo`."""
    command_words = run_command_value.split()
    return bool(command_words) and command_words[0] == CARGO_COMMAND_PREFIX


def find_workflow_violations(workflow_text: str) -> list[WorkflowViolation]:
    """Return every rule the workflow text breaks, in enum order."""
    active_stripped_lines = list_active_stripped_lines(workflow_text)
    run_command_values = [
        run_command_value
        for run_command_value in (read_run_command_value(line) for line in active_stripped_lines)
        if run_command_value is not None
    ]

    violations: list[WorkflowViolation] = []
    if not any(declares_pull_request_trigger(line) for line in active_stripped_lines):
        violations.append(WorkflowViolation.MISSING_PULL_REQUEST_TRIGGER)
    if not any(CHECKOUT_ACTION in line for line in active_stripped_lines):
        violations.append(WorkflowViolation.MISSING_CHECKOUT_STEP)
    if not any(REQUIRED_CHECK_COMMAND in value for value in run_command_values):
        violations.append(WorkflowViolation.MISSING_CHECK_STEP)
    if SHA256_OBJECT_FORMAT_SETTING not in active_stripped_lines:
        violations.append(WorkflowViolation.MISSING_SHA256_OBJECT_FORMAT)
    if any(starts_with_cargo_command(value) for value in run_command_values):
        violations.append(WorkflowViolation.CARGO_COMMAND_IN_RUN_LINE)
    return violations


def find_repository_violations(repository_root: Path) -> list[WorkflowViolation]:
    """Read the workflow under `repository_root` and check it."""
    workflow_path = repository_root / CI_WORKFLOW_RELATIVE_PATH
    if not workflow_path.is_file():
        return [WorkflowViolation.MISSING_WORKFLOW_FILE]
    return find_workflow_violations(workflow_path.read_text(encoding="utf-8"))


def main() -> int:
    """Command line entry point; returns the process exit code."""
    if len(sys.argv) > 1:
        repository_root = Path(sys.argv[1])
    else:
        repository_root = DEFAULT_REPOSITORY_ROOT

    violations = find_repository_violations(repository_root)
    if not violations:
        print(CI_WORKFLOW_OK_MESSAGE)
        return EXIT_CODE_SUCCESS
    for violation in violations:
        print(violation.value)
    return EXIT_CODE_FAILURE


if __name__ == "__main__":
    sys.exit(main())
