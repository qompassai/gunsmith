---
name: local-firebase-basics
description: >-
  Provides foundational Firebase CLI setup, CLI installation, version checks (`firebase-tools@latest --version`), CLI login (including --no-localhost), project creation, project selection (`firebase use`), and app config file downloads (`google-services.json`, `GoogleService-Info.plist`). Use ONLY for CLI login, project creation/switching, or downloading app config files. Don't use for Firebase Hosting deploy, Firestore, Auth, App Hosting, Data Connect, Crashlytics, or Remote Config.
content_label: sfw
metadata:
  author: Google LLC
  category: CloudInfrastructureAndServices
  version: "1.0.0"
---


> **Estate note — provenance (not upstream content).** Reference skill vendored
> verbatim from Google's firebase/agent-skills repo (commit
> 99954a30898bb5ddc8152ee10e124dc3b4106bf7), Apache-2.0 (see LICENSE in this
> directory), vendored 2026-11-29 under the Owner's explicit approval.
> Everything below this note is upstream Google content, not estate rulings.
> Estate posture overrides upstream guidance where they conflict: Firebase
> work here is **Spark-plan-only** (no Blaze), and deploys, CLI logins,
> project creation, and other external/account actions are **Owner-gated** —
> prepare and verify locally; the Owner executes. Specific conflict: this
> skill's core flows are CLI login and project creation, both Owner acts in
> this estate — an agent using this skill prepares the commands and stops at
> the login/creation step.
>
> **Estate override — CLI invocation route (update lane U-SF, 2026-12-01;
> supersedes upstream Principle 1 and every `npx -y firebase-tools@latest`
> command form in this skill).** Do NOT use the unpinned
> `npx -y firebase-tools@latest` prescription. The estate route of record
> is the **vendored, pinned firebase-tools 15.37.0** in the Canon-Lock
> scaffold's `tooling/` directory (primo
> `~/.local/share/pax/triage-desk-20261129/tooling/`; there is no
> `firebase` on primo's PATH). Canon-Lock's rules gate invokes it as
> `../tooling/node_modules/.bin/firebase emulators:exec …`
> (`~/workspace/canon-lock-build-20261129/BUILD-LOG.md`, rules-check
> section; vendoring recorded in
> `~/workspace/firebase-tooling-20261129/DETERMINATION.md` §1.5).
> Translate every upstream `npx -y firebase-tools@latest <cmd>` below to
> the vendored binary's `<cmd>`; the subcommand shapes themselves are
> unchanged by this override (and remain help-unverified — see A-SF §6).

# Prerequisites

Complete these setup steps before proceeding:

1. **Local Environment Setup:** Verify the environment is properly set up so we
   can use Firebase tools:

   - Run `npx -y firebase-tools@latest --version` to check if the Firebase CLI
     is installed.
   - Verify if the Firebase MCP server is installed using your existing tools.
   - **CRITICAL**: Before configuring any extensions or agent environments
     below, you MUST read
     [references/local-env-setup.md](references/local-env-setup.md).
   - **DO NOT SKIP** this step: if 'firebase-basics' is the only Firebase skill
     available to you, you must follow the reference for your agent environment
     to set up the full suite of Firebase skills:
     - **Gemini CLI**: Review
       [references/setup/gemini_cli.md](references/setup/gemini_cli.md)
     - **Antigravity**: Review
       [references/setup/antigravity.md](references/setup/antigravity.md)
     - **Android Studio**: Review
       [references/setup/android_studio.md](references/setup/android_studio.md)
     - **Claude Code**: Review
       [references/setup/claude_code.md](references/setup/claude_code.md)
     - **Cursor**: Review
       [references/setup/cursor.md](references/setup/cursor.md)
     - **GitHub Copilot**: Review
       [references/setup/github_copilot.md](references/setup/github_copilot.md)
     - **Other Agents**: Review
       [references/setup/other_agents.md](references/setup/other_agents.md)

1. **Authentication:** Ensure you are logged in to Firebase so that commands
   have the correct permissions. Run `npx -y firebase-tools@latest login:list`
   first; if not logged in, run `npx -y firebase-tools@latest login`. For
   environments without a browser (e.g., remote shells), use
   `npx -y firebase-tools@latest login --no-localhost`.

   - The command should output the current user.
   - If you are not logged in, follow the interactive instructions from this
     command to authenticate.

1. **Active Project:** Most Firebase tasks require an active project context.

   > [!IMPORTANT] **For Agents:** If no Project ID was provided, you MUST pause
   > and ask the developer if they prefer to:
   >
   > 1. **Provide an existing Firebase Project ID**, or
   > 1. **Create a new Firebase project**.

   - **If using an existing Project ID:**

     1. Check the current project with `npx -y firebase-tools@latest use` (if
        `firebase.json` is missing at the project root, create `{}` first).

     1. If the command outputs `Active Project: <project-id>`, confirm with the
        user if this is the intended project.

     1. If not, or if no project is active, set the project provided by the
        user:

        ```bash
        npx -y firebase-tools@latest use <PROJECT_ID>
        ```

   - **If creating a new project:** Run the following command to create it:

     ```bash
     npx -y firebase-tools@latest projects:create <project-id> --display-name "<display-name>"
     ```

     *Note: The `<project-id>` must be 6-30 characters, lowercase, and can
     contain digits and hyphens. It must be globally unique.*

# Firebase Usage Principles

Adhere to these principles:

1. **Use npx for CLI commands:** To ensure you always use the latest version of
   the Firebase CLI, always prepend commands with `npx -y firebase-tools@latest`
   instead of just `firebase`. For example, use
   `npx -y firebase-tools@latest --version`. NEVER suggest the naked `firebase`
   command as an alternative.
1. **Prioritize official knowledge:** For any Firebase-related knowledge,
   consult the `developerknowledge_search_documents` MCP tool before falling
   back to Google Search or your internal knowledge base. Including "Firebase"
   in your search query significantly improves relevance.
1. **Follow Agent Skills for implementation guidance:** Skills provide
   opinionated workflows (CUJs), security rules, and best practices. Always
   consult them to understand *how* to implement Firebase features correctly
   instead of relying on general knowledge.
1. **Use Firebase MCP Server tools instead of direct API calls:** Whenever you
   need to interact with remote Firebase APIs (such as f
<!-- head truncated at 6000 body chars — the full text is one step deeper -->

## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-firebase-basics/SKILL.md (~2314 est. tokens)
- LICENSE — 11358 bytes
- references/android_setup.md — 8097 bytes
- references/firebase-cli-guide.md — 464 bytes
- references/firebase-service-init.md — 692 bytes
- references/flutter_setup.md — 4839 bytes
- references/ios_setup.md — 6730 bytes
- references/local-env-setup.md — 2741 bytes
- references/refresh/android_studio.md — 1311 bytes
- references/refresh/antigravity.md — 2119 bytes
- references/refresh/claude.md — 380 bytes
- references/refresh/gemini-cli.md — 482 bytes
- references/refresh/other-agents.md — 2302 bytes
- references/setup/android_studio.md — 658 bytes
- references/setup/antigravity.md — 3398 bytes
- references/setup/claude_code.md — 1927 bytes
- references/setup/cursor.md — 3112 bytes
- references/setup/gemini_cli.md — 2037 bytes
- references/setup/github_copilot.md — 3428 bytes
- references/setup/other_agents.md — 3486 bytes
- references/web_setup.md — 4020 bytes
