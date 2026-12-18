# Gate record — <change name> (<date>)

One record per gated change. File it in the task's report
directory before the ship decision is taken; the re-measure block
is completed within a day of shipping.

## Change

- **What changes:** <one sentence>
- **Ship owner:** <who accepts the rates — Owner / gating agent>
- **Failure classes:**
  1. <class> — <how the change is wrong on live data, in one line>
  2. …

## Assumptions

| Assumption | Status | Evidence |
|---|---|---|
| <assumption> | evidenced / unverified | <artifact path, or — > |

A material assumption still unverified after measurement routes
the change to REVIEW (D-713); it does not ship on it.

## Case set

- **Size:** <N cases, 10–20 from the live surface>
- **Provenance:** <where the cases came from — log, store, or
  surface, with paths> · **Drawn:** <date> · **Sampling:** <how
  cases were picked — every event in a window, a stated sample,
  all registered lines, …>
- **Fixtures:** <count and why each was needed, or "none">
- **Frozen set:** <the case list itself, or the artifact that
  enumerates it — this exact set is re-measured in step 7>

## Measurement (dry / shadow mode)

- **Mode:** <how the change ran without acting on the live
  system — replay, dry-run flag, read-only probe>
- **Run artifact:** <path to the measurement output>
- **Production writes during measurement:** none (state any
  exception plainly — an exception voids the gate)

| Failure class | Before (old logic) | After (new logic) |
|---|---|---|
| <class 1> | <n/N = rate, or n/a> | <n/N = rate> |
| <class 2> | … | … |

Counts and rates per class; never one blended number. A class
that could not be measured is written REVIEW, never 0.

## Ship decision

- **Accepted rates:** <the rate table entries the ship owner
  accepts, restated>
- **Accepted by:** <name> · **Date:** <date>
- **Decision:** ship / hold / REVIEW — <one line of reasoning
  tied to the rates>

## Re-measure (within 24 h of shipping)

- **Shipped:** <date/time> · **Re-measured:** <date/time>
- **Case set:** the frozen set above, unchanged
- **Run artifact:** <path>

| Failure class | Accepted rate | Observed rate | Drift verdict |
|---|---|---|---|
| <class 1> | <rate> | <rate> | within / beyond |

Drift beyond an accepted rate re-opens the change: report it in
the ship thread immediately and treat the change as unshipped
until the drift is explained or the change is reverted.
