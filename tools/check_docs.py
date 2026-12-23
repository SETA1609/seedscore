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
- every story is linked from docs/roadmap.md and has a known `Status:`;
- the product documents (vision, mission, roadmap, roles, data model) exist;
- docs/data-model.md has a mermaid `classDiagram`, a mermaid
  `erDiagram` and the sections `## Model type` and `## Normal forms`;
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
VISION_DOCUMENT_PATH = "docs/vision.md"
MISSION_DOCUMENT_PATH = "docs/mission.md"
DATA_MODEL_DOCUMENT_PATH = "docs/data-model.md"
REQUIRED_DOCUMENT_PATHS = (
    VISION_DOCUMENT_PATH,
    MISSION_DOCUMENT_PATH,
    ROADMAP_DOCUMENT_PATH,
    ROLES_DOCUMENT_PATH,
    DATA_MODEL_DOCUMENT_PATH,
)
MERMAID_FENCE_OPENING = "```mermaid"
CLASS_DIAGRAM_KEYWORD = "classDiagram"
ER_DIAGRAM_KEYWORD = "erDiagram"
MODEL_TYPE_HEADING = "## Model type"
NORMAL_FORMS_HEADING = "## Normal forms"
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


class StoryStatus(enum.Enum):
    """Allowed values of a story's `Status:` line. Stories do not move
    between folders, so unlike issues they state their status in the file."""

    PLANNED = "planned"
    IN_PROGRESS = "in-progress"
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
    """True for an ISO 8601 UTC timestamp like `2026-12-17T13:25:00Z`.

    `strptime` accepts single-digit fields, so the exact width is checked too.
    """
    try:
        datetime.strptime(candidate_timestamp, UTC_TIMESTAMP_FORMAT)
    except ValueError:
        return False
    return len(candidate_timestamp) == len(UTC_TIMESTAMP_PATTERN_FOR_HUMANS)


def check_timestamp(file_contents: str) -> str | None:
    """Return a problem description, or None if the timestamp rule holds."""
    non_empty_lines = [line.strip() for line in file_contents.splitlines() if line.strip()]
    if not non_empty_lines or not non_empty_lines[0].startswith(TITLE_PREFIX):
        return "first line must be a `# Title`"
    timestamp_line = non_empty_lines[1] if len(non_empty_lines) > 1 else ""
    has_markers = timestamp_line.startswith(TIMESTAMP_PREFIX) and timestamp_line.endswith(
        TIMESTAMP_SUFFIX
    )
    timestamp_value = timestamp_line[len(TIMESTAMP_PREFIX) : -len(TIMESTAMP_SUFFIX)]
    if has_markers and is_utc_timestamp(timestamp_value):
        return None
    return (
        f"line after the title must be `{TIMESTAMP_PREFIX}"
        f"{UTC_TIMESTAMP_PATTERN_FOR_HUMANS}{TIMESTAMP_SUFFIX}` (UTC), found `{timestamp_line}`"
    )


def _is_sequence_code(candidate_code: str, expected_prefix: str) -> bool:
    """True for codes like `S01` or `I07`: one prefix letter and two digits."""
    return (
        len(candidate_code) == 1 + SEQUENCE_NUMBER_DIGITS
        and candidate_code.startswith(expected_prefix)
        and candidate_code[1:].isdigit()
        and candidate_code[1:].isascii()
    )


def parse_issue_file_stem(file_stem: str) -> IssueId | None:
    """Parse a file stem like `DE_S01_I01-short-title` into its issue ID."""
    id_part, separator, slug_part = file_stem.partition(ISSUE_SLUG_SEPARATOR)
    slug_is_valid = bool(separator) and bool(slug_part) and all(
        character.islower() or character.isdigit() or character == ISSUE_SLUG_SEPARATOR
        for character in slug_part
    ) and slug_part.isascii()
    id_parts = id_part.split(ISSUE_ID_SEPARATOR)
    if not slug_is_valid or len(id_parts) != 3:
        return None
    role_code, story_code, issue_code = id_parts
    role_is_valid = role_code.isascii() and role_code.isalpha() and role_code.isupper()
    if (
        role_is_valid
        and _is_sequence_code(story_code, STORY_PREFIX)
        and _is_sequence_code(issue_code, ISSUE_NUMBER_PREFIX)
    ):
        return IssueId(role_code, story_code, issue_code)
    return None


def _find_prefixed_value(file_contents: str, prefix: str) -> str | None:
    for line in file_contents.splitlines():
        stripped_line = line.strip()
        if stripped_line.startswith(prefix):
            return stripped_line[len(prefix) :].strip()
    return None


def check_issue_against_folder(issue_folder: IssueFolder, file_contents: str) -> str | None:
    """Return a problem description, or None if the folder-is-status rule holds."""
    has_status_line = _find_prefixed_value(file_contents, STATUS_PREFIX) is not None
    reason_value = _find_prefixed_value(file_contents, REASON_PREFIX)
    closing_kind_labels = {closing_kind.value for closing_kind in ClosingKind}
    reason_first_word = reason_value.split(" ", 1)[0] if reason_value else ""
    has_known_closing_kind = reason_first_word in closing_kind_labels

    if has_status_line:
        return "remove the `Status:` line; the folder is the status"
    match issue_folder:
        case IssueFolder.OPEN if reason_value is not None:
            return "open issue must not have a `Reason:` line"
        case IssueFolder.CLOSED if not reason_value:
            return "closed issue needs a `Reason:` line"
        case IssueFolder.CLOSED if not has_known_closing_kind:
            return "`Reason:` must start with done, deferred or not-doing"
        case _:
            return None


def check_story_status(file_contents: str) -> str | None:
    """Return a problem description, or None if the story has a known status."""
    status_value = _find_prefixed_value(file_contents, STATUS_PREFIX)
    known_status_labels = [story_status.value for story_status in StoryStatus]
    if status_value in known_status_labels:
        return None
    return f"story needs `Status:` with one of {', '.join(known_status_labels)}"


def find_missing_required_documents(repository_root: Path) -> list[str]:
    """Required product documents that do not exist, as relative paths."""
    return [
        document_path
        for document_path in REQUIRED_DOCUMENT_PATHS
        if not (repository_root / document_path).is_file()
    ]


class DataModelRequirement(enum.Enum):
    """One thing docs/data-model.md must contain."""

    CLASS_DIAGRAM = "a mermaid classDiagram block"
    ER_DIAGRAM = "a mermaid erDiagram block"
    MODEL_TYPE_SECTION = "a `## Model type` section"
    NORMAL_FORMS_SECTION = "a `## Normal forms` section"


def _first_non_blank_lines_after_mermaid_fences(stripped_lines: list[str]) -> list[str]:
    """For each ```mermaid fence opening, the first non-blank line after it."""
    first_lines_after_fences = []
    for line_index, stripped_line in enumerate(stripped_lines):
        if stripped_line != MERMAID_FENCE_OPENING:
            continue
        first_non_blank_line = next(
            (candidate for candidate in stripped_lines[line_index + 1 :] if candidate), None
        )
        if first_non_blank_line is not None:
            first_lines_after_fences.append(first_non_blank_line)
    return first_lines_after_fences


def _is_data_model_requirement_met(
    requirement: DataModelRequirement,
    stripped_lines: list[str],
    first_lines_after_mermaid_fences: list[str],
) -> bool:
    """True when the document text satisfies one data model requirement."""
    match requirement:
        case DataModelRequirement.CLASS_DIAGRAM:
            return CLASS_DIAGRAM_KEYWORD in first_lines_after_mermaid_fences
        case DataModelRequirement.ER_DIAGRAM:
            return ER_DIAGRAM_KEYWORD in first_lines_after_mermaid_fences
        case DataModelRequirement.MODEL_TYPE_SECTION:
            return MODEL_TYPE_HEADING in stripped_lines
        case DataModelRequirement.NORMAL_FORMS_SECTION:
            return NORMAL_FORMS_HEADING in stripped_lines


def find_missing_data_model_requirements(data_model_text: str) -> list[DataModelRequirement]:
    """Requirements the data model document does not meet, in enum order.

    A diagram counts only when its keyword is the first non-blank line inside
    a ```mermaid fence. A heading counts only as a whole line.
    """
    stripped_lines = [line.strip() for line in data_model_text.splitlines()]
    first_lines_after_mermaid_fences = _first_non_blank_lines_after_mermaid_fences(stripped_lines)
    return [
        requirement
        for requirement in DataModelRequirement
        if not _is_data_model_requirement_met(
            requirement, stripped_lines, first_lines_after_mermaid_fences
        )
    ]


def read_known_role_codes(repository_root: Path) -> set[str]:
    """Role codes from the first column of the table in docs/roles.md."""
    roles_document = (repository_root / ROLES_DOCUMENT_PATH).read_text(encoding="utf-8")
    known_role_codes = set()
    for line in roles_document.splitlines():
        stripped_line = line.strip()
        if not stripped_line.startswith(TABLE_CELL_SEPARATOR):
            continue
        first_cell = stripped_line.split(TABLE_CELL_SEPARATOR)[1].strip().strip("`")
        if first_cell.isascii() and first_cell.isalpha() and first_cell.isupper():
            known_role_codes.add(first_cell)
    return known_role_codes


def collect_markdown_files(directory: Path) -> list[Path]:
    """All Markdown files below a directory, skipping build and VCS folders."""
    if not directory.is_dir():
        return []
    markdown_files = []
    for entry_path in sorted(directory.iterdir()):
        if entry_path.is_dir():
            if entry_path.name not in SKIPPED_DIRECTORY_NAMES:
                markdown_files.extend(collect_markdown_files(entry_path))
        elif entry_path.suffix == MARKDOWN_SUFFIX:
            markdown_files.append(entry_path)
    return markdown_files


def read_story_files(repository_root: Path) -> list[StoryFile]:
    story_files = []
    for story_path in collect_markdown_files(repository_root / STORIES_DIRECTORY):
        if story_path.name == FOLDER_INDEX_FILE_NAME:
            continue
        story_code = story_path.name.split(ISSUE_SLUG_SEPARATOR, 1)[0]
        story_files.append(
            StoryFile(story_code, story_path.name, story_path.read_text(encoding="utf-8"))
        )
    return story_files


def _relative(path: Path, repository_root: Path) -> str:
    return path.relative_to(repository_root).as_posix()


def collect_violations(repository_root: Path) -> list[str]:
    """Run every documentation check and return all problems found."""
    violations: list[str] = []

    for missing_document_path in find_missing_required_documents(repository_root):
        violations.append(f"{missing_document_path}: required document is missing")

    data_model_path = repository_root / DATA_MODEL_DOCUMENT_PATH
    if data_model_path.is_file():
        data_model_text = data_model_path.read_text(encoding="utf-8")
        for missing_requirement in find_missing_data_model_requirements(data_model_text):
            violations.append(f"{DATA_MODEL_DOCUMENT_PATH}: missing {missing_requirement.value}")

    for markdown_path in collect_markdown_files(repository_root):
        problem = check_timestamp(markdown_path.read_text(encoding="utf-8"))
        if problem:
            violations.append(f"{_relative(markdown_path, repository_root)}: {problem}")

    known_role_codes = read_known_role_codes(repository_root)
    story_files = read_story_files(repository_root)
    stories_by_code = {story_file.story_code: story_file for story_file in story_files}
    seen_story_issue_pairs: set[tuple[str, str]] = set()
    issue_count = 0

    for issue_folder in IssueFolder:
        folder_path = repository_root / ISSUES_DIRECTORY / issue_folder.value
        if not folder_path.is_dir():
            violations.append(f"missing directory {ISSUES_DIRECTORY}/{issue_folder.value}")
            continue
        for issue_path in collect_markdown_files(folder_path):
            if issue_path.name == FOLDER_INDEX_FILE_NAME:
                continue
            issue_count += 1
            relative_issue_path = _relative(issue_path, repository_root)
            file_contents = issue_path.read_text(encoding="utf-8")
            folder_problem = check_issue_against_folder(issue_folder, file_contents)
            if folder_problem:
                violations.append(f"{relative_issue_path}: {folder_problem}")

            issue_id = parse_issue_file_stem(issue_path.stem)
            if issue_id is None:
                violations.append(
                    f"{relative_issue_path}: file name must be ROLE_SNN_INN-short-title.md"
                )
                continue
            if issue_id.role_code not in known_role_codes:
                violations.append(
                    f"{relative_issue_path}: role {issue_id.role_code} is not listed in "
                    f"{ROLES_DOCUMENT_PATH}"
                )
            expected_title_start = f"{TITLE_PREFIX}{issue_id.full_id}: "
            if not file_contents.startswith(expected_title_start):
                violations.append(
                    f"{relative_issue_path}: title must start with `{expected_title_start}`"
                )
            story_file = stories_by_code.get(issue_id.story_code)
            if story_file is None:
                violations.append(
                    f"{relative_issue_path}: no story file "
                    f"{STORIES_DIRECTORY}/{issue_id.story_code}-*.md"
                )
            elif issue_id.full_id not in story_file.file_contents:
                violations.append(
                    f"{relative_issue_path}: story {issue_id.story_code} does not list "
                    f"{issue_id.full_id}"
                )
            story_issue_pair = (issue_id.story_code, issue_id.issue_code)
            if story_issue_pair in seen_story_issue_pairs:
                violations.append(
                    f"{relative_issue_path}: {'_'.join(story_issue_pair)} is used by more "
                    "than one issue"
                )
            seen_story_issue_pairs.add(story_issue_pair)

    if issue_count == 0:
        violations.append("no issue files found")

    for story_file in story_files:
        story_problem = check_story_status(story_file.file_contents)
        if story_problem:
            violations.append(f"{STORIES_DIRECTORY}/{story_file.file_name}: {story_problem}")

    roadmap_path = repository_root / ROADMAP_DOCUMENT_PATH
    roadmap_document = roadmap_path.read_text(encoding="utf-8") if roadmap_path.exists() else ""
    if not story_files:
        violations.append(f"no story files found in {STORIES_DIRECTORY}/")
    for story_file in story_files:
        if story_file.file_name not in roadmap_document:
            violations.append(f"{ROADMAP_DOCUMENT_PATH}: story {story_file.file_name} is missing")

    if (repository_root / RETIRED_PLANS_DIRECTORY_PATH).exists():
        violations.append(
            f"{RETIRED_PLANS_DIRECTORY_PATH}/ must not exist; use the single docs/plan.md"
        )

    return violations


def main(command_line_arguments: list[str]) -> int:
    default_root = Path(__file__).resolve().parent.parent
    repository_root = Path(command_line_arguments[0]) if command_line_arguments else default_root
    violations = collect_violations(repository_root.resolve())
    if violations:
        print("Documentation conventions broken:")
        for violation in violations:
            print(f"  - {violation}")
        return 1
    print("Documentation conventions: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
