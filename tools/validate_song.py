"""Check JSON song files against schemas/song.schema.json.

Usage: python3 tools/validate_song.py FILE.json [FILE.json ...]

Reports diagnostics on stderr and exits nonzero when any file fails.
"""
from functools import lru_cache
import json
from pathlib import Path
import sys

SONG_SCHEMA_PATH = Path(__file__).resolve().parent.parent / "schemas" / "song.schema.json"
USAGE_MESSAGE = "Usage: python3 tools/validate_song.py FILE.json [FILE.json ...]"

SCHEMA_REFERENCE_KEYWORD = "$ref"
SCHEMA_TYPE_KEYWORD = "type"
SCHEMA_PROPERTIES_KEYWORD = "properties"
SCHEMA_REQUIRED_KEYWORD = "required"
SCHEMA_ADDITIONAL_PROPERTIES_KEYWORD = "additionalProperties"
SCHEMA_ITEMS_KEYWORD = "items"
SCHEMA_MINIMUM_KEYWORD = "minimum"
SCHEMA_MAXIMUM_KEYWORD = "maximum"

LOCAL_REFERENCE_PREFIX = "#/"
REFERENCE_ESCAPED_SLASH = "~1"
REFERENCE_ESCAPED_TILDE = "~0"

JSON_TYPE_OBJECT = "object"
JSON_TYPE_ARRAY = "array"
JSON_TYPE_STRING = "string"
JSON_TYPE_INTEGER = "integer"
JSON_TYPE_BOOLEAN = "boolean"
JSON_TYPE_NULL = "null"
JSON_TYPE_NUMBER = "number"
JSON_TYPE_UNKNOWN = "unknown"

JSON_TYPE_PYTHON_TYPES = {
    JSON_TYPE_OBJECT: dict,
    JSON_TYPE_ARRAY: list,
    JSON_TYPE_STRING: str,
    JSON_TYPE_NULL: type(None),
}

JSON_PYTHON_TYPE_NAMES = {
    type(None): JSON_TYPE_NULL,
    bool: JSON_TYPE_BOOLEAN,
    int: JSON_TYPE_INTEGER,
    float: JSON_TYPE_NUMBER,
    str: JSON_TYPE_STRING,
    list: JSON_TYPE_ARRAY,
    dict: JSON_TYPE_OBJECT,
}


class DuplicateJsonKeyError(ValueError):
    """Report a repeated member name found while decoding a JSON object."""

    def __init__(self, key: str) -> None:
        super().__init__(key)
        self.key = key


def reject_duplicate_json_keys(pairs: list[tuple[str, object]]) -> dict:
    """Build an object from decoded pairs, rejecting any repeated key."""
    result: dict = {}
    for key, value in pairs:
        if key in result:
            raise DuplicateJsonKeyError(key)
        result[key] = value
    return result


@lru_cache(maxsize=1)
def load_song_schema() -> dict:
    """Read the repository song schema once."""
    return json.loads(SONG_SCHEMA_PATH.read_text(encoding="utf-8"))


def matches_json_type(value: object, expected_type: str) -> bool:
    """Check a JSON Schema type name, keeping booleans distinct from integers."""
    if expected_type == JSON_TYPE_INTEGER:
        return isinstance(value, int) and not isinstance(value, bool)
    if expected_type == JSON_TYPE_BOOLEAN:
        return isinstance(value, bool)
    python_type = JSON_TYPE_PYTHON_TYPES.get(expected_type)
    if python_type is None:
        raise ValueError(f"unsupported JSON Schema type: {expected_type!r}")
    return isinstance(value, python_type)


def describe_json_value_type(value: object) -> str:
    """Name the JSON type of a decoded Python value for diagnostics."""
    return JSON_PYTHON_TYPE_NAMES.get(type(value), JSON_TYPE_UNKNOWN)


def resolve_local_reference(schema_root: dict, reference: object) -> dict:
    """Resolve a local JSON Pointer reference against the schema root."""
    if not isinstance(reference, str) or not reference.startswith(LOCAL_REFERENCE_PREFIX):
        raise ValueError(f"unsupported schema reference: {reference!r}")
    current: object = schema_root
    pointer_text = reference[len(LOCAL_REFERENCE_PREFIX):]
    for escaped_token in pointer_text.split("/"):
        token = escaped_token.replace(REFERENCE_ESCAPED_SLASH, "/").replace(
            REFERENCE_ESCAPED_TILDE, "~"
        )
        if isinstance(current, dict):
            current = current[token]
        elif isinstance(current, list):
            current = current[int(token)]
        else:
            raise ValueError(f"unresolvable schema reference: {reference!r}")
    if not isinstance(current, dict):
        raise ValueError(f"schema reference does not name an object: {reference!r}")
    return current


def format_field_path(parent_path: str, field_name: str) -> str:
    """Build a dot-separated path to a named field."""
    if not parent_path:
        return field_name
    return f"{parent_path}.{field_name}"


def format_index_path(parent_path: str, entry_index: int) -> str:
    """Build a bracketed path suffix for an array entry."""
    return f"{parent_path}[{entry_index}]"


def format_problem(field_path: str, message: str) -> str:
    """Prefix a diagnostic with its indexed field path when it has one."""
    if field_path:
        return f"{field_path}: {message}"
    return message


def collect_range_problems(value: object, schema: dict, field_path: str) -> list[str]:
    """Check minimum and maximum bounds on a JSON integer value."""
    if not (isinstance(value, int) and not isinstance(value, bool)):
        return []
    problems: list[str] = []
    if SCHEMA_MINIMUM_KEYWORD in schema and value < schema[SCHEMA_MINIMUM_KEYWORD]:
        minimum_value = schema[SCHEMA_MINIMUM_KEYWORD]
        problems.append(
            format_problem(field_path, f"{value} is less than minimum {minimum_value}")
        )
    if SCHEMA_MAXIMUM_KEYWORD in schema and value > schema[SCHEMA_MAXIMUM_KEYWORD]:
        maximum_value = schema[SCHEMA_MAXIMUM_KEYWORD]
        problems.append(
            format_problem(field_path, f"{value} is greater than maximum {maximum_value}")
        )
    return problems


def collect_object_problems(
    value: dict, schema: dict, schema_root: dict, field_path: str
) -> list[str]:
    """Check required keys, unknown fields and known properties of an object."""
    problems: list[str] = []
    properties = schema.get(SCHEMA_PROPERTIES_KEYWORD, {})
    for required_name in schema.get(SCHEMA_REQUIRED_KEYWORD, []):
        if required_name not in value:
            problems.append(
                format_problem(format_field_path(field_path, required_name), "missing field")
            )
    if schema.get(SCHEMA_ADDITIONAL_PROPERTIES_KEYWORD) is False:
        for field_name in value:
            if field_name not in properties:
                problems.append(
                    format_problem(
                        format_field_path(field_path, field_name), "unknown field"
                    )
                )
    for field_name, field_schema in properties.items():
        if field_name in value:
            problems.extend(
                collect_schema_problems(
                    value[field_name],
                    field_schema,
                    schema_root,
                    format_field_path(field_path, field_name),
                )
            )
    return problems


def collect_array_problems(
    value: list, schema: dict, schema_root: dict, field_path: str
) -> list[str]:
    """Check each array entry against the schema's item definition."""
    item_schema = schema.get(SCHEMA_ITEMS_KEYWORD)
    if not isinstance(item_schema, dict):
        return []
    problems: list[str] = []
    for entry_index, entry_value in enumerate(value):
        problems.extend(
            collect_schema_problems(
                entry_value,
                item_schema,
                schema_root,
                format_index_path(field_path, entry_index),
            )
        )
    return problems


def collect_schema_problems(
    value: object, schema: dict, schema_root: dict, field_path: str
) -> list[str]:
    """Validate one value against a schema node and return diagnostic strings."""
    if SCHEMA_REFERENCE_KEYWORD in schema:
        resolved_schema = resolve_local_reference(
            schema_root, schema[SCHEMA_REFERENCE_KEYWORD]
        )
        return collect_schema_problems(value, resolved_schema, schema_root, field_path)
    problems: list[str] = []
    if SCHEMA_TYPE_KEYWORD in schema:
        declared_types = schema[SCHEMA_TYPE_KEYWORD]
        accepted_types = (
            declared_types if isinstance(declared_types, list) else [declared_types]
        )
        if not any(
            matches_json_type(value, accepted_type)
            for accepted_type in accepted_types
        ):
            expected_description = " or ".join(accepted_types)
            actual_description = describe_json_value_type(value)
            problems.append(
                format_problem(
                    field_path,
                    f"expected {expected_description}, got {actual_description}",
                )
            )
            return problems
    problems.extend(collect_range_problems(value, schema, field_path))
    if isinstance(value, dict):
        problems.extend(
            collect_object_problems(value, schema, schema_root, field_path)
        )
    elif isinstance(value, list):
        problems.extend(collect_array_problems(value, schema, schema_root, field_path))
    return problems


def validate_song_file(path: Path) -> list[str]:
    """Return indexed field diagnostics or an empty list for a valid song."""
    song_path = Path(path)
    try:
        source_text = song_path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        return [f"cannot read file: {error}"]
    try:
        document = json.loads(
            source_text, object_pairs_hook=reject_duplicate_json_keys
        )
    except DuplicateJsonKeyError as error:
        return [f"duplicate JSON key {error.key!r}"]
    except json.JSONDecodeError as error:
        return [
            f"invalid JSON at line {error.lineno} column {error.colno}: {error.msg}"
        ]
    except RecursionError:
        return ["invalid JSON: nesting is too deep"]
    except ValueError as error:
        return [f"invalid JSON: {error}"]
    schema = load_song_schema()
    return collect_schema_problems(document, schema, schema, "")


def main(arguments: list[str]) -> int:
    """Check all supplied paths and return nonzero on any failure."""
    if not arguments:
        print(USAGE_MESSAGE, file=sys.stderr)
        return 1
    found_failure = False
    for argument in arguments:
        song_path = Path(argument)
        problems = validate_song_file(song_path)
        for problem in problems:
            print(f"{song_path}: {problem}", file=sys.stderr)
        if problems:
            found_failure = True
    return 1 if found_failure else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
