"""Checks for the Rust style guard: each rule fires on real code and ignores strings and comments."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).absolute().parents[1]))

from check_rust_style import check_source, main, rust_sources  # noqa: E402


def rules(source: str) -> list[tuple[int, str]]:
    return [(finding.line, finding.rule) for finding in check_source(source)]


class UseGranularityTests(unittest.TestCase):
    def test_one_module_per_use_statement_is_clean(self) -> None:
        source = "use std::collections::{BTreeMap, BTreeSet};\nuse std::io::{self, Write};\nuse foo::Bar;\n"
        self.assertEqual(rules(source), [])

    def test_nested_paths_inside_braces_are_reported_at_the_statement(self) -> None:
        source = "\nuse std::{fs, io::Write};\n"
        self.assertEqual(rules(source), [(2, "use-granularity")])

    def test_nested_braces_spanning_lines_are_reported(self) -> None:
        source = "pub(crate) use crate::{\n    a::B,\n    c::{D, E},\n};\n"
        self.assertEqual(rules(source), [(1, "use-granularity")])

    def test_adjacent_imports_from_one_module_are_reported(self) -> None:
        source = "use blr::BlendProject;\nuse blr::BlenderSession;\nuse blr::pyo3::Python;\n"
        self.assertEqual(rules(source), [(2, "use-granularity")])

    def test_separate_groups_visibility_and_attributes_keep_imports_apart(self) -> None:
        source = (
            "use a::B;\nfn f() {}\nuse a::C;\n"
            "pub use a::D;\n"
            "#[cfg(test)]\nuse a::E;\nuse a::F;\n"
        )
        self.assertEqual(rules(source), [])

    def test_use_inside_a_function_body_is_checked(self) -> None:
        source = "fn f() {\n    use blr::{BlendProject, pyo3::Python};\n}\n"
        self.assertEqual(rules(source), [(2, "use-granularity")])


class GlobImportTests(unittest.TestCase):
    def test_globs_are_reported_except_super_and_the_pyo3_prelude(self) -> None:
        source = "use super::*;\nuse blr::pyo3::prelude::*;\nuse serde_json::*;\npub use crate::graph::*;\n"
        self.assertEqual(rules(source), [(3, "glob-import"), (4, "glob-import")])


class LiteralAndFeatureTests(unittest.TestCase):
    def test_uppercase_hex_literals_are_reported(self) -> None:
        source = "const A: u32 = 0x4e4f_534a;\nconst B: u32 = 0x4E4F;\nlet c = 0xffu8;\n"
        self.assertEqual(rules(source), [(2, "hex-literal-case")])

    def test_unstable_features_catch_unwind_and_life_before_main_are_reported(self) -> None:
        source = (
            "#![feature(test)]\n"
            "fn f() { let _ = std::panic::catch_unwind(|| ()); }\n"
            "#[ctor::ctor]\nfn init() {}\n"
        )
        self.assertEqual(
            rules(source), [(1, "unstable-feature"), (2, "catch-unwind"), (3, "before-main")]
        )

    def test_strings_comments_and_char_literals_never_match(self) -> None:
        source = (
            '// use std::{fs, io::Write}; 0xAB catch_unwind\n'
            '/* use a::*; /* nested */ #![feature(x)] */\n'
            'let s = "use a::{b::C}; 0xAB";\n'
            'let r = r#"catch_unwind "quoted" 0xFF"#;\n'
            "let c = '{'; let d = '\\''; fn g<'a>(x: &'a str) {}\n"
            "let b = b\"0xAB\";\n"
        )
        self.assertEqual(rules(source), [])

    def test_line_numbers_survive_multiline_strings_and_comments(self) -> None:
        source = 'let s = "a\nb\nc";\n/*\n\n*/\nuse x::*;\n'
        self.assertEqual(rules(source), [(7, "glob-import")])


class MainTests(unittest.TestCase):
    def test_main_reports_findings_with_paths_and_fails(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "clean.rs").write_text("use a::B;\n")
            (root / "dirty.rs").write_text("use a::*;\n")
            self.assertEqual(main([str(root / "clean.rs")]), 0)
            self.assertEqual(main([str(root / "clean.rs"), str(root / "dirty.rs")]), 1)

    def test_sources_outside_git_skip_build_and_dependency_trees(self) -> None:
        # Remote checkouts are copied without .git, so discovery walks the tree instead.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ["crates/a/src/lib.rs", "crates/a/target/debug/build/out.rs",
                         "target/x.rs", "web/node_modules/pkg/y.rs", ".ci/run/z.rs",
                         "crates/a/README.md"]:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text("")
            self.assertEqual(rust_sources(root), [root / "crates/a/src/lib.rs"])

    def test_main_without_arguments_checks_the_tracked_tree(self) -> None:
        self.assertEqual(main([]), 0, "the repository's tracked Rust sources follow the guide")


if __name__ == "__main__":
    unittest.main()
