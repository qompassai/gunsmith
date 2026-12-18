# Tiger Style for Odin — Complete Reference Package

Open when adapting the bounded-buffer pattern from `TIGER_STYLE_ODIN.md` §13. Compile and
test with the reviewed compiler before relying on it — it was not compiled when written.

This standalone package demonstrates fixed storage, bounded append, a pre-mutation capacity
check, copy-out instead of a returned internal alias, and tests for rejection without mutation.
It uses no dynamic allocation in its buffer operations. **It was not compiled here.**

Save the code as `bounded_bytes.odin` in an otherwise isolated package directory, then run
`odin test .` with the reviewed compiler. The testing interface is documented in
[core:testing](https://pkg.odin-lang.org/core/testing/).

The object has a fixed maximum of 4,096 bytes and a chosen logical capacity. The public struct
is a caller-owned demonstration, not opaque enforced encapsulation. Fields must not be
mutated except by these procedures. One owner may mutate it at a time. Input and destination
must be valid for their lengths and must not overlap the object's backing storage. Invalid
pointer provenance/lifetime cannot be repaired by checking an integer length.

<details>
<summary>Open bounded_bytes.odin — implementation and tests</summary>

```odin
package bounded_bytes

import "core:testing"

CAPACITY_BYTES_MAX :: 4096

Buffer_Status :: enum {
    Ok,
    Invalid_Capacity,
    Invalid_State,
    Capacity_Exceeded,
    Destination_Too_Small,
}

Bounded_Bytes :: struct {
    storage:  [CAPACITY_BYTES_MAX]u8,
    length:   int,
    capacity: int,
}

buffer_init :: proc(buffer: ^Bounded_Bytes, capacity: int) -> Buffer_Status {
    assert(buffer != nil)
    if capacity < 0 || capacity > CAPACITY_BYTES_MAX {
        return .Invalid_Capacity
    }
    buffer^ = Bounded_Bytes{capacity = capacity}
    return .Ok
}

buffer_valid :: proc(buffer: ^Bounded_Bytes) -> bool {
    assert(buffer != nil)
    return buffer.capacity >= 0 && buffer.capacity <= CAPACITY_BYTES_MAX &&
        buffer.length >= 0 && buffer.length <= buffer.capacity
}

buffer_append :: proc(buffer: ^Bounded_Bytes, input: []u8) -> Buffer_Status {
    assert(buffer != nil)
    if !buffer_valid(buffer) {
        return .Invalid_State
    }
    available := buffer.capacity - buffer.length
    if len(input) > available {
        return .Capacity_Exceeded
    }
    // Admission proves the index and new length fit the backing array.
    end := buffer.length + len(input)
    for value, index in input {
        buffer.storage[buffer.length + index] = value
    }
    buffer.length = end
    return .Ok
}

buffer_copy_out :: proc(
    buffer: ^Bounded_Bytes,
    destination: []u8,
) -> (written: int, status: Buffer_Status) {
    assert(buffer != nil)
    if !buffer_valid(buffer) {
        return 0, .Invalid_State
    }
    if len(destination) < buffer.length {
        return 0, .Destination_Too_Small
    }
    for index in 0..<buffer.length {
        destination[index] = buffer.storage[index]
    }
    return buffer.length, .Ok
}

buffer_clear :: proc(buffer: ^Bounded_Bytes) -> Buffer_Status {
    assert(buffer != nil)
    if !buffer_valid(buffer) {
        return .Invalid_State
    }
    buffer.length = 0
    return .Ok
}

@(test)
zero_and_invalid_capacity :: proc(t: ^testing.T) {
    buffer: Bounded_Bytes
    testing.expect(t, buffer_init(&buffer, -1) == .Invalid_Capacity)
    testing.expect(t, buffer_init(&buffer, CAPACITY_BYTES_MAX + 1) == .Invalid_Capacity)
    testing.expect(t, buffer_init(&buffer, 0) == .Ok)
    empty: []u8
    one := [1]u8{7}
    testing.expect(t, buffer_append(&buffer, empty) == .Ok)
    testing.expect(t, buffer_append(&buffer, one[:]) == .Capacity_Exceeded)
    testing.expect(t, buffer.length == 0)
}

@(test)
rejection_preserves_buffer :: proc(t: ^testing.T) {
    buffer: Bounded_Bytes
    testing.expect(t, buffer_init(&buffer, 4) == .Ok)
    initial := [2]u8{1, 2}
    excess := [3]u8{3, 4, 5}
    testing.expect(t, buffer_append(&buffer, initial[:]) == .Ok)
    before := buffer
    testing.expect(t, buffer_append(&buffer, excess[:]) == .Capacity_Exceeded)
    testing.expect(t, buffer.length == before.length)
    testing.expect(t, buffer.capacity == before.capacity)
    for index in 0..<CAPACITY_BYTES_MAX {
        testing.expect(t, buffer.storage[index] == before.storage[index])
    }
}

@(test)
exact_capacity_copy_and_reuse :: proc(t: ^testing.T) {
    buffer: Bounded_Bytes
    testing.expect(t, buffer_init(&buffer, 4) == .Ok)
    input := [4]u8{1, 2, 3, 4}
    testing.expect(t, buffer_append(&buffer, input[:]) == .Ok)
    input[0] = 99
    testing.expect(t, buffer.storage[0] == 1)
    short := [3]u8{9, 9, 9}
    written, status := buffer_copy_out(&buffer, short[:])
    testing.expect(t, status == .Destination_Too_Small && written == 0)
    testing.expect(t, short[0] == 9 && short[1] == 9 && short[2] == 9)
    output: [4]u8
    written, status = buffer_copy_out(&buffer, output[:])
    testing.expect(t, status == .Ok && written == 4)
    for value, index in output {
        testing.expect(t, value == u8(index + 1))
    }
    output[0] = 99
    testing.expect(t, buffer.storage[0] == 1)
    testing.expect(t, buffer_clear(&buffer) == .Ok)
    testing.expect(t, buffer.length == 0)
    testing.expect(t, buffer_append(&buffer, output[:1]) == .Ok)
}

@(test)
maximum_and_invalid_state :: proc(t: ^testing.T) {
    buffer: Bounded_Bytes
    testing.expect(t, buffer_init(&buffer, CAPACITY_BYTES_MAX) == .Ok)
    input: [CAPACITY_BYTES_MAX]u8
    testing.expect(t, buffer_append(&buffer, input[:]) == .Ok)
    one := [1]u8{1}
    testing.expect(t, buffer_append(&buffer, one[:]) == .Capacity_Exceeded)
    buffer.length = -1 // Deliberate invariant fault injection.
    testing.expect(t, buffer_append(&buffer, one[:]) == .Invalid_State)
}
```

</details>

The tests copy fixed arrays, so they exercise more stack storage than a single buffer. Do
not increase the example constant into megabytes without reviewing stack/object placement.
Successful reinitialization replaces the logical object; callers must not retain aliases
across it. `buffer_clear` does not wipe the previous bytes.

Validation commands for the isolated package:

```sh
odin version
odin test .
odin test . -o:speed
```

These are instructions, not a recorded passing run. Keep safety checks enabled and verify
flags against the exact pinned compiler. Add model-based/property tests and allocation/FFI
failure tests when adapting this pattern to a dynamic or asynchronous implementation.

