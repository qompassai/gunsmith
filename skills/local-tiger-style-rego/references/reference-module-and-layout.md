# Reference Module and Repository Layout

Detail for `TIGER_STYLE_REGO.md`. Open when starting a policy from the
worked example or laying out a policy repository.

## Reference module

The reference is one small policy pair: a deployment gate with an
explicit default, one shape rule set, single-reason deny rules, a named
bound, and its test file. Malformed input denies by shape, time and
network never appear, messages name their class without embedding input
values, and every test pins its world with `with`.

Contract summary: input is one deployment request object — `service`
(string, non-empty), `replicas` (integer count), `image_tag` (string,
pinned, never `"latest"`). A request is allowed exactly when the deny
set is empty. At most **10** replicas per request (`max_replicas`).

`deploy.rego`:

```rego
package qompass.deploy

# Deployment gate for Qompass services.
#
# Contract: input is one deployment request object with service
# (non-empty string), replicas (count), and image_tag (pinned string).
# data is not read. The decision is `allow`; `deny` carries one
# message per violated rule. Malformed input denies by shape.
# Evaluation is proportional to the input document; the caller caps
# input at 256 KiB and 4,096 items (guide §5).

# Maximum replicas a single request may ask for.
max_replicas := 10

default allow := false

allow if {
	count(deny) == 0
}

# The request itself must be shaped like a request; every later rule
# may assume these fields exist with these types (guide §7).
deny contains "request is missing a service name" if {
	not input.service
}

deny contains "request is missing an image tag" if {
	not input.image_tag
}

deny contains "replicas exceeds the per-request maximum" if {
	input.replicas > max_replicas
}

deny contains "image tag must be pinned, not \"latest\"" if {
	input.image_tag == "latest"
}

deny contains "service name must not be empty" if {
	input.service == ""
}
```

The undefined lesson applies to the replicas rule above: a missing
`replicas` field makes `input.replicas > max_replicas` undefined, which
is safe here only because a missing count cannot be *over* the maximum,
and the caller's contract requires the field. The shape rule set is
deliberately minimal: it denies the two absences that would otherwise
change a decision's meaning (an unnamed service, an untagged image) —
shape rules guard meaning, not every conceivable malformation; the rest
are the caller's schema problem, stated in the contract above.

`deploy_test.rego`:

```rego
package qompass.deploy

test_allow_pinned_request if {
	allow with input as {"service": "api", "replicas": 3, "image_tag": "1.4.2"}
}

test_deny_latest_tag if {
	deny == {"image tag must be pinned, not \"latest\""} with input as {"service": "api", "replicas": 3, "image_tag": "latest"}
}

test_deny_too_many_replicas if {
	deny == {"replicas exceeds the per-request maximum"} with input as {"service": "api", "replicas": 11, "image_tag": "1.4.2"}
}

test_allow_at_max_replicas if {
	allow with input as {"service": "api", "replicas": 10, "image_tag": "1.4.2"}
}

test_deny_missing_tag if {
	deny == {"request is missing an image tag"} with input as {"service": "api", "replicas": 3}
}

test_deny_missing_service if {
	deny == {"request is missing a service name"} with input as {"replicas": 3, "image_tag": "1.4.2"}
}

test_deny_empty_service if {
	deny == {"service name must not be empty"} with input as {"service": "", "replicas": 1, "image_tag": "1.4.2"}
}
```

Validation: `opa check` compiles both files, `opa fmt` reports no diff
on either, and `opa test` runs the seven cases green (five deny shapes,
two allows — about half validation, half adversarial).

This is a deliberately small reference for contracts and failure
shapes, not a claim to exercise bundles, schemas, or optimisation; the
toolchain detail file states how those are adopted.

## Suggested repository layout

A minimal policy repository keeps the policies by owning domain, their
tests beside them, fixtures synthetic and small, and the build recipe
boring:

```text
policy/
  qompass/
    deploy/
      deploy.rego
      deploy_test.rego
  testdata/            # synthetic input documents for opa eval, reviewed
Makefile               # check / fmt-check / test / bundle gates, in that order
.regal/config.yaml     # present only where Regal runs; absence is stated
```

The bundle build and its digest/signature live with the release
tooling, not in the policy tree.
