"""Tests for tools/check_docs.py."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

import check_docs
from check_docs import IssueFolder

VALID_TIMESTAMP_LINE = "_Last updated: 2026-12-17T13:25:00Z_"
REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
VALID_DATA_MODEL_BODY = (
    "## Model type\n\ntext\n\n```mermaid\nclassDiagram\n  class Song\n```\n\n"
    "```mermaid\nerDiagram\n  SONG ||--o{ SONG_TRACK : has\n```\n\n## Normal forms\n\ntext\n"
)


def write_markdown(file_path: Path, title: str, body: str = "") -> None:
    file_path.parent.mkdir(parents=True, exist_ok=True)
    file_path.write_text(f"# {title}\n\n{VALID_TIMESTAMP_LINE}\n\n{body}", encoding="utf-8")


def build_minimal_repository(repository_root: Path) -> None:
    """A tiny repository that satisfies every convention."""
    write_markdown(repository_root / "docs/roles.md", "Roles", "| Code | Role |\n| --- | --- |\n| DE | Data Engineer |\n")
    write_markdown(repository_root / "docs/roadmap.md", "Roadmap", "[S01](../stories/S01-first.md)\n")
    write_markdown(repository_root / "docs/vision.md", "Vision")
    write_markdown(repository_root / "docs/mission.md", "Mission")
    write_markdown(repository_root / "docs/data-model.md", "Data model", VALID_DATA_MODEL_BODY)
    write_markdown(repository_root / "stories/S01-first.md", "S01: First", "Status: in-progress\n\n- DE_S01_I01\n- DE_S01_I02\n")
    write_markdown(repository_root / "issues/open/DE_S01_I01-load-data.md", "DE_S01_I01: Load data", "Opened: 2026-12-17\n")
    write_markdown(
        repository_root / "issues/closed/DE_S01_I02-save-data.md",
        "DE_S01_I02: Save data",
        "Opened: 2026-12-17\nClosed: 2026-12-17\nReason: done - shipped\n",
    )


class UtcTimestampTests(unittest.TestCase):
    def test_accepts_utc_timestamp(self) -> None:
        self.assertTrue(check_docs.is_utc_timestamp("2026-12-17T13:25:00Z"))

    def test_rejects_other_formats(self) -> None:
        for rejected_value in (
            "2026-12-17",
            "2026-12-17T13:25:00",
            "2026-12-17T13:25:00+01:00",
            "2026-12-17T24:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-1-01T00:00:00Z",
            "2026-12-17T13:25Z",
        ):
            with self.subTest(rejected_value=rejected_value):
                self.assertFalse(check_docs.is_utc_timestamp(rejected_value))

    def test_check_timestamp_requires_title_then_timestamp(self) -> None:
        self.assertIsNone(check_docs.check_timestamp(f"# Title\n\n{VALID_TIMESTAMP_LINE}\n"))
        self.assertIsNotNone(check_docs.check_timestamp("# Title\n\n_Last updated: 2026-12-17_\n"))
        self.assertIsNotNone(check_docs.check_timestamp(f"{VALID_TIMESTAMP_LINE}\n# Title\n"))


class IssueFileStemTests(unittest.TestCase):
    def test_parses_valid_stem(self) -> None:
        issue_id = check_docs.parse_issue_file_stem("DE_S01_I01-load-data")
        self.assertIsNotNone(issue_id)
        self.assertEqual(issue_id.full_id, "DE_S01_I01")

    def test_rejects_invalid_stems(self) -> None:
        for rejected_stem in (
            "0001-engine-foundation",
            "de_S01_I01-lowercase-role",
            "DE_S1_I01-short-story",
            "DE_S01_I01",
            "DE_S01_I01-Upper-Slug",
        ):
            with self.subTest(rejected_stem=rejected_stem):
                self.assertIsNone(check_docs.parse_issue_file_stem(rejected_stem))


class IssueFolderTests(unittest.TestCase):
    def test_closed_issue_reasons(self) -> None:
        for accepted_reason in ("done - shipped", "deferred - later", "not-doing - dropped"):
            with self.subTest(accepted_reason=accepted_reason):
                self.assertIsNone(
                    check_docs.check_issue_against_folder(IssueFolder.CLOSED, f"Reason: {accepted_reason}")
                )
        self.assertIsNotNone(check_docs.check_issue_against_folder(IssueFolder.CLOSED, "Reason: finished"))
        self.assertIsNotNone(check_docs.check_issue_against_folder(IssueFolder.CLOSED, ""))

    def test_open_issue_rules(self) -> None:
        self.assertIsNone(check_docs.check_issue_against_folder(IssueFolder.OPEN, "## Problem"))
        self.assertIsNotNone(check_docs.check_issue_against_folder(IssueFolder.OPEN, "Reason: done - x"))

    def test_status_line_is_never_allowed(self) -> None:
        for issue_folder in IssueFolder:
            with self.subTest(issue_folder=issue_folder):
                self.assertIsNotNone(
                    check_docs.check_issue_against_folder(issue_folder, "Status: open\nReason: done - x")
                )


class StoryStatusTests(unittest.TestCase):
    def test_accepts_known_statuses(self) -> None:
        for story_status in check_docs.StoryStatus:
            with self.subTest(story_status=story_status):
                self.assertIsNone(check_docs.check_story_status(f"Status: {story_status.value}\n"))

    def test_rejects_missing_or_unknown_status(self) -> None:
        self.assertIsNotNone(check_docs.check_story_status("## Goal\n"))
        self.assertIsNotNone(check_docs.check_story_status("Status: someday\n"))


class CollectViolationsTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary_directory = tempfile.TemporaryDirectory()
        self.repository_root = Path(self.temporary_directory.name)
        build_minimal_repository(self.repository_root)

    def tearDown(self) -> None:
        self.temporary_directory.cleanup()

    def test_minimal_repository_passes(self) -> None:
        self.assertEqual(check_docs.collect_violations(self.repository_root), [])

    def test_unknown_role_is_reported(self) -> None:
        write_markdown(
            self.repository_root / "issues/open/ZZ_S01_I03-mystery.md", "ZZ_S01_I03: Mystery"
        )
        (self.repository_root / "stories/S01-first.md").write_text(
            f"# S01: First\n\n{VALID_TIMESTAMP_LINE}\n\n- DE_S01_I01\n- DE_S01_I02\n- ZZ_S01_I03\n",
            encoding="utf-8",
        )
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("role ZZ" in violation for violation in violations), violations)

    def test_issue_missing_from_story_is_reported(self) -> None:
        write_markdown(self.repository_root / "issues/open/DE_S01_I03-unlisted.md", "DE_S01_I03: Unlisted")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("does not list DE_S01_I03" in violation for violation in violations), violations)

    def test_duplicate_story_issue_number_is_reported(self) -> None:
        write_markdown(self.repository_root / "issues/open/QA_S01_I01-duplicate.md", "QA_S01_I01: Duplicate")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("more than one issue" in violation for violation in violations), violations)

    def test_story_missing_from_roadmap_is_reported(self) -> None:
        write_markdown(self.repository_root / "stories/S02-second.md", "S02: Second")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("S02-second.md is missing" in violation for violation in violations), violations)

    def test_missing_vision_document_is_reported(self) -> None:
        (self.repository_root / "docs/vision.md").unlink()
        self.assertEqual(check_docs.find_missing_required_documents(self.repository_root), ["docs/vision.md"])
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("docs/vision.md" in violation for violation in violations), violations)

    def test_story_without_status_is_reported(self) -> None:
        write_markdown(self.repository_root / "stories/S01-first.md", "S01: First", "- DE_S01_I01\n- DE_S01_I02\n")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("S01-first.md" in violation and "Status" in violation for violation in violations), violations)

    def test_retired_plans_folder_is_reported(self) -> None:
        write_markdown(self.repository_root / "docs/plans/0001-old.md", "Old plan")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("docs/plans/" in violation for violation in violations), violations)

    def test_missing_timestamp_is_reported(self) -> None:
        (self.repository_root / "docs/roadmap.md").write_text(
            "# Roadmap\n\n[S01](../stories/S01-first.md)\n", encoding="utf-8"
        )
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any(violation.startswith("docs/roadmap.md") for violation in violations), violations)


ALL_DATA_MODEL_REQUIREMENTS = list(check_docs.DataModelRequirement)


class DataModelRequirementTests(unittest.TestCase):
    def test_complete_document_has_nothing_missing(self) -> None:
        self.assertEqual(check_docs.find_missing_data_model_requirements(VALID_DATA_MODEL_BODY), [])

    def test_empty_document_misses_everything_in_enum_order(self) -> None:
        self.assertEqual(check_docs.find_missing_data_model_requirements(""), ALL_DATA_MODEL_REQUIREMENTS)

    def test_missing_er_diagram_is_reported(self) -> None:
        without_er_diagram = VALID_DATA_MODEL_BODY.replace("erDiagram", "flowchart TD")
        self.assertEqual(
            check_docs.find_missing_data_model_requirements(without_er_diagram),
            [check_docs.DataModelRequirement.ER_DIAGRAM],
        )

    def test_missing_normal_forms_section_is_reported(self) -> None:
        without_section = VALID_DATA_MODEL_BODY.replace("## Normal forms", "## Something else")
        self.assertEqual(
            check_docs.find_missing_data_model_requirements(without_section),
            [check_docs.DataModelRequirement.NORMAL_FORMS_SECTION],
        )

    def test_missing_model_type_section_is_reported(self) -> None:
        without_section = VALID_DATA_MODEL_BODY.replace("## Model type", "## Kinds")
        self.assertEqual(
            check_docs.find_missing_data_model_requirements(without_section),
            [check_docs.DataModelRequirement.MODEL_TYPE_SECTION],
        )


class DataModelDocumentInRepositoryTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary_directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary_directory.cleanup)
        self.repository_root = Path(self.temporary_directory.name)
        build_minimal_repository(self.repository_root)

    def test_incomplete_data_model_is_reported(self) -> None:
        write_markdown(self.repository_root / "docs/data-model.md", "Data model", "Just text.\n")
        violations = check_docs.collect_violations(self.repository_root)
        self.assertTrue(any("docs/data-model.md" in violation and "classDiagram" in violation for violation in violations), violations)

    def test_missing_data_model_is_reported_once(self) -> None:
        (self.repository_root / "docs/data-model.md").unlink()
        violations = check_docs.collect_violations(self.repository_root)
        data_model_violations = [violation for violation in violations if "docs/data-model.md" in violation]
        self.assertEqual(data_model_violations, ["docs/data-model.md: required document is missing"])

    def test_complete_data_model_is_accepted(self) -> None:
        write_markdown(self.repository_root / "docs/data-model.md", "Data model", VALID_DATA_MODEL_BODY)
        self.assertEqual(check_docs.collect_violations(self.repository_root), [])


class RealRepositoryTests(unittest.TestCase):
    def test_this_repository_follows_the_conventions(self) -> None:
        self.assertEqual(check_docs.collect_violations(REPOSITORY_ROOT), [])


if __name__ == "__main__":
    unittest.main()
