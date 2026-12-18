# BoundedSum Reference Module

Detail for `TIGER_STYLE_CSHARP.md` §31. Open with `muse.read` when implementing or reviewing the reference example, its exception hierarchy, or its self-test.

## 31. Reference Module

The reference computes a total from at most **1,024 nonnegative
integers**, with a maximum total of **1,000,000**. It validates count
first, then visits elements in order, returning the first element or
budget error encountered. It uses `value > TotalMax - total` before
addition, which cannot overflow in either `checked` or default
context, so the arithmetic contract does not depend on a project
setting. The input is never modified; no partial result is published.
The caller must not mutate the list concurrently during the call. The
list already exists: upstream byte parsing needs its own byte,
allocation, and depth limits before it can build one.

Note how the type system retires whole classes of runtime failure the
dynamic-language versions of this module must reject by hand: a
caller passing a string or a float cannot compile. What remains at
runtime is exactly what the contract must still defend — absence
(null), domain violations (negative values), and the two budgets.

Time is O(n) with n ≤ 1,024 for the admitted loop. The method itself
allocates nothing beyond the exception on a rejection path; input
storage and validation overhead are separate costs.

Complete source (in a project with `<Nullable>enable`):

```csharp
// Bounded pure arithmetic; no state, no I/O, safe to call concurrently
// over inputs the caller does not mutate during the call.

public abstract class ValidationException : Exception
{
    protected ValidationException(string message) : base(message) { }
}

public sealed class InvalidInputException : ValidationException
{
    public InvalidInputException(string message) : base(message) { }
}

public sealed class InvalidItemException : ValidationException
{
    public InvalidItemException(string message) : base(message) { }
}

public sealed class TooManyItemsException : ValidationException
{
    public TooManyItemsException(string message) : base(message) { }
}

public sealed class TotalExceededException : ValidationException
{
    public TotalExceededException(string message) : base(message) { }
}

public static class BoundedSum
{
    public const int ItemCountMax = 1024;
    public const int TotalMax = 1_000_000;

    // Contract: items may be null only as a caller bug; reject it.
    // Elements must be >= 0. Returns a total <= TotalMax.
    // Throws InvalidInputException, InvalidItemException,
    // TooManyItemsException, or TotalExceededException on rejection.
    public static int Sum(IReadOnlyList<int>? items)
    {
        if (items is null)
        {
            throw new InvalidInputException("expected a list of integers");
        }
        if (items.Count > ItemCountMax)
        {
            throw new TooManyItemsException("item count exceeds limit");
        }
        var total = 0;
        foreach (var value in items)
        {
            if (value < 0)
            {
                throw new InvalidItemException(
                    "expected a nonnegative integer");
            }
            if (value > TotalMax - total)
            {
                throw new TotalExceededException("total exceeds limit");
            }
            total += value;
        }
        return total;
    }
}
```

The self-test below mirrors the guide's §28 split: four validation
cases (empty, single, exactly at budget, exactly at count) and six
adversarial ones (null, negative, count + 1, single element over
budget, accumulation over budget, and `int.MaxValue`, which the
pre-addition check rejects without overflowing). Run as a console
project, it prints `C#: 10 cases passed`.

```csharp
public static class Program
{
    public static void Main()
    {
        (IReadOnlyList<int> Items, int Expected)[] successful =
        {
            (Array.Empty<int>(), 0),
            (new[] { 1 }, 1),
            (new[] { 999_999, 1 }, BoundedSum.TotalMax),
            (new int[BoundedSum.ItemCountMax], 0),
        };
        foreach (var (items, expected) in successful)
        {
            if (BoundedSum.Sum(items) != expected)
            {
                throw new InvalidOperationException(
                    "success postcondition failed");
            }
        }

        (IReadOnlyList<int>? Items, Type Error)[] rejected =
        {
            (null, typeof(InvalidInputException)),
            (new[] { -1 }, typeof(InvalidItemException)),
            (new int[BoundedSum.ItemCountMax + 1],
                typeof(TooManyItemsException)),
            (new[] { 1_000_001 }, typeof(TotalExceededException)),
            (new[] { BoundedSum.TotalMax, 1 },
                typeof(TotalExceededException)),
            (new[] { int.MaxValue }, typeof(TotalExceededException)),
        };
        foreach (var (items, error) in rejected)
        {
            try
            {
                BoundedSum.Sum(items);
            }
            catch (ValidationException ex) when (ex.GetType() == error)
            {
                continue;
            }
            throw new InvalidOperationException(
                "invalid request was accepted");
        }
        Console.WriteLine("C#: 10 cases passed");
    }
}
```

This is a deliberately small reference for arithmetic and contracts,
not a claim to implement the file, process, or async policies
described elsewhere.
