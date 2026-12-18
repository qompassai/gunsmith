# Undefined, Negation as Failure, and Testing With `with`

Detail for `TIGER_STYLE_REGO.md` §§7, 14. Open when a rule's behaviour on
missing fields is in question, when reviewing a `not`, or when writing tests.

## The canonical bug

Goal: deny unpinned images. The naive rule:

```rego
# WRONG: a missing image_tag makes the comparison undefined, the rule
# body never succeeds, and the request is not denied by this rule.
deny contains "image_tag must be pinned" if {
	input.image_tag == "latest"
}
```

That rule is fine as far as it goes — the failure is the policy around
it: if `allow` merely requires the request to pass some other checks,
an input with NO `image_tag` at all is denied by nothing. Negation
compounds it:

```rego
# ALSO WRONG as a safety argument: `not` succeeds when the inner rule
# is undefined, and the inner rule is undefined exactly when the input
# is too malformed to evaluate — the worst case gets the pass.
allow if {
	not blocked
}
```

The disciplined shape, used by the reference module
(`reference-module-and-layout.md`):

1. A shape rule denies malformed input by class: missing or non-string
   `image_tag` is itself a denial.
2. Decision rules then compare values that the shape rules have made
   total: if evaluation reaches them, the fields exist and are typed.
3. `not` appears only over rules whose inputs are total after step 1,
   or over helper propositions that are defined for every input in the
   contract.

`not x` means "x cannot be proved from what is here", not "x is false".

## Testing with `with`: mocking input and data

The `with` keyword replaces `input` or `data` (or a `data` subtree) for
one expression's evaluation:

```rego
test_allow_pinned if {
	allow with input as {"service": "api", "replicas": 3, "image_tag": "1.4.2"}
}
```

Discipline is in the main guide §14: pin the whole world, mock the
smallest world exercising the case (one service entry, not the production
allowlist), never use `with` in production, and assert the decision or
exact deny set.
