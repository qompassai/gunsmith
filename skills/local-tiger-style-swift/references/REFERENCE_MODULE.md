# Tiger Style for Swift — Reference Module

Detail file for `TIGER_STYLE_SWIFT.md`: the family's bounded-sum
contract in Swift 6 language mode — typed error enum, validation before
arithmetic (check-before-add, because Swift's `+` traps on overflow),
self-check `@main` covering the success paths and every failure case.
The contract itself is stated in the code header.

```swift
// Bounded integer accumulation, written for Swift 6 language mode.
//
// Contract: the input is a non-empty array of at most 1,024 nonnegative
// integers whose running total never exceeds 1,000,000. Every violation
// is a typed error (Swift 6 typed throws); nothing traps, force-unwraps,
// or silently clamps. Swift's arithmetic operators trap on overflow,
// so the accumulation checks the cap before each addition instead of
// relying on the trap as a policy.

enum BoundedSumError: Error, Equatable, Sendable {
    case emptyInput
    case itemCountOutOfRange(count: Int, limit: Int)
    case negativeValue(index: Int, value: Int)
    case totalWouldExceedLimit(limit: Int)
}

/// Namespace for the bounded summation contract.
enum BoundedSum {
    static let maxItemCount = 1_024
    static let maxTotal = 1_000_000

    /// Sums `values` under the contract in the file header.
    ///
    /// - Parameter values: Non-empty, at most `maxItemCount` elements,
    ///   each nonnegative, with a running total of at most `maxTotal`.
    /// - Returns: The total, guaranteed in `0...maxTotal`.
    /// - Throws: `BoundedSumError` naming the first violated clause.
    static func sum(_ values: [Int]) throws(BoundedSumError) -> Int {
        guard !values.isEmpty else {
            throw .emptyInput
        }
        guard values.count <= maxItemCount else {
            throw .itemCountOutOfRange(count: values.count, limit: maxItemCount)
        }
        var total = 0
        for (index, value) in values.enumerated() {
            guard value >= 0 else {
                throw .negativeValue(index: index, value: value)
            }
            // Check before adding: `total + value` must stay provably
            // in range, because Swift's `+` traps on overflow.
            guard value <= maxTotal, total <= maxTotal - value else {
                throw .totalWouldExceedLimit(limit: maxTotal)
            }
            total += value
        }
        return total
    }
}

/// Self-check entry point: exercises the contract's success path and
/// each failure case, printing a single summary line.
@main
struct BoundedSumCheck {
    static func main() {
        var passed = 0
        var failed = 0

        func record(_ ok: Bool, _ label: String) {
            if ok {
                passed += 1
            } else {
                failed += 1
                print("FAIL: \(label)")
            }
        }

        func expectValue(_ values: [Int], _ expected: Int, _ label: String) {
            do {
                let result = try BoundedSum.sum(values)
                record(result == expected, label)
            } catch {
                record(false, "\(label) (unexpected throw: \(error))")
            }
        }

        func expectError(_ values: [Int], _ expected: BoundedSumError, _ label: String) {
            do {
                _ = try BoundedSum.sum(values)
                record(false, "\(label) (no error thrown)")
            } catch {
                record(error == expected, label)
            }
        }

        expectValue([1, 2, 3], 6, "small sum")
        expectValue([0, 0], 0, "zeros")
        expectValue([1_000_000], 1_000_000, "at total cap")
        expectError([], .emptyInput, "empty input")
        expectError(
            Array(repeating: 0, count: 1_025),
            .itemCountOutOfRange(count: 1_025, limit: 1_024),
            "count over limit")
        expectError([5, -1], .negativeValue(index: 1, value: -1), "negative item")
        expectError([999_999, 2], .totalWouldExceedLimit(limit: 1_000_000), "total over cap")
        expectError([Int.max], .totalWouldExceedLimit(limit: 1_000_000), "single huge item")

        print("Swift reference: \(passed) passed, \(failed) failed")
    }
}
```

## Validation record — honest negative

This module was *not* compiled or executed: no Swift toolchain existed on
primo or in the sandbox when it was written (probe evidence, 2026-10-17,
in `TOOLCHAIN_LAYOUT_SOURCES.md`). The code was written against the Swift
6.2 documentation and checked by hand for the properties the guide demands
(typed throws, no force-unwrap/force-try, check-before-add). The gate
commands in `TOOLCHAIN_LAYOUT_SOURCES.md` are the exact commands to run
first when a toolchain is installed; until they have run, this module is
a *reviewed* artifact, not a *validated* one, and the guide's verdict for
Swift carries that qualification.
