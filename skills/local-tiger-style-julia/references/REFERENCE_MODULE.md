<!-- Detail file for TIGER_STYLE_JULIA.md — reference module, repo layout. -->
# Tiger Style Julia — Reference Module and Layout

Detail for `TIGER_STYLE_JULIA.md` §3, §4, §6, §7, §15, §16. Open when
writing a bounded public API, a domain exception hierarchy, or laying
out a new package.

## Reference module: BoundedTotals

Computes a total from at most **1,024 nonnegative integers**, maximum
total **1,000,000** — the family reference contract in Julia's shape: a
module with a typed public function, domain exceptions, checked
arithmetic (Julia integers wrap silently, so the overflow check
precedes the addition), and a self-test `main` exercising both halves
of the testing split. Runs with
`julia --project=. src/BoundedTotals.jl` in script mode (the
`abspath(PROGRAM_FILE)` guard) and is includable as a module otherwise.

```julia
"""
    BoundedTotals

Bounded summation of nonnegative integer quantities.

The public contract is [`bounded_total`](@ref): at most
[`ITEM_COUNT_MAX`](@ref) items, each nonnegative, with a running total
of at most [`TOTAL_MAX`](@ref). Contract violations throw a subtype of
[`BoundedTotalError`](@ref); the input is never modified.
"""
module BoundedTotals

export BoundedTotalError, InvalidInputError, InvalidItemError
export TooManyItemsError, TotalExceededError, bounded_total

"""Maximum number of items accepted from one caller."""
const ITEM_COUNT_MAX = 1_024

"""Maximum permitted total."""
const TOTAL_MAX = 1_000_000

"""A request violates the BoundedTotals contract."""
abstract type BoundedTotalError <: Exception end

"""The items argument is not an integer collection."""
struct InvalidInputError <: BoundedTotalError
    message::String
end

"""One item violates the per-item contract (negative)."""
struct InvalidItemError <: BoundedTotalError
    message::String
end

"""The item count exceeds ITEM_COUNT_MAX."""
struct TooManyItemsError <: BoundedTotalError
    message::String
end

"""The running total would exceed TOTAL_MAX."""
struct TotalExceededError <: BoundedTotalError
    message::String
end

Base.showerror(io::IO, err::BoundedTotalError) = print(io, err.message)

"""
    bounded_total(items::AbstractVector{<:Integer}) -> Int

Sum `items` under the module contract.

# Contract
- `items` has at most `ITEM_COUNT_MAX` elements (checked first).
- Every element is nonnegative.
- The running total never exceeds `TOTAL_MAX`; the check is made
  before each addition because Julia integers wrap on overflow.
- Throws a `BoundedTotalError` subtype on any violation; never
  mutates `items`; the return value is in `0:TOTAL_MAX`.
"""
function bounded_total(items::AbstractVector{<:Integer})::Int
    if length(items) > ITEM_COUNT_MAX
        throw(TooManyItemsError("item count exceeds limit: $ITEM_COUNT_MAX"))
    end
    total = 0
    for value in items
        if value < 0
            throw(InvalidItemError("items must be nonnegative"))
        end
        # Checked before converting or adding, in the value's own
        # type: the comparison cannot overflow, and afterwards
        # Int(value) is exact because value <= TOTAL_MAX.
        if value > TOTAL_MAX - total
            throw(TotalExceededError("total exceeds limit: $TOTAL_MAX"))
        end
        total += Int(value)
    end
    @assert 0 <= total <= TOTAL_MAX "postcondition: total within cap"
    return total
end

# A wrong-typed argument is a contract violation, not a MethodError
# from inside the module: reject it at the boundary with the domain type.
function bounded_total(items)::Int
    throw(InvalidInputError("expected an integer collection, got $(typeof(items))"))
end

function main()::Int
    accepted = (
        (Int[], 0),
        ([1], 1),
        ([999_999, 1], TOTAL_MAX),
        (zeros(Int, ITEM_COUNT_MAX), 0),
    )
    for (items, expected) in accepted
        bounded_total(items) == expected ||
            error("success postcondition failed")
    end
    expect_rejected(nothing, InvalidInputError)
    expect_rejected("12", InvalidInputError)
    expect_rejected([-1], InvalidItemError)
    expect_rejected(zeros(Int, ITEM_COUNT_MAX + 1), TooManyItemsError)
    expect_rejected([TOTAL_MAX, 1], TotalExceededError)
    expect_rejected([typemax(Int)], TotalExceededError)
    println("Julia: 10 cases passed")
    return 0
end

function expect_rejected(items, ::Type{E}) where {E<:BoundedTotalError}
    try
        bounded_total(items)
    catch err
        err isa E && return nothing
        rethrow()
    end
    error("invalid request was accepted")
end

if abspath(PROGRAM_FILE) == @__FILE__
    exit(main())
end

end # module BoundedTotals
```

Two design points the example exists to demonstrate: the fallback
method turns a type violation into the module's own error at the
boundary (the Julia-shaped way to keep `MethodError` from leaking an
implementation detail), and the overflow check is written as
`item > TOTAL_MAX - total` before the addition, because Julia will
not catch the overflow after it.

## Suggested repository layout

```text
BoundedTotals/                # a package
  Project.toml                # deps + [compat] for every entry
  Manifest.toml               # committed for applications
  src/
    BoundedTotals.jl          # module root; include order is explicit
    totals.jl
  test/
    runtests.jl
  .JuliaFormatter.toml        # the one formatter's config
  docs/
    src/index.md
```
