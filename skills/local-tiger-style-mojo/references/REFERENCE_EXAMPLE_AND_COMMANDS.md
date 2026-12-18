# Mojo Tiger Style — Reference Example and Test Commands

Detail for `TIGER_STYLE_MOJO.md`. Open when adopting the bounded-window
example, running its tests, or setting up a formatting gate.

## Complete reference example

Save this fence as `test_bounded_window.mojo`. It bounds range arithmetic and sums a validated
window without mutating the caller's list. At most 4096 values are visited; each visited value
must be in `0..1000`. Values outside the selected window are intentionally not validated.

This is an instructional CPU example, reviewed against the documented syntax. It has not
been compiler-tested here. Run it with the pinned compatible Mojo toolchain before adopting
it as production code. It makes no claim about container allocation failure recovery. The typed list literals follow
the current [List API](https://mojolang.org/docs/std/collections/list/List/).

```mojo
from std.collections import List
from std.testing import TestSuite, assert_equal, assert_raises

comptime ITEM_COUNT_MAX = 4096
comptime ITEM_VALUE_MAX = 1000

def checked_end(offset: Int, count: Int, length: Int) raises -> Int:
    if length < 0 or length > ITEM_COUNT_MAX:
        raise Error("length outside supported range")
    if offset < 0 or offset > length:
        raise Error("offset outside input")
    if count < 0:
        raise Error("count must be nonnegative")

    # offset <= length makes subtraction safe before computing the end.
    if count > length - offset:
        raise Error("window exceeds input")
    return offset + count

def sum_window(values: List[Int], offset: Int, count: Int) raises -> Int:
    var end = checked_end(offset, count, len(values))
    var total: Int = 0
    for index in range(offset, end):
        var value = values[index]
        if value < 0 or value > ITEM_VALUE_MAX:
            raise Error("value outside supported range")
        # At most 4096 nonnegative terms of at most 1000: total <= 4096000.
        total += value
    return total

def test_empty_window() raises:
    var values = List[Int]()
    assert_equal(sum_window(values, 0, 0), 0)

def test_selected_window() raises:
    var values: List[Int] = [2, 3, 5, 7]
    assert_equal(sum_window(values, 1, 2), 8)
    assert_equal(sum_window(values, 4, 0), 0)
    assert_equal(values[1], 3)

def test_exact_limits() raises:
    var values = List[Int]()
    for _ in range(ITEM_COUNT_MAX):
        values.append(ITEM_VALUE_MAX)
    assert_equal(
        sum_window(values, 0, ITEM_COUNT_MAX),
        ITEM_COUNT_MAX * ITEM_VALUE_MAX,
    )

def test_invalid_ranges() raises:
    with assert_raises(contains="length outside"):
        _ = checked_end(0, 0, -1)
    with assert_raises(contains="length outside"):
        _ = checked_end(0, 0, ITEM_COUNT_MAX + 1)
    with assert_raises(contains="offset outside"):
        _ = checked_end(-1, 0, 4)
    with assert_raises(contains="offset outside"):
        _ = checked_end(5, 0, 4)
    with assert_raises(contains="count must"):
        _ = checked_end(0, -1, 4)
    with assert_raises(contains="window exceeds"):
        _ = checked_end(3, 2, 4)
    with assert_raises(contains="window exceeds"):
        _ = checked_end(1, Int.MAX, 4)

def test_invalid_values_leave_input_unchanged() raises:
    var negative: List[Int] = [1, -1]
    with assert_raises(contains="value outside"):
        _ = sum_window(negative, 0, 2)
    assert_equal(negative[0], 1)
    assert_equal(negative[1], -1)

    var excessive: List[Int] = [ITEM_VALUE_MAX + 1]
    with assert_raises(contains="value outside"):
        _ = sum_window(excessive, 0, 1)
    assert_equal(excessive[0], ITEM_VALUE_MAX + 1)

def test_values_outside_window_are_not_inspected() raises:
    var values: List[Int] = [-1, 2, 3]
    assert_equal(sum_window(values, 1, 2), 5)

def test_oversized_list_is_rejected() raises:
    var values = List[Int]()
    for _ in range(ITEM_COUNT_MAX + 1):
        values.append(1)
    with assert_raises(contains="length outside"):
        _ = sum_window(values, 0, 0)

def main() raises:
    TestSuite.discover_tests[__functions_in_module()]().run()
```

The arithmetic proof is deliberately small: all range arithmetic follows validation and the
sum is bounded by a constant far below the signed 32-bit maximum. The list itself already
exists when the function begins, so the caller remains responsible for limiting allocation
at ingestion. A production parser must enforce its bound before appending each element.

## Test and build commands

After saving the example above as `test_bounded_window.mojo`, run these commands in
the project's pinned environment:

```sh
mojo --version
mojo run -D ASSERT=all test_bounded_window.mojo
mojo build -O0 -D ASSERT=all test_bounded_window.mojo -o bounded_window_debug
./bounded_window_debug
mojo build -O3 -D ASSERT=all test_bounded_window.mojo -o bounded_window_release
./bounded_window_release
```

The compiler documents optimization, `-D`, and sanitizer options. Address/thread sanitizers
may help on supported targets; check support and run them separately as appropriate. A host
sanitizer is not a proof of device correctness. See
[`mojo build`](https://mojolang.org/docs/cli/build/).

## Formatting gate

Formatting mutates the named source file:

```sh
mojo format test_bounded_window.mojo
```

For a CI formatting gate, run that command in a clean disposable checkout and compare the
tracked file afterward with `git diff --exit-code -- test_bounded_window.mojo`. Do not assume
an undocumented `--check` flag exists in every release. See
[`mojo format`](https://mojolang.org/docs/cli/format/).
