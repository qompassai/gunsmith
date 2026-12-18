# Tiger Style Groovy — Arch Gates and Reference Module

Detail for `references/TIGER_STYLE_GROOVY.md`: exact Arch Linux commands and the full reference class. Open when compiling/running the reference or copying its shape.

## 27. Arch Linux Development

The Owner's workstation is Arch Linux; the development loop is:

```sh
# Confirm the toolchain actually installed (the claims of §2):
pacman -Q groovy            # verify the installed version
groovy --version
groovyc --version

# Compile gate: the reference class (§31) and any shipped class.
groovyc -d build/classes src/main/groovy/ai/qompass/example/BoundedTotal.groovy

# Run its self-check main:
groovy -cp build/classes ai.qompass.example.BoundedTotal

# Lint gate, only once npm-groovy-lint is installed (§2):
npm-groovy-lint --path src/main/groovy --failon warning
```

---

## 31. Reference Module

Bounded summation reference: at most 1,024 nonnegative integers, total at most 1,000,000, `@CompileStatic`, precise exception subtypes, self-checking `main` exercising validation and adversarial halves (9 cases). Compile/run commands above (§27).

```groovy
package ai.qompass.example

import groovy.transform.CompileStatic

/**
 * Bounded summation of nonnegative integer quantities.
 *
 * Contract: accepts a list of at most {@link #ITEM_COUNT_MAX} longs,
 * each in [0, {@link #TOTAL_MAX}], whose running total never exceeds
 * {@link #TOTAL_MAX}. Violations throw a precise subtype of
 * {@link ValidationException}; the input list is never modified.
 */
@CompileStatic
class BoundedTotal {

    static final int ITEM_COUNT_MAX = 1_024
    static final long TOTAL_MAX = 1_000_000L

    /** A request violates this class's public contract. */
    static class ValidationException extends RuntimeException {
        ValidationException(String message) { super(message) }
    }

    /** The items argument itself is unusable (null). */
    static class InvalidInputException extends ValidationException {
        InvalidInputException(String message) { super(message) }
    }

    /** One item is negative. */
    static class InvalidItemException extends ValidationException {
        InvalidItemException(String message) { super(message) }
    }

    /** The item count exceeds {@link #ITEM_COUNT_MAX}. */
    static class TooManyItemsException extends ValidationException {
        TooManyItemsException(String message) { super(message) }
    }

    /** The running total would exceed {@link #TOTAL_MAX}. */
    static class TotalExceededException extends ValidationException {
        TotalExceededException(String message) { super(message) }
    }

    /**
     * Sum the items under the class contract.
     *
     * @param items non-null list of nonnegative values; not modified
     * @return the total, in [0, {@link #TOTAL_MAX}]
     * @throws InvalidInputException if items is null
     * @throws TooManyItemsException if items.size() exceeds the count bound
     * @throws InvalidItemException if any item is negative
     * @throws TotalExceededException if the total would exceed the cap
     */
    static long total(List<Long> items) {
        if (items == null) {
            throw new InvalidInputException('items must not be null')
        }
        if (items.size() > ITEM_COUNT_MAX) {
            throw new TooManyItemsException("item count exceeds limit: ${ITEM_COUNT_MAX}")
        }
        long total = 0L
        for (Long boxed : items) {
            if (boxed == null) {
                throw new InvalidItemException('items must not contain null')
            }
            long value = boxed.longValue()
            if (value < 0L) {
                throw new InvalidItemException('items must be nonnegative')
            }
            // Checked before adding: value <= TOTAL_MAX - total cannot overflow.
            if (value > TOTAL_MAX - total) {
                throw new TotalExceededException("total exceeds limit: ${TOTAL_MAX}")
            }
            total += value
        }
        assert total >= 0L && total <= TOTAL_MAX : 'postcondition: total within cap'
        return total
    }

    static void main(String[] args) {
        expectAccepted([], 0L)
        expectAccepted([1L], 1L)
        expectAccepted([999_999L, 1L], TOTAL_MAX)
        expectAccepted(Collections.nCopies(ITEM_COUNT_MAX, 0L), 0L)
        expectRejected(null, InvalidInputException)
        expectRejected([-1L], InvalidItemException)
        expectRejected(Collections.nCopies(ITEM_COUNT_MAX + 1, 0L), TooManyItemsException)
        expectRejected([TOTAL_MAX, 1L], TotalExceededException)
        expectRejected([Long.MAX_VALUE], TotalExceededException)
        println 'Groovy: 9 cases passed'
    }

    private static void expectAccepted(List<Long> items, long expected) {
        if (total(items) != expected) {
            throw new IllegalStateException('success postcondition failed')
        }
    }

    private static void expectRejected(List<Long> items,
                                       Class<? extends ValidationException> type) {
        try {
            total(items)
        } catch (ValidationException e) {
            if (type.isInstance(e)) {
                return
            }
            throw new IllegalStateException("wrong rejection type: ${e.class.name}")
        }
        throw new IllegalStateException('invalid request was accepted')
    }
}
```
