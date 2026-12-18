# BoundedSum Reference Module

Detail for `TIGER_STYLE_JAVA.md` §31. Open when implementing or reviewing the reference example.

## Contract and source

The reference computes a total from at most **1,024 nonnegative
integers**, with a maximum total of **1,000,000**. It validates count
first, then visits elements in order, returning the first
element/budget error encountered. It uses `value > TOTAL_MAX - total`
before addition — primitive `int` addition would wrap silently (§9).
The input is borrowed for the call: never modified, never retained,
and the caller must not mutate it concurrently. No partial successful
result is published. The decoded container already exists: upstream
byte parsing needs its own byte, allocation, and depth limits.

Time is O(n) with n <= 1,024 for the admitted arithmetic loop.
Auxiliary accumulator state is constant-sized; runtime representation,
input storage, validation overhead, and the bundled test fixtures are
separate costs.

Complete source: `examples/BoundedSum.java`. Run instructions and
actual validation results are in the collection README and
VALIDATION.md. This is a deliberately small reference for
arithmetic/contracts, not a claim to implement the file, process, or
concurrency policies described elsewhere.

```java
package ai.qompass.examples;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

/**
 * Bounded pure arithmetic over integer lists.
 *
 * <p>The input is borrowed for the duration of the call only: it is
 * never modified and never retained, and the caller must not mutate it
 * concurrently. A null list, a null element, a negative element, an
 * oversized list, or a total above the budget is rejected with a
 * {@link ValidationException}; no partial result is published.
 */
public final class BoundedSum {

  /** Maximum number of elements admitted in one call. */
  public static final int ITEM_COUNT_MAX = 1024;

  /** Maximum total a call may return. */
  public static final int TOTAL_MAX = 1_000_000;

  private BoundedSum() {}

  /** A request violates this class's public contract. */
  public static class ValidationException extends IllegalArgumentException {
    public ValidationException(String message) {
      super(message);
    }
  }

  /** The list itself is missing or otherwise not a usable input. */
  public static final class InvalidInputException extends ValidationException {
    public InvalidInputException(String message) {
      super(message);
    }
  }

  /** One element is null or outside its permitted range. */
  public static final class InvalidItemException extends ValidationException {
    public InvalidItemException(String message) {
      super(message);
    }
  }

  /** The list holds more than {@link #ITEM_COUNT_MAX} elements. */
  public static final class TooManyItemsException extends ValidationException {
    public TooManyItemsException(String message) {
      super(message);
    }
  }

  /** The running total would exceed {@link #TOTAL_MAX}. */
  public static final class TotalExceededException extends ValidationException {
    public TotalExceededException(String message) {
      super(message);
    }
  }

  /**
   * Returns the total of {@code items}, at most {@link #TOTAL_MAX}.
   *
   * @param items a non-null list of non-null, nonnegative integers, at
   *     most {@link #ITEM_COUNT_MAX} elements; borrowed, never modified
   * @return the sum of the elements, visited in list order
   * @throws InvalidInputException if {@code items} is null
   * @throws TooManyItemsException if the list is oversized
   * @throws InvalidItemException if an element is null or negative
   * @throws TotalExceededException if the total would exceed the budget
   */
  public static int boundedSum(List<Integer> items) {
    if (items == null) {
      throw new InvalidInputException("expected a non-null list of integers");
    }
    if (items.size() > ITEM_COUNT_MAX) {
      throw new TooManyItemsException("item count exceeds limit " + ITEM_COUNT_MAX);
    }
    int total = 0;
    for (Integer boxed : items) {
      if (boxed == null) {
        throw new InvalidItemException("expected a non-null integer element");
      }
      int value = boxed;
      if (value < 0) {
        throw new InvalidItemException("expected a nonnegative integer, got " + value);
      }
      // Check before adding: value + total could overflow int silently.
      if (value > TOTAL_MAX - total) {
        throw new TotalExceededException("total exceeds limit " + TOTAL_MAX);
      }
      total += value;
    }
    return total;
  }

  private static void expectOk(List<Integer> items, int expected) {
    int actual = boundedSum(items);
    if (actual != expected) {
      throw new AssertionError("expected total " + expected + " but got " + actual);
    }
  }

  private static void expectReject(
      List<Integer> items, Class<? extends ValidationException> errorType) {
    try {
      boundedSum(items);
    } catch (ValidationException error) {
      if (errorType.isInstance(error)) {
        return;
      }
      throw new AssertionError(
          "expected " + errorType.getSimpleName() + " but got "
              + error.getClass().getSimpleName());
    }
    throw new AssertionError("invalid request was accepted: " + errorType.getSimpleName());
  }

  public static void main(String[] args) {
    expectOk(List.of(), 0);
    expectOk(List.of(1), 1);
    expectOk(List.of(999_999, 1), TOTAL_MAX);
    expectOk(List.of(TOTAL_MAX), TOTAL_MAX);
    expectOk(Collections.nCopies(ITEM_COUNT_MAX, 0), 0);

    expectReject(null, InvalidInputException.class);
    // List.of rejects null elements at construction; asList admits one.
    expectReject(Arrays.asList(1, null), InvalidItemException.class);
    expectReject(List.of(-1), InvalidItemException.class);
    expectReject(List.of(Integer.MAX_VALUE), TotalExceededException.class);
    expectReject(Collections.nCopies(ITEM_COUNT_MAX + 1, 0), TooManyItemsException.class);
    expectReject(List.of(TOTAL_MAX + 1), TotalExceededException.class);
    expectReject(List.of(TOTAL_MAX, 1), TotalExceededException.class);
    expectReject(List.of(999_999, 2), TotalExceededException.class);

    System.out.println("Java: 13 cases passed");
  }
}
```
