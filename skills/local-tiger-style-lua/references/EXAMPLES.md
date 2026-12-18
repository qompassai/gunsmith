# Tiger Style Lua — Worked Examples

Worked code for the rules in `TIGER_STYLE_LUA.md`. Open this when writing or
reviewing a concrete module and an example shape would help; the rules
themselves live in the main guide, which wins on any disagreement.

`vim.system(...):wait()` can return `nil` (proven 2026-11-24, NVIM
v0.13.0-dev); the shell example below nil-guards its result before indexing
`.code`/`.stdout`/`.stderr`.

## Runtime probe

```lua
local M = {}

M.runtime = {
    lua_version = _VERSION,
    has_jit = type(jit) == "table",
    has_neovim = type(vim) == "table",
}

return M
```

## Module skeleton and API aliases

```lua
-- /project/lua/tiger/example.lua
local api = vim.api
local fs = vim.fs

local M = {}

local ITEM_COUNT_MAX = 4096

---@class TigerOptions
---@field root string
---@field item_count_max integer?

local function validate_options(options)
    assert(type(options) == "table")
    assert(type(options.root) == "string")
end

local function collect_items(options)
    -- Leaf implementation.
end

function M.run(options)
    validate_options(options)

    return collect_items(options)
end

return M
```

### Avoid import clutter

Alias frequently used APIs only when it improves clarity:

```lua
local api = vim.api
local fn = vim.fn
local fs = vim.fs
local uv = vim.uv
```

Do not alias everything merely to save characters.

---

## Assertions: copy_slice, split asserts, external input

```lua
local function copy_slice(values, first_index, item_count)
    assert(type(values) == "table")
    assert(type(first_index) == "number")
    assert(type(item_count) == "number")
    assert(first_index % 1 == 0)
    assert(item_count % 1 == 0)
    assert(first_index >= 1)
    assert(item_count >= 0)

    local final_index = first_index + item_count - 1

    if item_count > 0 then
        assert(final_index <= #values)
    end

    local result = {}

    for offset = 0, item_count - 1 do
        result[#result + 1] = values[first_index + offset]
    end

    assert(#result == item_count)

    return result
end
```

### Split compound assertions

Prefer:

```lua
assert(index >= 1)
assert(index <= count)
```

over:

```lua
assert(index >= 1 and index <= count)
```

The first form identifies the violated invariant more precisely.

### Do not misuse assertions for external input

Bad:

```lua
assert(user_path ~= "")
```

Better:

```lua
if type(user_path) ~= "string" then
    return nil, "path must be a string"
end

if user_path == "" then
    return nil, "path must not be empty"
end
```

---

## Bounded retry and explicit infinite loop

```lua
local RETRY_COUNT_MAX = 4

local function run_with_retry(operation)
    assert(type(operation) == "function")

    for attempt = 1, RETRY_COUNT_MAX do
        local ok, result = operation(attempt)

        if ok then
            return result, nil
        end

        if attempt == RETRY_COUNT_MAX then
            return nil, "retry budget exhausted"
        end
    end

    error("unreachable")
end
```

### Explicit infinite loops

If a process genuinely runs forever, the lifecycle still needs a bound or an
external termination invariant.

```lua
while service.running do
    assert(service.generation == generation)

    service_step(service)
end
```

Do not write an unexplained:

```lua
while true do
end
```

---

## Control-flow dispatch

```lua
local function process_input(config, input)
    validate_config(config)
    validate_input(input)

    if input.kind == "file" then
        return process_file(config, input)
    end

    if input.kind == "buffer" then
        return process_buffer(config, input)
    end

    return nil, "unsupported input kind"
end
```

### Do not use boolean operators as statement syntax

Avoid:

```lua
ready and start()
```

Prefer:

```lua
if ready then
    start()
end
```

---

## Error handling

### Simple leaf convention

```lua
return value, nil
```

or:

```lua
return nil, "descriptive error"
```

### Never silently discard `pcall`

Bad:

```lua
pcall(do_work)
```

Better:

```lua
local ok, result = pcall(do_work)

if not ok then
    return nil, "do_work failed: " .. tostring(result)
end

return result, nil
```

### Preserve context

A good error describes the failed operation, not merely the low-level symptom.

```lua
local file, open_error = io.open(path, "rb")

if file == nil then
    return nil, "failed to open configuration: " .. tostring(open_error)
end
```

---

## Nil/false defaults

`nil` and `false` are both falsey, which makes this dangerous when `false`
is a valid setting:

```lua
local enabled = options.enabled or true
```

Use:

```lua
local enabled

if options.enabled == nil then
    enabled = true
else
    enabled = options.enabled
end
```

## Integer check and units

```lua
local function is_integer(value)
    if type(value) ~= "number" then
        return false
    end

    if value ~= value then
        return false
    end

    if value == math.huge or value == -math.huge then
        return false
    end

    return value % 1 == 0
end
```

### Name units last

Prefer:

```text
timeout_ms
timeout_ms_max
payload_size_bytes
cache_size_bytes_max
```

over ambiguous names such as:

```text
timeout
size
max
len
```

---

## Table constructor and deterministic keys

```lua
local function new_queue(capacity)
    assert(type(capacity) == "number")
    assert(capacity % 1 == 0)
    assert(capacity > 0)

    return {
        capacity = capacity,
        count = 0,
        first_index = 1,
        values = {},
    }
end
```

### Deterministic map traversal

```lua
local function sorted_keys(values)
    local keys = {}

    for key in pairs(values) do
        keys[#keys + 1] = key
    end

    table.sort(keys)

    return keys
end
```

---

## Named option tables

Risky:

```lua
copy_range(source, target, 10, 20, true, false)
```

Better:

```lua
copy_range({
    source = source,
    target = target,
    first_index = 10,
    item_count = 20,
    overwrite = true,
    preserve_metadata = false,
})
```

---

## Scope

```lua
for index = 1, #items do
    local item = items[index]
    assert(item ~= nil)

    local normalized = normalize_item(item)
    emit(normalized)
end
```

---

## Resource lifetime and idempotent teardown

```lua
local file, open_error = io.open(path, "rb")

if file == nil then
    return nil, open_error
end

local data, read_error = file:read("*a")
file:close()

if data == nil then
    return nil, read_error
end

return data, nil
```

### Prefer idempotent teardown

```lua
local function close_handle(state)
    if state.handle == nil then
        return
    end

    if not state.handle:is_closing() then
        state.handle:close()
    end

    state.handle = nil
end
```

---

## Large string generation

```lua
local fragments = {}

for index = 1, #items do
    fragments[index] = render_item(items[index])
end

local output = table.concat(fragments, "\n")
```

---

## Deterministic map traversal

```lua
local function stable_pairs(values)
    local keys = sorted_keys(values)
    local index = 0

    return function()
        index = index + 1

        local key = keys[index]

        if key == nil then
            return nil
        end

        return key, values[key]
    end
end
```

---

## Shell safety

Bad:

```lua
os.execute("git status -- " .. user_path)
```

Good in Neovim:

```lua
local result = vim.system({
    "git",
    "status",
    "--porcelain=v1",
    "--",
    user_path,
}, {
    text = true,
}):wait()

if result == nil then
    return nil, "git status did not complete"
end

if result.code ~= 0 then
    return nil, result.stderr
end

return result.stdout, nil
```

## Path validation

```lua
local function validate_path(path)
    if type(path) ~= "string" then
        return nil, "path must be a string"
    end

    if path == "" then
        return nil, "path must not be empty"
    end

    if path:find("%z") ~= nil then
        return nil, "path contains NUL"
    end

    return true, nil
end
```

## Direct process execution

```lua
vim.system({
    "clang-tidy",
    "--quiet",
    "--",
    filename,
}, {
    cwd = root,
    text = true,
})
```

## Generation tokens for async work

```lua
local generation = 0

local function refresh()
    generation = generation + 1

    local request_generation = generation

    start_async(function(result)
        if request_generation ~= generation then
            return
        end

        apply_result(result)
    end)
end
```

## stylua configuration

```toml
column_width = 100
indent_type = "Spaces"
indent_width = 4
line_endings = "Unix"
quote_style = "AutoPreferSingle"
call_parentheses = "Always"
```

## Comments and LuaCATS

Bad:

```lua
-- Increment count.
count = count + 1
```

Better:

```lua
-- Increment only after insertion succeeds so count remains a committed-item count.
count = count + 1
```

### LuaCATS

Use structured annotations where supported:

```lua
---@class TigerConfig
---@field root string
---@field timeout_ms integer
---@field notify boolean

---@param config TigerConfig
---@return boolean? ok
---@return string? error
local function validate_config(config)
    -- ...
end
```

---

## Neovim autocmd group

```lua
local group = vim.api.nvim_create_augroup("TigerLua", {
    clear = true,
})

vim.api.nvim_create_autocmd("BufWritePost", {
    group = group,
    pattern = "*.lua",
    callback = function(event)
        assert(type(event) == "table")
        assert(type(event.buf) == "number")

        if not vim.api.nvim_buf_is_valid(event.buf) then
            return
        end

        validate_buffer(event.buf)
    end,
})
```

## Arch Linux gate commands

```bash
lua-language-server --check .
stylua --check .
luacheck .
lua tests/run.lua
```

## Capacity-boundary test

```lua
local function test_capacity_boundary()
    local queue = new_queue(2)

    assert(queue_push(queue, "a"))
    assert(queue_push(queue, "b"))

    local ok, push_error = queue_push(queue, "c")

    assert(ok == nil)
    assert(push_error == "queue capacity exhausted")
    assert(queue.count == 2)
end
```

---

## Anti-patterns

```lua
-- Hidden global mutation.
state = state or {}

-- Shell injection surface.
os.execute("tool " .. user_input)

-- Swallowed failure.
pcall(do_work)

-- Unbounded retry.
while true do
    if try_again() then
        break
    end
end

-- False is accidentally replaced by true.
local enabled = options.enabled or true

-- Sparse-table length assumption.
local count = #possibly_sparse

-- Untrusted code execution.
local chunk = load(user_text)
chunk()
```

---

## Reference module

```lua
local M = {}

local ITEM_COUNT_MAX = 1024

local function validate_items(items)
    if type(items) ~= "table" then
        return nil, "items must be a table"
    end

    if #items > ITEM_COUNT_MAX then
        return nil, "item limit exceeded"
    end

    return true, nil
end

local function transform_items(items)
    assert(type(items) == "table")
    assert(#items <= ITEM_COUNT_MAX)

    local transformed = {}

    for index = 1, #items do
        local item = items[index]

        assert(type(item) == "string")

        transformed[index] = string.upper(item)
    end

    assert(#transformed == #items)

    return transformed
end

function M.run(items)
    local valid, validation_error = validate_items(items)

    if not valid then
        return nil, validation_error
    end

    return transform_items(items), nil
end

return M
```
