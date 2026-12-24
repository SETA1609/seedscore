"""Check JSON song files against schemas/song.schema.json.

Usage: python3 tools/validate_song.py FILE.json [FILE.json ...]
"""
from pathlib import Path
import sys


def validate_song_file(path: Path) -> list[str]:
    """Return indexed field diagnostics or an empty list for a valid song."""
    raise NotImplementedError


def main(arguments: list[str]) -> int:
    """Check all supplied paths and return nonzero on any failure."""
    raise NotImplementedError


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
