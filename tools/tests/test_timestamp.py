"""Tests for tools/timestamp.py."""

from __future__ import annotations

import unittest

import check_docs
import timestamp

NEW_UTC_TIMESTAMP = "2027-01-02T03:04:05Z"


class CurrentUtcTimestampTests(unittest.TestCase):
    def test_current_timestamp_is_valid_utc(self) -> None:
        self.assertTrue(check_docs.is_utc_timestamp(timestamp.current_utc_timestamp()))


class UpdateTimestampLineTests(unittest.TestCase):
    def test_replaces_existing_timestamp(self) -> None:
        original_contents = "# Title\n\n_Last updated: 2026-12-17T13:25:00Z_\n\nBody\n"
        updated_contents = timestamp.update_timestamp_line(original_contents, NEW_UTC_TIMESTAMP)
        self.assertEqual(updated_contents, f"# Title\n\n_Last updated: {NEW_UTC_TIMESTAMP}_\n\nBody\n")

    def test_inserts_missing_timestamp_after_title(self) -> None:
        updated_contents = timestamp.update_timestamp_line("# Title\n\nBody\n", NEW_UTC_TIMESTAMP)
        self.assertEqual(updated_contents, f"# Title\n\n_Last updated: {NEW_UTC_TIMESTAMP}_\n\nBody\n")
        self.assertIsNone(check_docs.check_timestamp(updated_contents))

    def test_rejects_file_without_title(self) -> None:
        with self.assertRaises(ValueError):
            timestamp.update_timestamp_line("No title here\n", NEW_UTC_TIMESTAMP)


if __name__ == "__main__":
    unittest.main()
