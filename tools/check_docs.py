#!/usr/bin/env python3
"""Check the repository's documentation conventions (see AGENTS.md).

Rules checked:
- every Markdown file has `_Last updated: YYYY-MM-DDTHH:MM:SSZ_` (UTC)
  directly under its `# Title`;
- issue files are named `ROLE_SNN_INN-short-title.md`, use a role from
  docs/roles.md, start their title with the ID, and are listed by an
  existing story; story and issue numbers are unique;
- the issue folder is the only status: no `Status:` line, open issues have
  no `Reason:`, closed issues have `Reason: done|deferred|not-doing - ...`;
- every story is linked from docs/roadmap.md;
- the retired docs/plans/ folder does not exist (one plan per branch).

Usage: python3 tools/check_docs.py [REPOSITORY_ROOT]
Exits 0 when everything passes, 1 and a list of violations otherwise.
Standard library only.
"""

from __future__ import annotations

import enum
import sys
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

MARKDOWN_SUFFIX = ".md"
TITLE_PREFIX = "# "
TIMESTAMP_PREFIX = "_Last updated: "
TIMESTAMP_SUFFIX = "_"
UTC_TIMESTAMP_FORMAT = "%Y-%m-%dT%H:%M:%SZ"
UTC_TIMESTAMP_PATTERN_FOR_HUMANS = "YYYY-MM-DDTHH:MM:SSZ"
STATUS_PREFIX = "Status:"
REASON_PREFIX = "Reason:"
ISSUES_DIRECTORY = "issues"
STORIES_DIRECTORY = "stories"
ROLES_DOCUMENT_PATH = "docs/roles.md"
ROADMAP_DOCUMENT_PATH = "docs/roadmap.md"
RETIRED_PLANS_DIRECTORY_PATH = "docs/plans"
FOLDER_INDEX_FILE_NAME = "README.md"
SKIPPED_DIRECTORY_NAMES = frozenset({"target", ".git", "__pycache__"})
ISSUE_ID_SEPARATOR = "_"
ISSUE_SLUG_SEPARATOR = "-"
STORY_PREFIX = "S"
ISSUE_NUMBER_PREFIX = "I"
SEQUENCE_NUMBER_DIGITS = 2
TABLE_CELL_SEPARATOR = "|"


class IssueFolder(enum.Enum):
    """The folder an issue lives in; this alone decides whether it is open."""

    OPEN = "open"
    CLOSED = "closed"


class ClosingKind(enum.Enum):
    """Why a closed issue was closed: the first word of its `Reason:` line."""

    DONE = "done"
    DEFERRED = "deferred"
    NOT_DOING = "not-doing"


@dataclass(frozen=True)
class IssueId:
    """An issue identifier such as `DE_S01_I01`: owning role, story, issue."""

    role_code: str
    story_code: str
    issue_code: str

    @property
    def full_id(self) -> str:
        return ISSUE_ID_SEPARATOR.join((self.role_code, self.story_code, self.issue_code))


@dataclass(frozen=True)
class StoryFile:
    """One story file from `stories/`."""

    story_code: str
    file_name: str
    file_contents: str


def is_utc_timestamp(candidate_timestamp: str) -> bool:
    """True for an ISO 8601 UTC timestamp like `2026-12-17T13:25:00Z`."""
    raise NotImplementedError  # implemented in the next commit


def check_timestamp(file_contents: str) -> str | None:
    """Return a problem description, or None if the timestamp rule holds."""
    raise NotImplementedError  # implemented in the next commit


def _is_sequence_code(candidate_code: str, expected_prefix: str) -> bool:
    """True for codes like `S01` or `I07`: one prefix letter and two digits."""
    raise NotImplementedError  # implemented in the next commit


def parse_issue_file_stem(file_stem: str) -> IssueId | None:
    """Parse a file stem like `DE_S01_I01-short-title` into its issue ID."""
    raise NotImplementedError  # implemented in the next commit


def _find_prefixed_value(file_contents: str, prefix: str) -> str | None:
    raise NotImplementedError  # implemented in the next commit


def check_issue_against_folder(issue_folder: IssueFolder, file_contents: str) -> str | None:
    """Return a problem description, or None if the folder-is-status rule holds."""
    raise NotImplementedError  # implemented in the next commit


def read_known_role_codes(repository_root: Path) -> set[str]:
    """Role codes from the first column of the table in docs/roles.md."""
    raise NotImplementedError  # implemented in the next commit


def collect_markdown_files(directory: Path) -> list[Path]:
    """All Markdown files below a directory, skipping build and VCS folders."""
    raise NotImplementedError  # implemented in the next commit


def read_story_files(repository_root: Path) -> list[StoryFile]:
    raise NotImplementedError  # implemented in the next commit


def _relative(path: Path, repository_root: Path) -> str:
    raise NotImplementedError  # implemented in the next commit


def collect_violations(repository_root: Path) -> list[str]:
    """Run every documentation check and return all problems found."""
    raise NotImplementedError  # implemented in the next commit


def main(command_line_arguments: list[str]) -> int:
    raise NotImplementedError  # implemented in the next commit


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
