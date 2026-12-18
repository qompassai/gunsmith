# Kotlin reference module — detail

Detail for `TIGER_STYLE_KOTLIN.md`. Open when you want the worked examples:
a checked slice-end helper and a complete bounded-buffer module. Both use
only Kotlin standard-library features.

## Checked slice end

A complete common-code helper, returning null only for an invalid slice
request:

```kotlin
fun checkedEnd(offset: Int, count: Int, length: Int): Int? {
    if (length < 0 || offset < 0 || count < 0 || offset > length) {
        return null
    }
    if (count > length - offset) {
        return null
    }
    return offset + count
}
```

## BoundedBytes

This standalone file demonstrates a bounded byte buffer with typed capacity rejection and
no mutation on rejected append. It uses only Kotlin standard-library features. It is designed
to keep its core usable in common code; the executable `main` supplies a JVM/CLI test entry.
**It was not compiled in this environment.** Commands below are validation instructions.

The factory bounds allocation to 4,096 bytes. `snapshot` returns a copy, preserving ownership;
callers retaining many snapshots still need their own aggregate memory limit. This type is
single-owner and not thread-safe. Logical clear is not secure erasure.

```kotlin
private const val CAPACITY_BYTES_MAX = 4096

sealed interface BufferCreation {
    data class Created(val buffer: BoundedBytes) : BufferCreation
    data class InvalidCapacity(val requested: Int) : BufferCreation
}

sealed interface AppendResult {
    data object Appended : AppendResult
    data class CapacityExceeded(val remaining: Int, val requested: Int) : AppendResult
}

class BoundedBytes private constructor(private val storage: ByteArray) {
    var size: Int = 0
        private set

    val remaining: Int
        get() {
            check(size >= 0 && size <= storage.size)
            return storage.size - size
        }

    fun tryAppend(input: ByteArray): AppendResult {
        val available = remaining
        if (input.size > available) {
            return AppendResult.CapacityExceeded(available, input.size)
        }
        // Admission proves this sum fits storage.size and Int.
        val end = size + input.size
        input.copyInto(storage, destinationOffset = size)
        size = end
        return AppendResult.Appended
    }

    fun snapshot(): ByteArray = storage.copyOfRange(0, size)

    fun clear() {
        size = 0
    }

    companion object {
        fun create(capacity: Int): BufferCreation {
            if (capacity < 0 || capacity > CAPACITY_BYTES_MAX) {
                return BufferCreation.InvalidCapacity(capacity)
            }
            return BufferCreation.Created(BoundedBytes(ByteArray(capacity)))
        }
    }
}

private fun createForTest(capacity: Int): BoundedBytes =
    when (val result = BoundedBytes.create(capacity)) {
        is BufferCreation.Created -> result.buffer
        is BufferCreation.InvalidCapacity -> error("Invalid test fixture")
    }

fun main() {
    check(BoundedBytes.create(-1) is BufferCreation.InvalidCapacity)
    check(BoundedBytes.create(CAPACITY_BYTES_MAX + 1) is BufferCreation.InvalidCapacity)

    val empty = createForTest(0)
    check(empty.tryAppend(byteArrayOf()) == AppendResult.Appended)
    check(empty.tryAppend(byteArrayOf(1)) == AppendResult.CapacityExceeded(0, 1))
    check(empty.size == 0)

    val buffer = createForTest(4)
    val source = byteArrayOf(1, 2)
    check(buffer.tryAppend(source) == AppendResult.Appended)
    source[0] = 9
    check(buffer.snapshot().contentEquals(byteArrayOf(1, 2)))

    val before = buffer.snapshot()
    check(buffer.tryAppend(byteArrayOf(3, 4, 5)) == AppendResult.CapacityExceeded(2, 3))
    check(buffer.snapshot().contentEquals(before))
    check(buffer.size == 2)
    check(buffer.tryAppend(byteArrayOf(3, 4)) == AppendResult.Appended)
    check(buffer.remaining == 0)
    check(buffer.tryAppend(byteArrayOf()) == AppendResult.Appended)

    val snapshot = buffer.snapshot()
    snapshot[0] = 99
    check(buffer.snapshot()[0] == 1.toByte())
    buffer.clear()
    check(buffer.size == 0 && buffer.remaining == 4)
    check(buffer.tryAppend(byteArrayOf(7)) == AppendResult.Appended)

    val maximum = createForTest(CAPACITY_BYTES_MAX)
    check(maximum.tryAppend(ByteArray(CAPACITY_BYTES_MAX)) == AppendResult.Appended)
    check(maximum.tryAppend(byteArrayOf(1)) == AppendResult.CapacityExceeded(0, 1))
    println("BoundedBytes checks passed")
}
```

Save the fence as `BoundedBytes.kt`; use the project's reviewed Kotlin 2.4.x compiler:

```sh
kotlinc BoundedBytes.kt -include-runtime -d bounded-bytes.jar
java -jar bounded-bytes.jar
```

These commands exercise JVM behavior only. Move the core and equivalent tests into the
appropriate commonMain/commonTest source sets for target-specific validation.


## API references cited by the guide

- [runBlocking](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/run-blocking.html)
- [Channel](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines.channels/-channel/)
- [withTimeout](https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/with-timeout.html)
- [Kotlin/Native C interop](https://kotlinlang.org/docs/native-c-interop.html)
