# Tiger Style GDScript — Reference Module

Detail for `TIGER_STYLE_GDSCRIPT.md`: the family reference module in
GDScript's idiom, with its headless runner. Open when writing a bounded,
contract-first pure function or its `verify()` case tables.

A total over at most **1,024 integers**, each non-negative, maximum total
**1,000,000**. The result is a dictionary with a fixed shape —
`{"ok": bool, "error": String, "value": int}` — because GDScript has no
tuple result convention; the shape is the contract and never varies by
path. Count is validated first, then elements in order, first error wins;
the overflow check precedes addition (`value > TOTAL_MAX - running`), so
no intermediate escapes the budget even though GDScript ints wrap silently
at 64 bits. Booleans are not ints in GDScript (`typeof(true)` is
`TYPE_BOOL`), and the `typeof` check makes that load-bearing rather than
lucky.

`verify()` runs 4 validation and 6 adversarial cases and returns a plain
`bool` computed with explicit comparisons — not `assert`, so the check
survives release export. A headless runner:

```gdscript
extends SceneTree


func _init() -> void:
	var script: GDScript = load("res://bounded_total.gd")
	var passed: bool = script.verify()
	print("verify: ", passed)
	quit(0 if passed else 1)
```

```gdscript
class_name BoundedTotal
extends RefCounted

## Bounded pure arithmetic over an array of non-negative integers.
##
## Contract: [method total] accepts an [Array] of at most
## [constant ITEM_COUNT_MAX] elements, each of type [code]int[/code]
## and >= 0, whose running total never exceeds [constant TOTAL_MAX].
## It returns a result dictionary of fixed shape:
## [code]{"ok": bool, "error": String, "value": int}[/code].
## On failure [code]ok[/code] is false, [code]error[/code] names the
## first violation met in element order, and [code]value[/code] is 0.
## The input array is never modified and no partial total is
## published: failure returns no sum.

const ITEM_COUNT_MAX: int = 1024
const TOTAL_MAX: int = 1000000


## Returns the bounded total of [param items] per the class contract.
static func total(items: Array) -> Dictionary:
	if items.size() > ITEM_COUNT_MAX:
		return {"ok": false, "error": "too_many_items", "value": 0}
	var running: int = 0
	for value in items:
		if typeof(value) != TYPE_INT or value < 0:
			return {"ok": false, "error": "invalid_item", "value": 0}
		if value > TOTAL_MAX - running:
			return {"ok": false, "error": "total_exceeded", "value": 0}
		running += value
	return {"ok": true, "error": "", "value": running}


## Runs the validation and adversarial case tables.
## Returns true only when every case matches its expectation.
static func verify() -> bool:
	var zeros: Array = []
	zeros.resize(ITEM_COUNT_MAX)
	zeros.fill(0)
	var zeros_over: Array = []
	zeros_over.resize(ITEM_COUNT_MAX + 1)
	zeros_over.fill(0)

	var ok_cases: Array = [
		[[], 0],
		[[1], 1],
		[[999999, 1], TOTAL_MAX],
		[zeros, 0],
	]
	for test_case in ok_cases:
		var result: Dictionary = total(test_case[0])
		if result["ok"] != true or result["value"] != test_case[1]:
			return false

	var error_cases: Array = [
		[[true], "invalid_item"],
		[[1.5], "invalid_item"],
		[[-1], "invalid_item"],
		[zeros_over, "too_many_items"],
		[[TOTAL_MAX + 1], "total_exceeded"],
		[[TOTAL_MAX, 1], "total_exceeded"],
	]
	for test_case in error_cases:
		var result: Dictionary = total(test_case[0])
		if result["ok"] != false or result["error"] != test_case[1]:
			return false

	return true
```

Checked headlessly inside a scratch project with
`godot --headless --check-only --script res://bounded_total.gd` and
executed via the `SceneTree` runner above. Run instructions and actual
validation results are recorded with this collection's validation notes.
This is a deliberately small reference for arithmetic/contracts, not a
claim to implement the scene, file, or threading policies described in
the main guide.
