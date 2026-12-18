# Tiger Style MDX — Reference Module and Repository Layout

Detail for `TIGER_STYLE_MDX.md` §§34–35. Open when writing a new document or site and a complete worked example or layout is wanted.

## 34. Reference Module

A complete documentation page for the estate's service conventions,
written to this guide: frontmatter against a declared schema
(`title` and `description` required; `updated` optional and
meaningfully absent on undated pages — §8), one ESM block (imports,
then exported bounded data), a closed component inventory (`Callout`,
`QueueTable`, both §33-contracted by their library), expressions that
only count and look up (§12), and interleaving per §31. The site
pipeline assumed is MDX 3 with remark-frontmatter and remark-gfm
declared (§32) — stated because the table below is GFM's, not core
MDX's.

```mdx
---
title: Bounded queues
description: How Qompass services size their work queues, and what happens at the cap.
updated: 2026-10-17
---

import { Callout } from "../components/Callout.jsx";
import { QueueTable } from "../components/QueueTable.jsx";

export const queues = [
  { capacityItems: 64, name: "ingest", onFull: "reject" },
  { capacityItems: 8, name: "render", onFull: "reject" },
];

Every service owns a fixed set of work queues. The estate runs
{queues.length} bounded queues, and the rule that makes them
bounded is simple: a queue has a capacity in items, stated at
construction, and a behaviour at the cap that the producer can
observe.

<Callout type="note">

A queue that grows without limit is not a queue; it is a memory
allocation with a roadmap. Producers size for the rejection they
can observe, never for the growth they cannot.

</Callout>

## The inventory

<QueueTable rows={queues} />

| Property   | Contract                                                              |
| ---------- | --------------------------------------------------------------------- |
| Capacity   | Stated in items at construction; never resized at runtime.            |
| At the cap | The stated `onFull` behaviour; rejection is observable, never silent. |
| Ownership  | The consuming service owns the queue and its bound.                   |

## Adding a queue

A new queue joins the exported inventory above with a capacity the
owning service can defend; `QueueTable` renders that data and the count
in the first paragraph is computed from it, not typed (§9).
```

Notes on the module:

- **Schema first** (§4, §32): `title` and `description` are the
  schema's required keys; `updated` carries the site's stated
  absence behaviour (§8). The YAML block parses standalone —
  validation recipe step 1 (§27).
- **ESM is extractable** (§3, §27): imports and the exported
  inventory are plain ESM with no JSX, so `node --check` verifies
  the block as a module (recipe step 2). JSX lives in the body,
  where the compiler owns it.
- **The count is computed** (§9): `{queues.length}` renders the
  inventory's length; the prose cannot drift from the data because
  it is the data.
- **Bounds are in the data** (§5): `capacityItems` names its unit;
  `QueueTable`'s contract caps `rows` (its library documentation
  carries the number, §33), and this inventory is two rows of a
  stated small set.
- **Interleaving** (§31): the `Callout`'s markdown children sit
  blank-line separated between the tags; the table that follows is
  GFM under the declared plugin manifest (§32) and stays three
  columns wide (§10).

## 35. Suggested Repository Layout

```text
content/
  guides/
    bounded-queues.mdx
  reference/
components/
  Callout.jsx
  QueueTable.jsx
lib/
  frontmatter-schema.js   # the corpus's schema (section 32)
site/
  plugins.js              # the declared plugin chain (section 25)
```

The schema and the plugin chain each exist exactly once (§25, §32);
documents reference them by being compiled under them, not by
restating them.
