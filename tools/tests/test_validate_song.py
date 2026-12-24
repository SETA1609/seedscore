"""Exercise the schema validator with shared song files."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import validate_song

ROOT = Path(__file__).resolve().parents[2]
VALID = ROOT / "examples/song.json"
INVALID = ROOT / "tests/invalid"
VALIDATOR = ROOT / "tools/validate_song.py"


class SongValidationTests(unittest.TestCase):
    def test_example_matches_schema(self):
        self.assertEqual(validate_song.validate_song_file(VALID), [])

    def test_invalid_fixtures_report_the_bad_field(self):
        for name, field in (("range", "volume"), ("missing", "pan"), ("unknown", "gain")):
            with self.subTest(name=name):
                problems = validate_song.validate_song_file(INVALID / f"{name}.json")
                self.assertIn(f"mix_bus.{field}", str(problems))

    def test_boolean_is_not_a_tick_count(self):
        document = json.loads(VALID.read_text())
        document["tracks"][1]["track"]["pattern"]["notes"][0]["duration_ticks"] = True
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / VALID.name
            path.write_text(json.dumps(document))
            self.assertIn("tracks[1].track.pattern.notes[0].duration_ticks",
                          str(validate_song.validate_song_file(path)))

    def test_cli_names_each_bad_file_without_tracebacks(self):
        paths = [INVALID / "unknown.json", INVALID / "absent.json"]
        result = subprocess.run([sys.executable, VALIDATOR, VALID, *paths],
                                capture_output=True, text=True, check=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Traceback", result.stderr)
        for path in paths:
            self.assertIn(path.name, result.stderr)
