"""Turns metres into feet."""

import sys


def feet(metres: float) -> float:
    """Return the length in feet. A depth is never negative."""
    if metres < 0:
        raise ValueError(f"metres must not be negative: {metres}")
    return metres * 3.28084


def main() -> None:
    """Print one converted length."""
    print(f"{feet(float(sys.argv[1])):.1f}")
