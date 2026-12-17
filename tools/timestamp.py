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
    return datetime.now(timezone.utc).strftime(UTC_TIMESTAMP_FORMAT)


def format_timestamp_line(utc_timestamp: str) -> str:
    return f"{TIMESTAMP_PREFIX}{utc_timestamp}{TIMESTAMP_SUFFIX}"


def update_timestamp_line(file_contents: str, utc_timestamp: str) -> str:
    """Return the file contents with its timestamp line set to `utc_timestamp`.

    Replaces the first existing timestamp line, or inserts one (with blank
    lines around it) after the `# Title` line. Raises ValueError when the
    file does not start with a title.
    """
    lines = file_contents.splitlines(keepends=True)
    new_timestamp_line = format_timestamp_line(utc_timestamp)
    for line_index, line in enumerate(lines):
        if line.strip().startswith(TIMESTAMP_PREFIX):
            line_ending = line[len(line.rstrip("\r\n")) :]
            lines[line_index] = new_timestamp_line + line_ending
            return "".join(lines)
    if not lines or not lines[0].startswith(TITLE_PREFIX):
        raise ValueError("file must start with a `# Title` line")
    title_line = lines[0] if lines[0].endswith("\n") else lines[0] + "\n"
    remaining_lines = lines[1:]
    while remaining_lines and not remaining_lines[0].strip():
        remaining_lines.pop(0)
    return "".join([title_line, "\n", new_timestamp_line + "\n", "\n", *remaining_lines])


def main(command_line_arguments: list[str]) -> int:
    utc_timestamp = current_utc_timestamp()
    if not command_line_arguments:
        print(utc_timestamp)
        return 0
    for file_argument in command_line_arguments:
        markdown_path = Path(file_argument)
        original_contents = markdown_path.read_text(encoding="utf-8")
        markdown_path.write_text(
            update_timestamp_line(original_contents, utc_timestamp), encoding="utf-8"
        )
        print(f"{markdown_path}: {format_timestamp_line(utc_timestamp)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
