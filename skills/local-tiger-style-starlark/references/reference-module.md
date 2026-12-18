# Tiger Style Starlark — Reference Module

Detail for `TIGER_STYLE_STARLARK.md`. Open when writing or reviewing a
bounded `.bzl` helper and a worked example is worth more than the rule:
a private validator plus two public helpers, written to the Bazel
dialect (bounded ints, `fail` messages, frozen-safe copy-then-modify).
It is deliberately about *bounds arithmetic* — the place where Python
reflexes (arbitrary precision, sentinel returns) do the most damage
in Starlark.

```python
"""Bounded collection helpers for Starlark build logic.

Contract: inputs are lists of ints in the Bazel Starlark dialect sense.
Every helper validates before it computes, fails with a prefixed
message on contract violation, and never mutates its inputs. Starlark
has no exceptions: `fail` is the only error channel, so the message
prefix names the helper that raised it.
"""

MAX_ITEMS = 1024
MAX_TOTAL = 1000000

def _check_ints(values, name):
    if len(values) > MAX_ITEMS:
        fail("%s: %d items exceeds limit %d" % (name, len(values), MAX_ITEMS))
    for i in range(len(values)):
        if type(values[i]) != "int":
            fail("%s[%d]: expected int, got %s" % (name, i, type(values[i])))

def bounded_concat(first, second):
    """Concatenate two bounded int lists into a new list.

    Args:
        first: The leading list of ints (at most MAX_ITEMS).
        second: The trailing list of ints (at most MAX_ITEMS).

    Returns:
        A new list holding first's items then second's; the combined
        length must also fit MAX_ITEMS. Inputs are not mutated.
    """
    _check_ints(first, "bounded_concat.first")
    _check_ints(second, "bounded_concat.second")
    if len(first) + len(second) > MAX_ITEMS:
        fail("bounded_concat: combined length %d exceeds limit %d" %
             (len(first) + len(second), MAX_ITEMS))
    result = []
    for item in first:
        result.append(item)
    for item in second:
        result.append(item)
    return result

def bounded_sum(values):
    """Sum a bounded list of ints under an absolute total cap.

    Args:
        values: The list of ints to sum (at most MAX_ITEMS items).

    Returns:
        The sum, whose absolute value never exceeds MAX_TOTAL; the
        running total is checked after every addition, so a list that
        only overshoots mid-way still fails instead of wrapping or
        silently returning an out-of-contract value.
    """
    _check_ints(values, "bounded_sum.values")
    total = 0
    for item in values:
        total += item
        if total > MAX_TOTAL or total < -MAX_TOTAL:
            fail("bounded_sum: running total %d exceeds cap %d" %
                 (total, MAX_TOTAL))
    return total
```

Validation record (primo, recorded house tools): buildifier 10.1.0
`-mode=check` exits 0; buildifier lint in Diver's exact argument
shape (`-lint warn -mode check -warnings all -format json -type bzl`)
reports `success: true` with an empty warnings array. starlark-rust
0.13.0 evaluation of driver files loading the module: valid cases
(`bounded_sum([1, 2, 3, 4]) == 10`, `bounded_concat([1, 2], [3]) ==
[1, 2, 3]`) exit 0; the overflow driver (`[999999, 2]`) aborts with
`fail: bounded_sum: running total 1000001 exceeds cap 1000000`,
exit 1; the type-violation driver (`[1, "2", 3]`) aborts with
`fail: bounded_sum.values[1]: expected int, got string`, exit 1.
