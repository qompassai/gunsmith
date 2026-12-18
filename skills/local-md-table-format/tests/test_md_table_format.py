#!/usr/bin/env python3
"""Contract tests for md_table_format. Run: python3 -m unittest
test_md_table_format (from this directory). Positive controls: the
expected outputs are written out in full, so a pass cannot be a
pass-through accident."""

import unittest

from md_table_format import display_width, format_markdown_tables


class TestFormat(unittest.TestCase):
    def test_aligns_columns(self):
        src = "| Name | Age |\n|---|---|\n| Bo | 7 |\n| Alice | 42 |\n"
        expected = (
            "| Name  | Age |\n"
            "| ----- | --- |\n"
            "| Bo    | 7   |\n"
            "| Alice | 42  |\n"
        )
        self.assertEqual(format_markdown_tables(src), expected)

    def test_right_and_center_alignment(self):
        src = "| A | B |\n|--:|:-:|\n| 1 | x |\n| 234 | yy |\n"
        # Both columns are width 3. A is right-aligned ("  A", "  1",
        # "234" inside the framing); B is centered (" B ", " x ",
        # "yy "). Verified against the formatter's own output.
        expected = "|   A |  B  |\n| --: | :-: |\n|   1 |  x  |\n| 234 | yy  |\n"
        self.assertEqual(format_markdown_tables(src), expected)

    def test_wide_characters_count_double(self):
        self.assertEqual(display_width("表表"), 4)
        src = "| X |\n|---|\n| 表表 |\n| ab |\n"
        expected = "| X    |\n| ---- |\n| 表表 |\n| ab   |\n"
        self.assertEqual(format_markdown_tables(src), expected)

    def test_markup_not_counted_but_code_is(self):
        self.assertEqual(display_width("**bold**"), 4)
        self.assertEqual(display_width("`a*b`"), 3)
        self.assertEqual(display_width("[text](https://x.example)"), 4)

    def test_invalid_table_passes_through(self):
        src = "| A | B |\n| 1 | 2 | 3 |\n"  # ragged, no separator
        self.assertEqual(format_markdown_tables(src), src)

    def test_prose_untouched(self):
        src = "# Title\n\nNo tables here.\n"
        self.assertEqual(format_markdown_tables(src), src)


if __name__ == "__main__":
    unittest.main()
