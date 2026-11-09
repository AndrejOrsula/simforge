#!/usr/bin/env python3
"""Check tracked Rust sources for Google Rust Style Guide rules that rustfmt and Clippy miss.

Stable rustfmt cannot enforce the guide's `imports_granularity = Module` and
`hex_literal_case = Lower` settings, and Clippy has no lint for the remaining
rules here, so this guard checks them on the source text after blanking
comments, string literals and character literals:

- use-granularity: a `use` statement imports items from one module, so its
  braces hold no `::` paths and no nested braces, and adjacent statements
  with the same visibility do not import from the same module.
- glob-import: no glob imports except `use super::*` and the PyO3 prelude
  re-exported by BLR.
- hex-literal-case: hexadecimal literals use lowercase digits.
- unstable-feature: no `#![feature(...)]`.
- catch-unwind: no `panic::catch_unwind`.
- before-main: no code that runs before `main` (`#[ctor]`, `link_section`).

`rustfmt +nightly --config imports_granularity=Module,hex_literal_case=Lower`
fixes the first and third. Usage: check_rust_style.py [FILE ...]; without
files it checks every Rust file Git tracks, or, in a copy without .git, every Rust
file outside target/, node_modules/ and hidden directories.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ALLOWED_GLOBS = frozenset({"super::*", "blr::pyo3::prelude::*"})
DESCRIPTIONS = {
    "use-granularity": "import items from one module per use statement",
    "glob-import": "import the items by name",
    "hex-literal-case": "write hexadecimal digits in lowercase",
    "unstable-feature": "unstable features are not allowed",
    "catch-unwind": "do not call panic::catch_unwind",
    "before-main": "do not run code before main",
}
USE = re.compile(r"\b(?:pub(?:\s*\([^)]*\))?\s+)?use\s+([^;]*);")
PATTERNS = {
    "hex-literal-case": re.compile(r"\b0x[0-9A-Fa-f_]*[A-F][0-9A-Fa-f_]*"),
    "unstable-feature": re.compile(r"#!\s*\[\s*feature\b"),
    "catch-unwind": re.compile(r"\bcatch_unwind\b"),
    "before-main": re.compile(r"#\s*\[\s*(?:ctor::)?ctor\b|\blink_section\b"),
}
IDENTIFIER = re.compile(r"\w")


@dataclass(frozen=True, order=True)
class Finding:
    line: int
    rule: str


def _blank(text: str) -> str:
    """Spaces for every character but newlines, which keep line numbers."""
    return re.sub(r"[^\n]", " ", text)


def _raw_string_end(source: str, start: int) -> int | None:
    """End index of a raw string literal whose `r` is at `start`, if one starts there."""
    match = re.compile(r'r(#*)"').match(source, start)
    if match is None:
        return None
    end = source.find('"' + match.group(1), match.end())
    return len(source) if end < 0 else end + 1 + len(match.group(1))


def strip_literals(source: str) -> str:
    """The source with comments, strings and character literals blanked, lifetimes kept."""
    out: list[str] = []
    i, n = 0, len(source)
    while i < n:
        char = source[i]
        follows_identifier = i > 0 and IDENTIFIER.match(source[i - 1]) is not None
        if source.startswith("//", i):
            end = source.find("\n", i)
            end = n if end < 0 else end
        elif source.startswith("/*", i):
            depth, end = 1, i + 2
            while end < n and depth:
                if source.startswith("/*", end):
                    depth, end = depth + 1, end + 2
                elif source.startswith("*/", end):
                    depth, end = depth - 1, end + 2
                else:
                    end += 1
        elif char == "r" and not follows_identifier and (raw := _raw_string_end(source, i)):
            end = raw
        elif char in "bc" and not follows_identifier and source.startswith("r", i + 1) and (
            raw := _raw_string_end(source, i + 1)
        ):
            end = raw
        elif char == '"':
            end = i + 1
            while end < n and source[end] != '"':
                end += 2 if source[end] == "\\" else 1
            end += 1
        elif char == "'" and (source.startswith("\\", i + 1) or source.startswith("'", i + 2)):
            end = source.find("'", i + 3 if source.startswith("\\", i + 1) else i + 2) + 1
            end = n if end <= 0 else end
        else:
            out.append(char)
            i += 1
            continue
        end = min(end, n)
        out.append(_blank(source[i:end]))
        i = end
    return "".join(out)


def check_source(source: str) -> list[Finding]:
    code = strip_literals(source)
    findings: set[Finding] = set()

    def line_of(index: int) -> int:
        return code.count("\n", 0, index) + 1

    # Modules imported by the current run of adjacent use statements, keyed with visibility.
    group: set[tuple[str, str]] = set()
    previous_end = 0
    for match in USE.finditer(code):
        body = re.sub(r"\s+", "", match.group(1))
        line = line_of(match.start())
        gap = code[previous_end : match.start()]
        previous_end = match.end()
        if gap.strip():
            group = set()
        if "{" in body:
            inner = body[body.index("{") + 1 : body.rindex("}")]
            if "::" in inner or "{" in inner:
                findings.add(Finding(line, "use-granularity"))
            module = body[: body.index("{")].removesuffix("::")
        else:
            module = body.rpartition("::")[0]
        key = (match.group(0)[: match.group(0).index("use")].strip(), module)
        if gap.rstrip().endswith("]"):
            group = set()  # an attributed import never merges with its neighbors
        elif module and key in group:
            findings.add(Finding(line, "use-granularity"))
        else:
            group.add(key)
        if "*" in body and body not in ALLOWED_GLOBS:
            findings.add(Finding(line, "glob-import"))
    for rule, pattern in PATTERNS.items():
        for match in pattern.finditer(code):
            findings.add(Finding(line_of(match.start()), rule))
    return sorted(findings)


SKIPPED_DIRECTORIES = frozenset({"target", "node_modules"})


def rust_sources(root: Path) -> list[Path]:
    """Tracked Rust files, or in a copy without .git every Rust file outside build trees."""
    if (root / ".git").exists():
        listed = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--", "*.rs"],
            check=True, capture_output=True, text=True,
        ).stdout
        return [root / name for name in listed.split("\0") if name]
    found = []
    for directory, subdirectories, files in os.walk(root):
        subdirectories[:] = sorted(
            name for name in subdirectories
            if name not in SKIPPED_DIRECTORIES and not name.startswith(".")
        )
        found.extend(Path(directory) / name for name in sorted(files) if name.endswith(".rs"))
    return found


def main(argv: list[str]) -> int:
    root = Path(__file__).absolute().parents[1]
    paths = [Path(arg) for arg in argv] or rust_sources(root)
    if not paths:
        print("check_rust_style: no Rust files found", file=sys.stderr)
        return 1
    count = 0
    for path in paths:
        for finding in check_source(path.read_text(encoding="utf-8")):
            count += 1
            print(f"{path}:{finding.line}: {finding.rule} ({DESCRIPTIONS[finding.rule]})")
    print(f"check_rust_style: {len(paths)} files, {count} finding(s)", file=sys.stderr)
    return 1 if count else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
