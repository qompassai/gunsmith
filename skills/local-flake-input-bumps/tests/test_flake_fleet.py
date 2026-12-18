#!/usr/bin/env python3
"""Half ordinary use, half attempts to get a wrong answer."""

import contextlib
import io
import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "scripts"))
import flake_fleet as ff

A, B = "a" * 40, "b" * 40


class Fleet(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)

    def repo(self, name, rev=None, needs=(), version=7, sub="."):
        """A repository locking nixpkgs at rev and taking the named repositories as inputs."""
        nodes = {"root": {"inputs": {}}}
        if rev:
            nodes["nixpkgs"] = {"locked": {"owner": "NixOS", "repo": "nixpkgs", "rev": rev, "type": "github"}}
            if not needs:
                nodes["root"]["inputs"]["nixpkgs"] = "nixpkgs"
        for need in needs:
            nodes[need] = {"locked": {"owner": "us", "repo": need, "rev": A, "type": "github"}, "inputs": {"nixpkgs": ["nixpkgs"]}}
            nodes["root"]["inputs"][need] = need
        folder = self.root / name
        (folder / ".git").mkdir(parents=True, exist_ok=True)
        (folder / ".git" / "config").write_text(f'[remote "origin"]\n\turl = git@github.com:us/{name}.git\n')
        (folder / sub).mkdir(exist_ok=True)
        (folder / sub / "flake.lock").write_text(json.dumps({"nodes": nodes, "root": "root", "version": version}))
        return folder

    def run_tool(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = ff.main([*args, str(self.root)])
        return code, out.getvalue(), err.getvalue()

    # Ordinary use
    def test_one_shared_revision_is_clean(self):
        self.repo("x", A), self.repo("y", A)
        self.assertEqual(self.run_tool("pins")[0], 0)

    def test_drift_names_the_folder(self):
        self.repo("x", A), self.repo("y", B)
        code, out, _ = self.run_tool("pins", "--rev", A)
        self.assertEqual(code, 1)
        self.assertIn("/y\n", out)
        self.assertNotIn("/x\n", out)

    def test_plan_gives_the_update_command(self):
        self.repo("x", A)
        code, out, _ = self.run_tool("plan", "--rev", B)
        self.assertEqual(code, 1)
        self.assertIn("nix flake update nixpkgs", out)

    def test_plan_orders_the_supplier_first(self):
        self.repo("app", A, needs=["lib"]), self.repo("lib", A)
        out = self.run_tool("plan", "--rev", B)[1]
        self.assertLess(out.index("/lib:"), out.index("wave 2"))
        self.assertGreater(out.index("/app:"), out.index("wave 2"))

    def test_nothing_to_bump(self):
        self.repo("x", A)
        self.assertEqual(self.run_tool("plan", "--rev", A)[0], 0)

    def test_flake_in_a_subfolder_counts(self):
        self.repo("x", A, sub="dev")
        self.assertIn("dev: nix flake update", self.run_tool("plan", "--rev", B)[1])

    # Attempts to get a wrong answer
    def test_branch_name_as_revision_refused(self):
        self.repo("x", A)
        self.assertEqual(self.run_tool("plan", "--rev", "nixos-unstable")[0], 2)

    def test_short_revision_refused(self):
        self.repo("x", A)
        self.assertEqual(self.run_tool("pins", "--rev", "aaaaaaa")[0], 2)

    def test_circle_is_named_not_ordered(self):
        self.repo("x", A, needs=["y"]), self.repo("y", A, needs=["x"])
        code, _, err = self.run_tool("plan", "--rev", B)
        self.assertEqual(code, 2)
        self.assertIn("circle", err)

    def test_broken_lock_is_not_skipped(self):
        self.repo("x", A)
        (self.repo("y", A) / "flake.lock").write_text("{")
        self.assertEqual(self.run_tool("pins")[0], 2)

    def test_unknown_lock_version_refused(self):
        self.repo("x", A, version=8)
        self.assertEqual(self.run_tool("pins")[0], 2)

    def test_empty_folder_is_not_clean(self):
        self.assertEqual(self.run_tool("pins")[0], 2)

    def test_linked_lock_is_not_followed(self):
        target = self.repo("x", A) / "flake.lock"
        (self.root / "z").mkdir()
        (self.root / "z" / "flake.lock").symlink_to(target)
        self.assertIn("1 to bump, 1 locks read", self.run_tool("plan", "--rev", B)[1])


if __name__ == "__main__":
    unittest.main()
