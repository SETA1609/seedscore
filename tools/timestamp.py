#!/usr/bin/env python3
"""Print or apply the UTC `_Last updated:_` timestamp used in every doc.

Usage:
  python3 tools/timestamp.py                 # print the current UTC timestamp
  python3 tools/timestamp.py FILE.md [...]   # set FILE.md's timestamp to now

The timestamp line sits directly under the `# Title` line (see AGENTS.md).
If a file has no timestamp line yet, one is inserted after the title.
Standard library only.
"""

from __future__ import annotations

import sys
from datetime import datetime, timezone
from pathlib import Path

TITLE_PREFIX = "# "
TIMESTAMP_PREFIX = "_Last updated: "
TIMESTAMP_SUFFIX = "_"
UTC_TIMESTAMP_FORMAT = "%Y-%m-%dT%H:%M:%SZ"


def current_utc_timestamp() -> str:
    """The current time in UTC, formatted like `2026-12-17T13:25:00Z`."""
    raise NotImplementedError  # implemented in the next commit


def format_timestamp_line(utc_timestamp: str) -> str:
    raise NotImplementedError  # implemented in the next commit


def update_timestamp_line(file_contents: str, utc_timestamp: str) -> str:
    """Return the file contents with its timestamp line set to `utc_timestamp`.

    Replaces the first existing timestamp line, or inserts one (with blank
    lines around it) after the `# Title` line. Raises ValueError when the
    file does not start with a title.
    """
    raise NotImplementedError  # implemented in the next commit


def main(command_line_arguments: list[str]) -> int:
    raise NotImplementedError  # implemented in the next commit


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
