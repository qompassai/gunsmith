---
name: local-public-apis-leads
description: "Amendment to the custom_connector_setup skill: when sourcing a service to connect, query the marcelscruz/public-apis index live (db/resources.json) as a lead source via scripts/public_apis_leads.py. Results are UNVERIFIED leads only — the index validates format and link reachability, and records no licence, pricing, rate limits, or terms; verify all of those from the provider's own pages before building anything. The index is never ingested or vendored."
metadata:
  content_label: sfw
---

# Public-APIs lead source — amendment to Custom Connectors and MCPs

This amends the `custom_connector_setup` skill. It adds one step to that
skill's **"Look for an existing route"** section; everything else in the base
skill stands unchanged.

## The step: query the public-apis index for leads

When the task starts from a capability ("is there a service for X?") rather
than a named provider, and `muse.connector_search` plus the hub check have
not already answered it, query the **marcelscruz/public-apis** index live
before falling back to open web search:

```bash
python3 ~/workspace/custom-skills/local-public-apis-leads/scripts/public_apis_leads.py --query "<keyword>"
python3 ~/workspace/custom-skills/local-public-apis-leads/scripts/public_apis_leads.py --category "<Category>"
python3 ~/workspace/custom-skills/local-public-apis-leads/scripts/public_apis_leads.py --list-categories
```

The helper fetches `db/resources.json` from the repo's `main` branch fresh on
every run and filters in memory (52 categories, six fields per entry: name,
description, Auth, CORS, category, link). The same index is browsable by hand
at publicapis.dev. Note on provenance: marcelscruz/public-apis is **not** a
fork of the `public-apis/public-apis` org repo — it is a separate project
(spun out of the maintainer's Dev Resources list in 2022) that functions as
the community successor; do not call it a fork in any record.

## The caveat — a lead is not evidence (load-bearing)

**Every result is an UNVERIFIED lead, and the helper stamps it as such.**
The index's own validation checks entry *format* and *link reachability*
only. Its six fields carry **no licence, no pricing, no rate limits, and no
terms**, and its Auth/CORS values are maintainer claims that rot between
link checks — a reachable homepage is not a working API.

Therefore a lead shortens nothing in the base skill's verification:

- Licence, pricing, rate limits, and terms are established **from the
  provider's own pages**, never from the index entry.
- The connection is verified the base skill's way — official API reference
  and auth guide read firsthand, credential through the secure flow, first
  real call as the proof — before any work is promised on it.
- A paid-only service found here still fails the self-sufficiency doctrine
  as a load-bearing route; the index is a discovery aid, not a capability.

## Never ingest the index

Do not copy, vendor, snapshot, or sync `resources.json` (or the README
tables) into estate files, connector docs, or records. An ingested copy goes
stale on arrival and imports unverified claims into records that must carry
evidence. Query it live at use time, or not at all. A lead that earns a real
investigation is recorded as the provider's own verified facts in that
provider's connector doc — the index entry itself is not cited as evidence
for anything except "this service exists and claims this homepage."

## Worked example

Sourcing question: *is there a public API for currency exchange rates?*

```bash
python3 ~/workspace/custom-skills/local-public-apis-leads/scripts/public_apis_leads.py --query "exchange rate" --limit 5
```

The output opens with the UNVERIFIED-leads caveat, then one block per lead —
name, category, claimed auth, description, and the source URL — each block
tagged `[UNVERIFIED]`. The next step for any lead worth pursuing is the base
skill's normal route: read that provider's own docs and terms, then connect
and verify. (A worked proof run with real output is in
`~/workspace/public-apis-step-20261206/RECORD.md`.)
