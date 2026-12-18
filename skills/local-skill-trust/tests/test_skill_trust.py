#!/usr/bin/env python3
"""Tests for ~/workspace/bin/skill-trust.py (D-1068 Zep deltas).

Half validation / half adversarial, per the estate test split. Wilson
constants were pinned independently of the implementation by bisection
inversion of the score test (see REPORT.md in zep-deltas-20261107).
Run: python3 -m unittest discover -s tests -v   (from the skill dir)
Interpreter: CPython 3.12+, standard library only.
"""

from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

_MODULE_PATH = Path.home() / "workspace" / "bin" / "skill-trust.py"
_spec = importlib.util.spec_from_file_location("skill_trust", _MODULE_PATH)
assert _spec is not None and _spec.loader is not None
skill_trust = importlib.util.module_from_spec(_spec)
sys.modules["skill_trust"] = skill_trust
_spec.loader.exec_module(skill_trust)

ST = skill_trust


def make_record(
    skill: str = "demo-skill",
    outcome: str = "success",
    verification: str = "independent",
    family: str = "fam-1",
    verifier: str | None = "gate",
    ts: str = "2026-11-07T00:00:00Z",
) -> ST.OutcomeRecord:
    return ST.OutcomeRecord(
        ts=ts,
        skill=skill,
        outcome=outcome,
        verification=verification,
        family=family,
        verifier=verifier,
    )


def stats_for(records: list[ST.OutcomeRecord], skill: str = "demo-skill") -> ST.SkillStats:
    return ST.aggregate(records)[skill]


class ValidationTests(unittest.TestCase):
    """The mechanism does what the paper's section 5.4 says it does."""

    def test_wilson_known_values(self) -> None:
        cases = [
            (48, 50, 0.8654),
            (1, 1, 0.2065),
            (2, 2, 0.3424),
            (40, 40, 0.9124),
            (9, 10, 0.5958),
            (0, 10, 0.0),
        ]
        for successes, trials, expected in cases:
            with self.subTest(successes=successes, trials=trials):
                got = ST.wilson_lower_bound(successes, trials)
                self.assertAlmostEqual(got, expected, delta=0.001)

    def test_wilson_zero_trials_is_zero_trust(self) -> None:
        self.assertEqual(ST.wilson_lower_bound(0, 0), 0.0)

    def test_search_weight_prior_only(self) -> None:
        self.assertAlmostEqual(ST.search_weight(1, 0, 0), 0.5)
        self.assertAlmostEqual(ST.search_weight(2, 0, 0), 2.0 / 3.0)
        self.assertAlmostEqual(ST.search_weight(3, 0, 0), 0.75)

    def test_search_weight_with_trials(self) -> None:
        # (k*n/(n+1) + s) / (k + t) with k=2, n=2, s=48, t=50.
        self.assertAlmostEqual(ST.search_weight(2, 48, 50), 0.9487, delta=0.001)

    def test_tier_ladder(self) -> None:
        self.assertEqual(ST.maturity_tier(0, 0.0), "unrated")
        self.assertEqual(ST.maturity_tier(1, 0.2), "provisional")
        self.assertEqual(ST.maturity_tier(2, 0.2), "corroborated")
        self.assertEqual(ST.maturity_tier(1, 0.8654), "established")
        self.assertEqual(ST.maturity_tier(5, 0.8654), "established")

    def test_record_roundtrip_through_log(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "outcomes.jsonl"
            ST.append_record(log, make_record())
            records, malformed = ST.load_log(log)
            self.assertEqual(malformed, [])
            self.assertEqual(len(records), 1)
            self.assertEqual(records[0].skill, "demo-skill")
            self.assertEqual(records[0].family, "fam-1")

    def test_family_dedup_counts_once(self) -> None:
        records = [
            make_record(outcome="failure", family="fam-1"),
            make_record(outcome="success", family="fam-1"),
        ]
        entry = stats_for(records)
        self.assertEqual(entry.families, 1)
        self.assertEqual(entry.trials, 1)
        self.assertEqual(entry.successes, 1)  # final record is the outcome

    def test_rank_reorders_on_outcomes(self) -> None:
        records = [make_record(skill="proven", family=f"f-{i}") for i in range(50)]
        records[0] = make_record(skill="proven", outcome="failure", family="f-0")
        records[1] = make_record(skill="proven", outcome="failure", family="f-1")
        stats = ST.aggregate(records)  # proven: 48/50 over 50 families
        candidates = [("flashy", 0.90), ("proven", 0.80)]
        ranked = ST.rank_candidates(candidates, stats)
        self.assertEqual(ranked[0].name, "proven")
        self.assertEqual(ranked[0].old_rank, 2)
        self.assertEqual(ranked[1].name, "flashy")

    def test_frontmatter_block_parses(self) -> None:
        text = (
            "---\nname: demo\ndescription: x\nmetadata:\n  evidence:\n"
            "    strength: independent\n    supporting-families: 2\n"
            "    maturity: corroborated\n---\n\n# Demo\n"
        )
        block = ST.parse_evidence_block(text)
        assert block is not None
        self.assertEqual(block["strength"], "independent")
        self.assertEqual(block["supporting-families"], "2")
        self.assertEqual(block["maturity"], "corroborated")

    def test_frontmatter_absent_returns_none(self) -> None:
        self.assertIsNone(ST.parse_evidence_block("# No frontmatter\n"))
        self.assertIsNone(
            ST.parse_evidence_block("---\nname: demo\n---\n# Demo\n")
        )


class AdversarialTests(unittest.TestCase):
    """The mechanism refuses the dishonest shortcuts it exists to block."""

    def test_one_of_one_never_outranks_48_of_50(self) -> None:
        lucky = stats_for([make_record(skill="lucky")], skill="lucky")
        proven_records = [
            make_record(skill="proven", family=f"f-{i}") for i in range(50)
        ]
        proven_records[0] = make_record(
            skill="proven", outcome="failure", family="f-0"
        )
        proven_records[1] = make_record(
            skill="proven", outcome="failure", family="f-1"
        )
        proven = ST.aggregate(proven_records)["proven"]
        self.assertLess(lucky.trust, proven.trust)  # 0.2065 < 0.8654
        self.assertLess(lucky.weight, proven.weight)
        ranked = ST.rank_candidates(
            [("lucky", 1.0), ("proven", 1.0)], ST.aggregate(
                [make_record(skill="lucky")] + proven_records
            )
        )
        self.assertEqual(ranked[0].name, "proven")

    def test_small_n_same_rate_ranks_below_large_n(self) -> None:
        small = stats_for(
            [make_record(family="a"), make_record(family="b")]
        )
        large_records = [make_record(family=f"f-{i}") for i in range(40)]
        large = ST.aggregate(large_records)["demo-skill"]
        self.assertAlmostEqual(small.trust, 0.3424, delta=0.001)
        self.assertAlmostEqual(large.trust, 0.9124, delta=0.001)
        self.assertLess(small.weight, large.weight)

    def test_self_reported_success_cannot_create_trials(self) -> None:
        records = [
            make_record(
                verification="self-reported",
                verifier=None,
                family=f"f-{i}",
            )
            for i in range(50)
        ]
        entry = stats_for(records)
        self.assertEqual(entry.trials, 0)
        self.assertEqual(entry.families, 0)
        self.assertEqual(entry.trust, 0.0)
        self.assertEqual(entry.tier, "unrated")
        # And it cannot lift ranking above the neutral default either.
        self.assertAlmostEqual(ST.ranking_weight(entry), 0.5)

    def test_all_failure_skill_is_buried_below_neutral(self) -> None:
        records = [
            make_record(outcome="failure", family=f"f-{i}") for i in range(10)
        ]
        entry = stats_for(records)
        self.assertEqual(entry.trust, 0.0)
        self.assertLess(entry.weight, 0.5)
        ranked = ST.rank_candidates(
            [("unknown", 1.0), ("demo-skill", 1.0)], ST.aggregate(records)
        )
        self.assertEqual(ranked[0].name, "unknown")

    def test_malformed_lines_are_reported_never_counted(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "outcomes.jsonl"
            good = json.dumps(make_record().__dict__, sort_keys=True)
            bad_outcome = json.dumps(
                {**make_record().__dict__, "outcome": "triumphed"},
                sort_keys=True,
            )
            log.write_text(
                good + "\nnot json at all\n" + bad_outcome + "\n",
                encoding="utf-8",
            )
            records, malformed = ST.load_log(log)
            self.assertEqual(len(records), 1)
            self.assertEqual(len(malformed), 2)
            self.assertEqual(malformed[0][0], 2)
            self.assertEqual(malformed[1][0], 3)

    def test_retry_spam_cannot_inflate_trust(self) -> None:
        records = [make_record(outcome="failure", family="fam-1")] * 19
        records.append(make_record(outcome="success", family="fam-1"))
        entry = stats_for(records)
        self.assertEqual(entry.families, 1)
        self.assertEqual(entry.trials, 1)
        self.assertAlmostEqual(entry.trust, 0.2065, delta=0.001)

    def test_partial_and_abandoned_are_not_trials(self) -> None:
        records = [
            make_record(outcome="partial", family="p-1"),
            make_record(outcome="abandoned", family="a-1"),
            make_record(outcome="success", family="s-1"),
        ]
        entry = stats_for(records)
        self.assertEqual(entry.trials, 1)
        self.assertEqual(entry.families, 1)
        self.assertEqual(entry.excluded, 2)

    def test_strong_verification_requires_named_verifier(self) -> None:
        bad = {
            "ts": "2026-11-07T00:00:00Z",
            "skill": "demo-skill",
            "outcome": "success",
            "verification": "independent",
            "family": "fam-1",
        }
        with self.assertRaises(ST.SkillTrustError):
            ST.parse_record(bad, line_no=1)

    def test_mixed_lexical_candidates_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "candidates.json"
            path.write_text(
                json.dumps(
                    [{"name": "a", "lexical": 0.9}, {"name": "b"}]
                ),
                encoding="utf-8",
            )
            with self.assertRaises(ST.SkillTrustError):
                ST.load_candidates(path)

    def test_malformed_frontmatter_block_fails_closed(self) -> None:
        text = (
            "---\nname: demo\nmetadata:\n  evidence:\n"
            "    strength: vibes\n    supporting-families: many\n"
            "    maturity: legendary\n---\n"
        )
        with self.assertRaises(ST.SkillTrustError):
            ST.parse_evidence_block(text)

    def test_hostile_skill_ids_rejected(self) -> None:
        for hostile in ("../etc/passwd", "a/b", "", "skill name", "-x"):
            with self.subTest(hostile=hostile):
                with self.assertRaises(ST.SkillTrustError):
                    ST.normalize_skill_id(hostile)


if __name__ == "__main__":
    unittest.main()
