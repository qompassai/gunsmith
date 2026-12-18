---
name: local-public-apis-leads
description: "Amendment to the custom_connector_setup skill: when sourcing a service to connect, query the marcelscruz/public-apis index live (db/resources.json) as a lead source via scripts/public_apis_leads.py. Results are UNVERIFIED leads only — the index validates format and link reachability, and records no licence, pricing, rate limits, or terms; verify all of those from the provider's own pages before building anything. The index is never ingested or vendored."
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-public-apis-leads/SKILL.md (~1025 est. tokens)
- scripts/__pycache__/public_apis_leads.cpython-312.pyc — 5755 bytes
- scripts/public_apis_leads.py — 3904 bytes
- skill.yaml — 770 bytes
