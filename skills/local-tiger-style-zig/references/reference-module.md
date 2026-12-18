# Tiger Style for Zig — Reference Module (§31 detail)

Detail for §31 of [TIGER_STYLE_ZIG.md](TIGER_STYLE_ZIG.md). Open this when
you want the worked example, not on every Zig task. It is a deliberately
small reference for arithmetic/contracts, not a claim to implement the
file, process, or async policies described elsewhere in the guide.

## Contract

The reference computes a total from at most **1,024 nonnegative integers**,
with a maximum total of **1,000,000**. It validates count first, then visits
elements in order, returning the first element/budget error encountered. It
uses `value > maximum - total` before addition. The input remains unchanged;
no partial successful result is published. A caller must not mutate borrowed
input concurrently. The decoded container already exists: upstream byte
parsing needs its own byte, allocation, and depth limits.

Time is O(n) with n <= 1,024 for the admitted arithmetic loop. Auxiliary
accumulator state is constant-sized; runtime representation, input storage,
validation overhead, and the test fixtures are separate costs. The
module uses no allocator; its tests exercise only the declared bounded
arithmetic contract, not filesystem or networking behavior (§28).

## Version gate

Verified by compilation, 2026-10-15. The fixtures use `@splat`, the 0.17
form: array multiplication (`[_]i64{0} ** n`) was removed in 0.17.0 [Z4].
The legacy `**` spelling is valid only through 0.16. This `@splat` module
was extracted and run with the recipe in §27/§28 of the guide on both
toolchains: on the official Zig 0.17.0 tarball (SHA-256 verified against
the download index [Z6]) it passes `zig fmt --check` and all tests in
Debug, ReleaseSafe, and ReleaseFast (2 passed, 0 failed in each mode); on
Zig 0.16.0 it also passes (Debug and ReleaseSafe), while the legacy `**`
spelling passes on 0.16.0 and fails to compile on 0.17.0. Prefer the
`@splat` form on any pin that supports it; keep the legacy form only in
code that must build with a pre-`@splat` toolchain, and record that pin.

## Source

Save as `bounded_sum.zig` and validate with the §27 recipes
(`zig fmt --check`, `zig test`, and `zig test -O ReleaseSafe` /
`-O ReleaseFast` so explicit rejection survives disabled safety checks).

```zig
const std = @import("std");

pub const item_count_max: usize = 1024;
pub const total_max: u64 = 1_000_000;
pub const ValidationError = error{ TooManyItems, InvalidItem, TotalExceeded };

/// Borrows input for this call. No allocation, retained reference, or mutation.
pub fn boundedSum(input: []const i64) ValidationError!u64 {
    if (input.len > item_count_max) return error.TooManyItems;
    var total: u64 = 0;
    for (input) |value| {
        if (value < 0) return error.InvalidItem;
        const amount: u64 = @intCast(value);
        if (amount > total_max - total) return error.TotalExceeded;
        total += amount;
    }
    std.debug.assert(total <= total_max);
    return total;
}

test "bounded sum success and capacity edges" {
    try std.testing.expectEqual(@as(u64, 0), try boundedSum(&.{}));
    try std.testing.expectEqual(@as(u64, 1), try boundedSum(&.{1}));
    try std.testing.expectEqual(total_max, try boundedSum(&.{ 999_999, 1 }));
    const at_limit: [item_count_max]i64 = @splat(0);
    try std.testing.expectEqual(@as(u64, 0), try boundedSum(&at_limit));
    const over_limit: [item_count_max + 1]i64 = @splat(0);
    try std.testing.expectError(error.TooManyItems, boundedSum(&over_limit));
}

test "invalid and overflowing requests are returned as errors" {
    try std.testing.expectError(error.InvalidItem, boundedSum(&.{-1}));
    try std.testing.expectError(error.TotalExceeded, boundedSum(&.{1_000_001}));
    try std.testing.expectError(error.TotalExceeded, boundedSum(&.{ 1_000_000, 1 }));
    try std.testing.expectError(error.TotalExceeded, boundedSum(&.{std.math.maxInt(i64)}));
}
```

Source labels [Z4], [Z6] refer to §41 of the guide.
