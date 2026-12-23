"""Tests for tools/check_ci_workflow.py."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

import check_ci_workflow
from check_ci_workflow import WorkflowViolation

REPOSITORY_ROOT = Path(__file__).resolve().parent.parent.parent
VALID_WORKFLOW_FIXTURE = """\
name: CI
on:
  pull_request:
  push:
    branches: [main]
jobs:
  checks:
    runs-on: ubuntu-latest
    env:
      GIT_DEFAULT_HASH: sha256
    steps:
      - uses: actions/checkout@v4
      - run: rustup show active-toolchain || rustup toolchain install
      - uses: actions/setup-python@v5
        with:
          python-version: "3"
      - run: python3 tools/check.py
"""
WORKFLOW_WITHOUT_TRIGGER_FIXTURE = VALID_WORKFLOW_FIXTURE.replace("  pull_request:\n", "")
WORKFLOW_WITHOUT_CHECKOUT_FIXTURE = VALID_WORKFLOW_FIXTURE.replace(
    "      - uses: actions/checkout@v4\n", ""
)
WORKFLOW_WITHOUT_CHECK_STEP_FIXTURE = VALID_WORKFLOW_FIXTURE.replace(
    "      - run: python3 tools/check.py\n", ""
)
WORKFLOW_WITHOUT_SHA256_FIXTURE = VALID_WORKFLOW_FIXTURE.replace(
    "    env:\n      GIT_DEFAULT_HASH: sha256\n", ""
)
WORKFLOW_WITH_CARGO_FIXTURE = VALID_WORKFLOW_FIXTURE + "      - run: cargo test\n"


class FindWorkflowViolationsTests(unittest.TestCase):
    def test_valid_workflow_has_no_violations(self) -> None:
        self.assertEqual(check_ci_workflow.find_workflow_violations(VALID_WORKFLOW_FIXTURE), [])

    def test_missing_pull_request_trigger_is_reported(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(WORKFLOW_WITHOUT_TRIGGER_FIXTURE),
            [WorkflowViolation.MISSING_PULL_REQUEST_TRIGGER],
        )

    def test_missing_checkout_is_reported(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(WORKFLOW_WITHOUT_CHECKOUT_FIXTURE),
            [WorkflowViolation.MISSING_CHECKOUT_STEP],
        )

    def test_missing_check_step_is_reported(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(WORKFLOW_WITHOUT_CHECK_STEP_FIXTURE),
            [WorkflowViolation.MISSING_CHECK_STEP],
        )

    def test_missing_sha256_object_format_is_reported(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(WORKFLOW_WITHOUT_SHA256_FIXTURE),
            [WorkflowViolation.MISSING_SHA256_OBJECT_FORMAT],
        )

    def test_cargo_in_run_line_is_reported(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(WORKFLOW_WITH_CARGO_FIXTURE),
            [WorkflowViolation.CARGO_COMMAND_IN_RUN_LINE],
        )

    def test_empty_workflow_reports_every_missing_part(self) -> None:
        self.assertEqual(
            check_ci_workflow.find_workflow_violations(""),
            [
                WorkflowViolation.MISSING_PULL_REQUEST_TRIGGER,
                WorkflowViolation.MISSING_CHECKOUT_STEP,
                WorkflowViolation.MISSING_CHECK_STEP,
                WorkflowViolation.MISSING_SHA256_OBJECT_FORMAT,
            ],
        )


class FindRepositoryViolationsTests(unittest.TestCase):
    def test_missing_workflow_file_is_reported(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            self.assertEqual(
                check_ci_workflow.find_repository_violations(Path(temporary_directory)),
                [WorkflowViolation.MISSING_WORKFLOW_FILE],
            )

    def test_this_repository_workflow_passes(self) -> None:
        self.assertEqual(check_ci_workflow.find_repository_violations(REPOSITORY_ROOT), [])


if __name__ == "__main__":
    unittest.main()
