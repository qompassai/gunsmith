# Tiger Style Visualforce — State, Performance, and Limits in Full

Detail for `TIGER_STYLE_VISUALFORCE.md` §5, §15, §16, and §38. Open when sizing a page's view-state budget, choosing postback vs remoting vs read-only mode, or checking a platform ceiling. Ceilings are Salesforce's published values as reviewed 2026-10-14 (source [V2] in `reference-and-surfaces.md` §41); confirm against the documentation matching your org's release.

## 5. Bound Everything

A count bound alone is not a complete resource budget. Visualforce hands
you hard platform ceilings; the page's own budgets sit under them with
room to spare. Verified platform values (Limits Quick Reference, [V2]):

| Resource | Platform ceiling | This guide's budget posture |
| --- | --- | --- |
| View state per page | 170 KB | Design to a written per-page budget (§38); investigate at half of it. |
| Page response size | under 15 MB | Pages are HTML: a response approaching megabytes is a design error. |
| Rows retrieved per request | 50,000 (1,000,000 in read-only mode) | Never the plan; page at UI scale (tens of rows), query per the SOQL guide. |
| Iterated items per component | 1,000 (10,000 read-only) | Render one page of results; paginate the rest. |
| JavaScript remoting request | 4 MB | Send ids and parameters, not record graphs. |
| JavaScript remoting response | 15 MB | Return the fields the UI renders; a multi-MB response is a bug. |
| Remoting timeout | 30,000 ms default, 120,000 ms maximum | Set explicitly per call (§21); never rely on the default silently. |
| File uploaded through a page | 10 MB | Validate size and type in the controller before processing (§19). |
| Header size | 8,192 bytes | Do not stash state in cookies or custom headers. |
| Records in a StandardSetController | 10,000 | Prefer it for list pages over hand-rolled pagination state. |

Two more ceilings from the same source [V2], for the lanes that need
them: a rendered PDF totals at most 60 MB with its images at most
30 MB (pre-render HTML under the 15 MB response ceiling, §32), and a
Visualforce email template is capped at 1 MB (§26).

These values are the platform's, not universal defaults to design against
blindly: a page whose view state budget is "under 170 KB" has no budget.
Derive the actual number from the page's data (§38 shows the arithmetic),
write it in the page's header comment, and treat crossing half of it as a
review finding.

Retries and polling are bounded work too: an `apex:actionPoller` or a
remoting retry loop names its interval, its maximum duration, and its stop
condition (§21). Nothing on a page retries forever.

---

## 15. Memory and Allocation

The page's memory story has two ledgers: the Apex heap the controller
spends (Apex guide) and the serialized state the page itself creates.
This guide owns the second. Every non-transient property is serialized,
encrypted, transmitted, stored in the DOM as a hidden field, and posted
back - its cost is paid at least four times per interaction. Wide records
(full sObjects with every field), result lists kept "for the next step",
and wrapper objects carrying whole records instead of ids are the usual
ways a page allocates itself into the 170 KB ceiling.

Component trees allocate too: each component instance contributes state
and render work. Prefer one iteration component over a hand-unrolled
repetition of components, prefer `apex:repeat` over generating markup in
the controller (controller-built HTML strings are also an §18 problem),
and inspect real pages with the platform's view state tooling (the
development mode footer / View State tab) during development - the budget
in §38 is a design estimate, the footer is the measurement.

---

## 16. Performance

Measure in the org, with representative data volumes and the real profile
of the slowest legitimate user. The page-side levers, in the order they
usually matter:

1. **View state size.** The dominant, self-inflicted cost. §11's
   discipline - transient derived data, durable keys not data, one form -
   is the performance section as much as the correctness one. A page near
   the ceiling is slow *and* fragile.
2. **Postback scope.** Use `reRender` to repaint only the region that
   changed and `apex:actionRegion` to process only the inputs that matter;
   a full-page postback for a one-field update is unbounded work by
   default.
3. **Postback versus remoting.** JavaScript Remoting calls carry no view
   state and return only the data asked for; for read interactions and
   small updates inside a stateful page they are the cheaper lane (§21
   owns their discipline). Full postbacks remain the right lane for
   record mutations that want form binding, field errors, and the CSRF
   token (§18).
4. **Lazy assembly.** Render the page shell first and load heavy sections
   into regions via remoting/actionFunction after first paint, where the
   interaction tolerates it. A page that blocks its first render on its
   slowest query has chosen its user's experience deliberately - make
   sure it chose well.
5. **Read-only mode.** A page that only reads can opt into the platform's
   read-only mode, which raises the per-request query-row ceiling to
   1,000,000 and the iteration ceiling to 10,000 (§5). The contract is
   strict - no DML, no state mutation - and the ceilings are headroom for
   legitimately large reads, not a license to render 10,000 rows at a
   human. Confirm the enablement steps for your API version in the
   Visualforce Developer Guide's read-only mode topic; treat the mode as
   a reviewed per-page decision, recorded with the page.
6. **Static resource caching.** Scripts, styles, and images served as
   static resources are cached and CDN-delivered (§19); the same bytes
   inlined into the page are re-sent on every response and inflate every
   measurement above.

What not to do: optimize render order and attribute trivia while the view
state is 150 KB. Fix the budget first; the rest is rounding.

---

## 38. Mathematics and Resource Models

The view state budget is arithmetic, done before the page is built
(§5, §15). Model the serialized state as:

$$
S_{view} \;\approx\; \sum_{p \in P} size(p) \;+\; S_{components},
\qquad S_{view} \;\le\; B_{page} \;\ll\; 170\ \text{KB}
$$

where $P$ is the set of non-transient controller properties, $size(p)$ is
a property's serialized size (for a collection, $count \times$
per-item serialized size - full sObjects are the expensive common case),
$S_{components}$ is the component tree's own state, and $B_{page}$ is
the budget the page declares in its header (§24). The design rules of
§11 are this inequality being managed: moving a property to `transient`
removes its term; keeping keys instead of records shrinks a term from
$count \times size(record)$ to $count \times size(id)$.

For a rendered collection, the binding constraint pair is:

$$
rows_{rendered} \le min(page\_size,\ 1000), \qquad
rows_{queried} \le rows_{rendered} + lookahead
$$

- query for the page being shown (plus at most a deliberate one-page
lookahead to answer "is there a next page"), never for the whole result
set. A page whose $rows_{queried}$ is 50,000 (§5) to display 25 has its
model exactly backwards.

These models cover the categories named in them; heap, CPU, and query
budgets are modeled in the Apex and SOQL guides.

