# Mojo Tiger Style — Ownership, Mutation, and Unsafe Detail

Detail for `TIGER_STYLE_MOJO.md` §4 and §9. Open for the argument-convention
review questions, the bounded-mutation fragment, or Mojo 1.1 pointer,
uninitialized-storage, and unsafe-operation detail.

## Argument conventions

| Convention | Meaning | Review question |
| --- | --- | --- |
| `value: T` / `imm value: T` | Immutable reference (`imm` is current spelling) | Is inspection sufficient? |
| `mut value: T` | Mutable reference | Is mutation required and exclusive? |
| `var value: T` | Callee owns the value | Is ownership transfer part of the API? |
| `out value: T` | Callee initializes an output | Is initialization complete on success? |
| `ref value: T` | Parametric mutability | Is this generality necessary? |
| `deinit self` | Destructive/deinitializing access | Is cleanup precisely owned? |

## Bounded validated mutation (fragment)

Not a standalone program. The only mutation follows every rejection
check; rejected calls preserve `remaining`; the nonnegative bounds
prove subtraction cannot underflow for a valid `Int` input.

```mojo
def consume_budget(mut remaining: Int, amount: Int) raises:
    if remaining < 0:
        raise Error("invalid remaining budget")
    if amount < 0:
        raise Error("amount must be nonnegative")
    if amount > remaining:
        raise Error("budget exhausted")
    remaining -= amount
```

## Pointers and unsafe operations (Mojo 1.1)

Current documentation (Mojo 1.1) uses the unified pointer family -
`MutPointer` for a mutable pointee and `ImmPointer` for an immutable
one, plus `ImmOpaquePointer` and `OptionalPointer` - alongside
`OwnedPointer` and `ArcPointer`; the pre-unification aliases
(`MutUnsafePointer`, `ImmUnsafePointer`, `ImmutPointer`,
`OptionalUnsafePointer`, and the rest) were removed in 1.1, and
`UnsafePointer` itself is deprecated in favour of `Pointer`.
Mutability now lives in the pointer type: prefer explicit
`MutPointer`/`ImmPointer` at the call site, and treat a mutability
cast as an unsafe operation (`unsafe_mut_cast()`), not a convenience.

Unsafety is marked per operation, not per type. The raw memory and
pointer operations carry `unsafe_` spellings - `unsafe_memcpy()`,
`unsafe_memset()`, `unsafe_destroy_n()`, `Pointer.unsafe_write()`,
`unsafe_deinit_pointee()`, and their siblings - and the
pre-`unsafe_` spellings were removed in 1.1. An `unsafe_` call site
is the review point: its preconditions are the caller's contract.
Where a safe counterpart exists, prefer it: `Pointer.write()` and
`MaybeUninit.write()` overwrite a live value safely when the pointee
type is trivially deinitializable, because no resource can leak.

Uninitialized storage is `MaybeUninit` (renamed from
`UnsafeMaybeUninit` in 1.1). It conforms to `Movable`,
`Copyable`/`ImplicitlyCopyable`, and `Deinitable` only when the
contained type is trivially movable, copyable, or deinitable
respectively, so lifecycle mistakes that were silent memory-safety
bugs are now compile-time errors. Do not reintroduce the old name or
assume unconditional conformance.

`Pointer` also retains operations with explicit unsafe contracts;
safe conveniences do not make every raw pointer operation safe.
Confirm the API for the pinned release instead of copying legacy
`UnsafePointer` examples indiscriminately. See
[pointers](https://mojolang.org/docs/manual/pointers/) and the
[Mojo 1.1 release notes](https://mojolang.org/releases/v1.1.0/).

