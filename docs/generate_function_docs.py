#!/usr/bin/env python3
"""Generate the checked-in function references from functions.toml.

Writes the mdbook pages in docs/src/functions/ and the jpx-functions skill
references in skills/jpx-functions/, including that skill's category table.
"""

from __future__ import annotations

import argparse
import sys
import tomllib
from collections import defaultdict
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "crates" / "jpx-core" / "functions.toml"
OUTPUT_DIR = ROOT / "docs" / "src" / "functions"
SKILL_DIR = ROOT / "skills" / "jpx-functions"
SKILL_TABLE_BEGIN = "<!-- BEGIN generated categories: docs/generate_function_docs.py -->"
SKILL_TABLE_END = "<!-- END generated categories -->"

# Functions named in the skill's category table, by category. Each must exist.
KEY_FUNCTIONS = {
    "standard": ["length", "keys", "sort_by", "join", "sum", "avg", "to_number"],
    "array": ["unique", "chunk", "group_by", "index_by", "zip", "flatten_deep", "range"],
    "string": ["split", "upper", "lower", "trim", "replace", "pad_left", "snake_case"],
    "math": ["add", "divide", "median", "round", "clamp", "stddev", "percentile"],
    "object": ["omit", "pick", "deep_merge", "defaults", "rename_keys", "flatten_keys", "template"],
    "expression": ["map_expr", "filter_expr", "reduce_expr", "sort_by_expr", "group_by_expr"],
    "datetime": ["format_date", "parse_date", "date_add", "date_diff", "from_epoch"],
    "text": ["word_count", "sentence_count", "ngrams", "tokens", "reading_time"],
    "type": ["type_of", "is_number", "to_boolean", "auto_parse"],
    "validation": ["is_email", "is_url", "is_uuid", "is_ipv4", "is_base64"],
    "utility": ["coalesce", "default", "env", "if", "json_decode"],
    "encoding": ["base64_encode", "base64_decode", "hex_encode", "html_escape", "jwt_decode"],
    "geo": ["geo_distance", "geo_bearing", "geo_midpoint", "geohash_encode"],
    "multimatch": ["match_all", "extract_all", "extract_between", "replace_many"],
    "hash": ["md5", "sha256", "sha512", "hmac_sha256", "crc32"],
    "computing": ["bit_and", "bit_or", "bit_xor", "bit_shift_left"],
    "fuzzy": ["levenshtein", "jaro_winkler", "hamming"],
    "phonetic": ["metaphone", "double_metaphone", "soundex", "nysiis"],
    "duration": ["parse_duration", "format_duration", "duration_add"],
    "color": ["hex_to_rgb", "rgb_to_hex", "lighten", "darken"],
    "path": ["path_basename", "path_dirname", "path_ext", "path_join"],
    "network": ["cidr_contains", "ip_to_int", "int_to_ip", "cidr_network"],
    "semver": ["semver_compare", "semver_major", "semver_minor", "semver_is_valid"],
    "format": ["to_csv", "from_csv", "to_tsv", "from_tsv"],
    "url": ["url_parse", "url_build", "query_string_parse", "query_string_build"],
    "regex": ["regex_match", "regex_replace", "regex_extract", "regex_split"],
    "rand": ["random", "random_int", "random_choice", "sample", "shuffle"],
    "language": ["detect_language", "detect_language_iso", "detect_script"],
    "units": ["convert_temperature", "convert_length", "convert_mass"],
    "ids": ["nanoid", "ulid", "ulid_timestamp"],
    "jsonpatch": ["json_diff", "json_patch", "json_merge_patch"],
    "discovery": ["fuzzy_match", "fuzzy_score", "fuzzy_search"],
    "uuid": ["uuid"],
}

CATEGORIES = [
    ("standard", "Standard JMESPath", "The 26 functions defined by the JMESPath specification, available in every mode including --strict."),
    ("string", "String", "Functions for transforming, inspecting, and formatting strings, including case conversion, padding, and splitting."),
    ("array", "Array", "Functions for transforming, grouping, and inspecting arrays, such as chunking, zipping, and set operations."),
    ("object", "Object", "Functions for transforming, merging, and inspecting objects, including picking, renaming, and flattening keys."),
    ("math", "Math", "Arithmetic, rounding, and statistical functions such as median, percentile, and standard deviation."),
    ("datetime", "Date/Time", "Functions for parsing, formatting, and calculating with dates and times."),
    ("duration", "Duration", "Functions for parsing, formatting, and calculating durations written as strings such as 1h30m."),
    ("hash", "Hash", "Cryptographic and checksum hash functions, including MD5, SHA-1, SHA-2, HMAC, and CRC32."),
    ("encoding", "Encoding", "Functions for encoding and decoding Base64, hex, HTML entities, and JSON Web Tokens."),
    ("validation", "Validation", "Functions that check whether a value matches a common format, such as an email address or UUID."),
    ("expression", "Expression", "Higher-order functions that take a JMESPath expression reference (&expr) and apply it to each element."),
    ("type", "Type", "Functions for converting values between types and inspecting the type of a value."),
    ("regex", "Regular Expression", "Functions for matching, extracting, replacing, and splitting strings with regular expressions."),
    ("url", "URL", "Functions for parsing, building, encoding, and decoding URLs and their query strings."),
    ("semver", "Semantic Versioning", "Functions for parsing, inspecting, and comparing semantic version strings such as 1.2.3."),
    ("jsonpatch", "JSON Patch", "JSON Patch (RFC 6902) and JSON Merge Patch (RFC 7396) functions."),
    ("multimatch", "Multi-Match", "Functions for matching, extracting, and replacing many patterns in a string in one pass."),
    ("uuid", "UUID", "Functions for generating random UUIDs (version 4) for use as identifiers in output. Each call returns a new value, so results differ between runs and between elements of a projection. Use the IDs category for sortable or shorter identifiers such as ULID and nanoid."),
    ("ids", "ID Generation", "Functions for generating and inspecting compact identifiers such as nanoid and ULID."),
    ("rand", "Random", "Functions for random numbers, random choices, sampling, and shuffling. Results differ on each run."),
    ("text", "Text", "Functions for analyzing text: tokens, n-grams, word and sentence counts, stems, and reading time."),
    ("language", "Language", "Functions that detect the natural language or writing system of a piece of text."),
    ("fuzzy", "Fuzzy", "Functions that measure string similarity, such as Levenshtein distance and Jaro-Winkler."),
    ("discovery", "Discovery", "Functions that rank items in a collection by fuzzy relevance to a search query."),
    ("phonetic", "Phonetic", "Functions that encode words by how they sound, such as Soundex and Metaphone, and compare them."),
    ("network", "Network", "Functions for IP addresses and CIDR ranges, such as checking membership and converting formats."),
    ("geo", "Geolocation", "Functions for geographic coordinates: distance, bearing, midpoint, and geohash encoding."),
    ("path", "Path", "Functions for splitting and joining file paths: base name, directory, extension, and stem."),
    ("format", "Format", "Functions for converting between JSON values and CSV or TSV text."),
    ("color", "Color", "Functions for converting colors between hex and RGB and for adjusting them, such as lightening."),
    ("computing", "Computing", "Bitwise operations and other low-level computing helpers on integer values."),
    ("utility", "Utility", "General-purpose helpers for defaults, conditionals, environment variables, timestamps, and JSON encoding."),
    ("units", "Units", "Functions for converting temperature, length, mass, and other quantities between units."),
]


def escape_cell(value: str) -> str:
    return value.replace("|", "\\|").replace("\n", " ")


def examples(function: dict) -> list[dict]:
    result: list[dict] = []
    if legacy := function.get("example"):
        result.append({"code": legacy})
    result.extend(function.get("examples", []))
    return result


def category_page(title: str, intro: str, functions: list[dict]) -> str:
    lines = [
        f"# {title} Functions",
        "",
        intro,
        "",
        "<!-- Generated by docs/generate_function_docs.py; do not edit directly. -->",
        "",
        "## Summary",
        "",
        "| Function | Signature | Description |",
        "|----------|-----------|-------------|",
    ]

    for function in functions:
        name = function["name"]
        lines.append(
            f"| [`{name}`](#{name}) | `{escape_cell(function['signature'])}` | "
            f"{escape_cell(function['description'])} |"
        )

    lines.extend(["", "## Functions", ""])
    for function in functions:
        if aliases := function.get("aliases"):
            lines.extend([f'<a id="{alias}"></a>' for alias in aliases] + [""])
        lines.extend(
            [
                f"### `{function['name']}`",
                "",
                function["description"],
                "",
                f"**Signature:** `{function['signature']}`",
                "",
            ]
        )
        if aliases := function.get("aliases"):
            lines.extend([f"**Aliases:** {', '.join(f'`{alias}`' for alias in aliases)}", ""])
        if jep := function.get("jep"):
            lines.extend([f"**JEP:** {jep}", ""])
        function_examples = examples(function)
        if function_examples:
            lines.extend(["**Examples:**", "", "```text"])
            for example in function_examples:
                if description := example.get("description"):
                    lines.append(f"# {description}")
                lines.append(example["code"])
            lines.extend(["```", ""])

    return "\n".join(lines).rstrip() + "\n"


def overview_page(grouped: dict[str, list[dict]]) -> str:
    total = sum(len(functions) for functions in grouped.values())
    standard = len(grouped["standard"])
    extensions = total - standard
    lines = [
        "# Function Overview",
        "",
        f"jpx provides {total} functions: {standard} standard JMESPath functions and "
        f"{extensions} extensions organized into {len(CATEGORIES)} categories.",
        "",
        "<!-- Generated by docs/generate_function_docs.py; do not edit directly. -->",
        "",
        "## Discovering Functions",
        "",
        "```bash",
        "jpx --list-functions",
        "jpx --list-category string",
        "jpx --describe upper",
        "jpx --search 'date format'",
        "```",
        "",
        "## Categories",
        "",
        "| Category | Description | Count |",
        "|----------|-------------|------:|",
    ]
    for slug, title, intro in CATEGORIES:
        lines.append(f"| [{title}](./{slug}.md) | {intro} | {len(grouped[slug])} |")
    return "\n".join(lines) + "\n"


def skill_reference(title: str, functions: list[dict]) -> str:
    lines = [
        f"# {title} Functions ({len(functions)})",
        "",
        "<!-- Generated by docs/generate_function_docs.py from functions.toml; do not edit directly. -->",
        "",
    ]
    for function in functions:
        lines.extend(
            [f"## `{function['name']}`", "", f"**Signature:** `{function['signature']}`", ""]
        )
        if aliases := function.get("aliases"):
            lines.extend([f"**Aliases:** {', '.join(f'`{alias}`' for alias in aliases)}", ""])
        lines.extend([function["description"], ""])
        for example in examples(function):
            lines.extend(["```", example["code"], "```"])
            if description := example.get("description"):
                lines.append(f"_{description}_")
            lines.append("")
        lines.extend(["---", ""])
    return "\n".join(lines).rstrip() + "\n"


def skill_table(grouped: dict[str, list[dict]]) -> str:
    lines = [
        SKILL_TABLE_BEGIN,
        "| Category | Count | Key Functions |",
        "|----------|-------|---------------|",
    ]
    titles = {slug: title for slug, title, _ in CATEGORIES}
    by_count = sorted(grouped, key=lambda slug: (-len(grouped[slug]), titles[slug]))
    for slug in by_count:
        names = {function["name"] for function in grouped[slug]}
        keys = KEY_FUNCTIONS.get(slug)
        if not keys:
            raise SystemExit(f"KEY_FUNCTIONS has no entry for category {slug}")
        unknown = [key for key in keys if key not in names]
        if unknown:
            raise SystemExit(f"KEY_FUNCTIONS[{slug!r}] names functions not in that category: {unknown}")
        more = ", ..." if len(keys) < len(names) else ""
        listed = ", ".join(f"`{key}`" for key in keys)
        lines.append(
            f"| [{titles[slug]}](references/{slug}-functions.md) | {len(names)} | {listed}{more} |"
        )
    lines.append(SKILL_TABLE_END)
    return "\n".join(lines)


def skill_document(grouped: dict[str, list[dict]]) -> str:
    path = SKILL_DIR / "SKILL.md"
    text = path.read_text(encoding="utf-8")
    start, end = text.find(SKILL_TABLE_BEGIN), text.find(SKILL_TABLE_END)
    if start < 0 or end < 0:
        raise SystemExit(f"{path} is missing the generated category table markers")
    return text[:start] + skill_table(grouped) + text[end + len(SKILL_TABLE_END) :]


def render() -> dict[Path, str]:
    with REGISTRY.open("rb") as registry_file:
        functions = tomllib.load(registry_file)["functions"]

    grouped: dict[str, list[dict]] = defaultdict(list)
    for function in functions:
        grouped[function["category"]].append(function)
    for category_functions in grouped.values():
        category_functions.sort(key=lambda function: function["name"])

    expected_categories = {slug for slug, _, _ in CATEGORIES}
    actual_categories = set(grouped)
    if actual_categories != expected_categories:
        missing = sorted(actual_categories - expected_categories)
        removed = sorted(expected_categories - actual_categories)
        raise SystemExit(f"category metadata is stale; add={missing}, remove={removed}")

    rendered = {OUTPUT_DIR / "overview.md": overview_page(grouped)}
    for slug, title, intro in CATEGORIES:
        rendered[OUTPUT_DIR / f"{slug}.md"] = category_page(title, intro, grouped[slug])
        rendered[SKILL_DIR / "references" / f"{slug}-functions.md"] = skill_reference(
            title, grouped[slug]
        )
    rendered[SKILL_DIR / "SKILL.md"] = skill_document(grouped)
    return rendered


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--check", action="store_true", help="fail if checked-in documentation is stale"
    )
    args = parser.parse_args()

    stale: list[Path] = []
    for path, content in render().items():
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != content:
                stale.append(path.relative_to(ROOT))
        else:
            path.write_text(content, encoding="utf-8")

    if stale:
        print("Function documentation is stale. Run docs/generate_function_docs.py:", file=sys.stderr)
        for path in stale:
            print(f"  {path}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
