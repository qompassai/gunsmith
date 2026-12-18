#!/usr/bin/env python3
"""Fleet-shared reference: Godot's `Math::ease` curve and its derivatives.

Provenance: the piecewise law below is Godot's `Math::ease`
(`core/math/math_funcs.cpp`), read from the engine source and
measurement-verified by the Modification App animation rung
(lane C, RECORD-C addendum 4, hatch
hatch `~/workspace/modification-app-pipeline-20261217/RECORD-C.md`).
That investigation struck the naive "power curve u^p" law: it
holds only for p >= 1. For 0 < p < 1 the curve is the ease-out
form `1 - (1-u)^(1/p)`; p == 0 is the constant 0; p == -1 is
exactly the identity; negative p below -1 is the in-out form
with zero endpoint derivatives; -1 < p < 0 is the out-in form
with infinite endpoint derivatives and midpoint slope -p.

Contract: `ease(x, c)` takes the segment parameter x (clamped
to [0, 1], as the engine clamps) and the transition exponent
c, and returns the eased weight in [0, 1] (identically 0 when
c == 0). `ease_endpoint_derivs(c)` returns the (start, end)
one-sided derivatives, `math.inf` where the true derivative is
infinite. `ease_midpoint_slope(c)` returns the derivative at
u = 0.5 (for c < 0 this is exactly -c by symmetry).

Run as a script, this module verifies itself against the
measurements recorded in RECORD-C addendum 4: per-class
endpoint derivatives and midpoint slopes by finite difference,
the identity / step / closed-form special cases, and the
corpus transition population (0.0 x64, -2.0 x18, 2.0 x16,
0.5 x7, 1.035265 x1 — 106 keys, two census routes agreeing).
Exit code 0 means every check passed.
"""

from __future__ import annotations

import math
import sys

# Finite-difference steps for the self-verification. Bounded,
# named, and chosen so float64 noise stays two orders below
# the loosest tolerance used below.
FD_H = 1e-6
FD_TOL = 1e-3
INF_QUOTIENT_MIN = 100.0

# The corpus transition population of record (RECORD-C
# addendum 4): every distinct transition value != 1 in the
# Modification App animation population, with key counts.
CORPUS_TRANSITIONS: dict[float, int] = {
    0.0: 64,
    -2.0: 18,
    2.0: 16,
    0.5: 7,
    1.035265: 1,
}


def ease(x: float, c: float) -> float:
    """Godot `Math::ease(x, c)`, operation-for-operation."""
    if x < 0.0:
        x = 0.0
    elif x > 1.0:
        x = 1.0
    if c > 0.0:
        if c < 1.0:
            return 1.0 - math.pow(1.0 - x, 1.0 / c)
        return math.pow(x, c)
    if c < 0.0:
        if x < 0.5:
            return math.pow(x * 2.0, -c) * 0.5
        return (1.0 - math.pow(1.0 - (x - 0.5) * 2.0, -c)) * 0.5 + 0.5
    return 0.0


def ease_endpoint_derivs(c: float) -> tuple[float, float]:
    """(start, end) one-sided derivatives of `ease(u, c)`.

    p > 1 -> (0, p); p == 1 -> (1, 1); 0 < p < 1 -> (1/p, 0);
    p == 0 -> (0, 0) (the constant-0 function); p == -1 ->
    (1, 1) (the identity); -1 < p < 0 -> (inf, inf);
    p < -1 -> (0, 0).
    """
    if c > 1.0:
        return (0.0, c)
    if c == 1.0:
        return (1.0, 1.0)
    if c > 0.0:
        return (1.0 / c, 0.0)
    if c == 0.0:
        return (0.0, 0.0)
    if c == -1.0:
        return (1.0, 1.0)
    if c > -1.0:
        return (math.inf, math.inf)
    return (0.0, 0.0)


def ease_midpoint_slope(c: float) -> float:
    """Derivative of `ease(u, c)` at u = 0.5.

    For c < 0 both halves of the curve meet at the midpoint
    with slope exactly -c. For c >= 1 the slope is
    c * 0.5^(c-1); for 0 < c < 1 it is (1/c) * 0.5^(1/c - 1);
    for c == 0 the function is constant 0.
    """
    if c < 0.0:
        return -c
    if c == 0.0:
        return 0.0
    if c >= 1.0:
        return c * math.pow(0.5, c - 1.0)
    return (1.0 / c) * math.pow(0.5, 1.0 / c - 1.0)


# The derivative table of record: representative exponents per
# class with their endpoint derivatives and midpoint slope.
# EASE.md carries the same table in prose.
DERIVATIVE_TABLE: list[tuple[float, float, float, float]] = [
    # (c, d_start, d_end, d_mid)
    (2.0, 0.0, 2.0, 1.0),
    (1.035265, 0.0, 1.035265, ease_midpoint_slope(1.035265)),
    (1.0, 1.0, 1.0, 1.0),
    (0.5, 2.0, 0.0, 1.0),
    (0.0, 0.0, 0.0, 0.0),
    (-0.5, math.inf, math.inf, 0.5),
    (-1.0, 1.0, 1.0, 1.0),
    (-2.0, 0.0, 0.0, 2.0),
]


def _quotient_start(c: float, h: float) -> float:
    return (ease(h, c) - ease(0.0, c)) / h


def _quotient_end(c: float, h: float) -> float:
    return (ease(1.0, c) - ease(1.0 - h, c)) / h


def _slope_mid(c: float, h: float) -> float:
    return (ease(0.5 + h, c) - ease(0.5 - h, c)) / (2.0 * h)


def verify() -> int:
    """Self-verification against the recorded measurements.

    Returns the number of failed checks; prints one line per
    check. Every expected value comes from the derivative
    table above, which is the analytic content of RECORD-C
    addendum 4 — the finite differences are the measurement,
    the table is the claim, and a disagreement fails loudly.
    """
    failures = 0

    def check(name: str, ok: bool, detail: str) -> None:
        nonlocal failures
        if not ok:
            failures += 1
        print(f"{'PASS' if ok else 'FAIL'} {name}: {detail}")

    for c, d_start, d_end, d_mid in DERIVATIVE_TABLE:
        # Midpoint slope: central difference, all classes.
        measured_mid = _slope_mid(c, FD_H)
        check(
            f"midpoint-slope c={c}",
            abs(measured_mid - d_mid) <= FD_TOL,
            f"measured {measured_mid:.6f}, table {d_mid:.6f}",
        )
        # Endpoint derivatives: one-sided differences where the
        # true derivative is finite.
        for side, expected, quotient in (
            ("start", d_start, _quotient_start(c, FD_H)),
            ("end", d_end, _quotient_end(c, FD_H)),
        ):
            if math.isinf(expected):
                grows = _quotient_start(c, FD_H / 16.0) > quotient \
                    if side == "start" else \
                    _quotient_end(c, FD_H / 16.0) > quotient
                check(
                    f"deriv-{side} c={c}",
                    quotient > INF_QUOTIENT_MIN and grows,
                    f"quotient {quotient:.1f} at h={FD_H:g} and "
                    f"growing as h shrinks (true derivative inf)",
                )
            elif expected == 0.0 and c > 1.0 and side == "start":
                # u^c with c barely above 1: the one-sided
                # quotient at h is exactly h^(c-1), which
                # converges to the true 0 too slowly for a
                # fixed-h tolerance (at c=1.035265, h=1e-6 it
                # is 0.614). Measure the convergence law
                # itself: quotient == h^(c-1) and shrinking
                # as h shrinks.
                predicted = math.pow(FD_H, c - 1.0)
                smaller = _quotient_start(c, FD_H / 16.0)
                check(
                    f"deriv-{side} c={c}",
                    abs(quotient - predicted) <= FD_TOL and smaller < quotient,
                    f"quotient {quotient:.6f} == h^(c-1) "
                    f"{predicted:.6f}, and {smaller:.6f} at "
                    f"h/16 — converging to the table's 0",
                )
            else:
                check(
                    f"deriv-{side} c={c}",
                    abs(quotient - expected) <= FD_TOL,
                    f"measured {quotient:.6f}, table {expected:.6f}",
                )
        # Endpoint values: ease runs 0 -> 1, except c == 0,
        # which is the constant 0.
        end_expected = 0.0 if c == 0.0 else 1.0
        check(
            f"endpoints c={c}",
            ease(0.0, c) == 0.0 and ease(1.0, c) == end_expected,
            f"ease(0)={ease(0.0, c)}, ease(1)={ease(1.0, c)}",
        )

    # Closed-form special cases, sampled on a fixed grid.
    grid = [i / 16.0 for i in range(17)]
    check(
        "identity c=-1",
        all(abs(ease(u, -1.0) - u) < 1e-12 for u in grid),
        "ease(u, -1) == u on a 17-point grid",
    )
    check(
        "step c=0",
        all(ease(u, 0.0) == 0.0 for u in grid),
        "ease(u, 0) == 0 on a 17-point grid",
    )
    check(
        "square c=2",
        all(abs(ease(u, 2.0) - u * u) < 1e-12 for u in grid),
        "ease(u, 2) == u^2 on a 17-point grid",
    )
    check(
        "ease-out c=0.5",
        all(abs(ease(u, 0.5) - (1.0 - (1.0 - u) ** 2)) < 1e-12 for u in grid),
        "ease(u, 0.5) == 1-(1-u)^2 on a 17-point grid",
    )
    check(
        "in-out c=-2 midpoint continuity",
        abs(ease(0.5, -2.0) - 0.5) < 1e-12
        and abs(_slope_mid(-2.0, FD_H) - 2.0) <= FD_TOL,
        "both halves meet at (0.5, 0.5) with slope 2",
    )

    # Every distinct corpus transition value is exercised.
    total = sum(CORPUS_TRANSITIONS.values())
    check(
        "corpus population",
        total == 106 and len(CORPUS_TRANSITIONS) == 5,
        f"{len(CORPUS_TRANSITIONS)} distinct values, {total} keys "
        "(RECORD-C addendum 4: 106 keys, two routes agreeing)",
    )
    for c in CORPUS_TRANSITIONS:
        samples = [ease(u, c) for u in grid]
        monotone = all(b >= a for a, b in zip(samples, samples[1:]))
        check(
            f"corpus c={c} monotone",
            monotone or c == 0.0,
            "non-decreasing on the grid" if c != 0.0 else "constant 0",
        )

    print(f"verify: {failures} failure(s)")
    return failures


def main(argv: list[str]) -> int:
    if len(argv) > 2 or (len(argv) == 2 and argv[1] != "--verify"):
        print("usage: godot_ease.py [--verify]", file=sys.stderr)
        return 2
    return 1 if verify() else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
