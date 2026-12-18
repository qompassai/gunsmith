---
name: local-firebase-firestore
description: >-
  Sets up, manages, queries, and configures Cloud Firestore databases (Standard/Enterprise edition), including data modeling, security rules, indexes, and SDK integrations (Web, Admin, Python, iOS, Android, Flutter). Use when adding or migrating app databases, creating/listing Firestore databases, defining data models/indexes, writing SDK queries, or integrating Firestore SDKs. For authoring or modifying Firestore Security Rules (firestore.rules), delegate to the firestore-rules-author subagent if subagent delegation is available, or use firestore-rules-creation otherwise. Don't use for Data Connect, BigQuery, or standalone Hosting, Auth, Storage/GCS, Crashlytics, or Functions tasks.
compatibility: This skill is best used with the Firebase CLI, but does not require it. Firebase CLI can be accessed through `npx -y firebase-tools@latest`.
content_label: sfw
metadata:
  author: Google LLC
  category: Databases
---


> **Estate note — provenance (not upstream content).** Reference skill vendored
> verbatim from Google's firebase/agent-skills repo (commit
> 99954a30898bb5ddc8152ee10e124dc3b4106bf7), Apache-2.0 (see LICENSE in this
> directory), vendored 2026-11-29 under the Owner's explicit approval.
> Everything below this note is upstream Google content, not estate rulings.
> Estate posture overrides upstream guidance where they conflict: Firebase
> work here is **Spark-plan-only** (no Blaze), and deploys, CLI logins,
> project creation, and other external/account actions are **Owner-gated** —
> prepare and verify locally; the Owner executes. Specific conflict: the
> IMPORTANT block below instructs deploying `firestore.rules` via the CLI —
> deploys are Owner-gated here; verify rules locally (emulator / dry-run) and
> hand the deploy to the Owner.
>
> **Estate caution — edition choice is unvetted (update lane U-SF,
> 2026-12-01; A-SF §2).** Upstream §1B below defaults a new database to
> **Enterprise edition** (`--edition="enterprise"`). That default is NOT
> estate doctrine: no estate run has ever created or chosen a Firestore
> database through this workflow, and nothing in the estate record has
> vetted Enterprise edition against this estate's Spark-plan-only
> posture. The one estate database in service (Canon-Lock) came with the
> scaffold cell — the scaffold/Spark shape — not from this default. Do
> not assume a default edition: stop and surface the edition choice as
> an Owner question before any database creation.
>
> **Estate note — dead delegation target (U-SF, 2026-12-01; A-SF §4).**
> The `firestore-rules-author` subagent named in the description and the
> IMPORTANT block below does not exist in this estate. For rules
> authoring, follow the `firestore-rules-creation` skill directly (its
> estate note carries the full disposition).

# Cloud Firestore Database and Operations

> [!IMPORTANT] **Security Rules Authoring (`firestore.rules`)** Whenever setting
> up a Firestore-backed app or creating/modifying `firestore.rules`, configure
> `"firestore": { "rules": "firestore.rules" }` in `firebase.json` and deploy
> `firestore.rules`
> (`npx -y firebase-tools@latest deploy --only firestore:rules`), even if server
> routes use the Admin SDK:
>
> - **If subagent delegation AND the `firestore-rules-author` subagent are
>   available**: delegate authoring `firestore.rules` to the
>   `firestore-rules-author` subagent rather than writing `firestore.rules`
>   directly in the main agent.
> - **If subagent delegation is unavailable** (e.g., subagents not enabled in
>   the IDE) **OR `firestore-rules-author` is not installed**: read and follow
>   the `firestore-rules-creation` skill to write `firestore.rules` directly.

Before setting up dependencies, writing data models, or configuring security
rules, you MUST always identify the Firestore instance edition.

## 1. Instance Selection and Edition Detection

Run the following command to list current Firestore databases:

```bash
npx -y firebase-tools@latest firestore:databases:list
```

### A. Instance Found

1. For each database found, inspect its edition and details:

   ```bash
   npx -y firebase-tools@latest firestore:databases:get <database-id>
   ```

1. Ask the user which database instance they wish to target or if they would
   prefer to create a new instance.

1. Once the target instance is established:

   - If the **`edition`** is `STANDARD`, follow the guides under
     `references/standard/`.
   - If the **`edition`** is `ENTERPRISE` or native mode, follow the guides
     under `references/enterprise/`.

### B. No Instance Found (or New Requested)

If no databases exist or the user requests a new one, default to provisioning an
**Enterprise** edition database and ask the user what location to use. Run
`npx -y firebase-tools@latest firestore:locations` to get the list of options.
Suggest colocating with other resources if applicable.

Once the location is determined, create the database:

```bash
npx -y firebase-tools@latest firestore:databases:create <database-id> --edition="enterprise" --location="<selected-location>"
```

Proceed with using the guides under `references/enterprise/`.

______________________________________________________________________


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-firebase-firestore/SKILL.md (~1738 est. tokens)
- LICENSE — 11358 bytes
- references/enterprise/android_sdk_usage.md — 9920 bytes
- references/enterprise/data_model.md — 2898 bytes
- references/enterprise/flutter_setup.md — 4761 bytes
- references/enterprise/indexes.md — 3972 bytes
- references/enterprise/ios_setup.md — 5970 bytes
- references/enterprise/provisioning.md — 3255 bytes
- references/enterprise/python_sdk_usage.md — 3061 bytes
- references/enterprise/web_sdk_usage.md — 4760 bytes
- references/standard/android_sdk_usage.md — 6762 bytes
- references/standard/flutter_setup.md — 4608 bytes
- references/standard/indexes.md — 3439 bytes
- references/standard/ios_setup.md — 5376 bytes
- references/standard/provisioning.md — 2899 bytes
- references/standard/web_sdk_usage.md — 4547 bytes
