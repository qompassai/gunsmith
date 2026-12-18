---
name: local-agentscript-dev
description: >-
  Author and test Salesforce Agentforce agents written in AgentScript (.agent files) from the terminal and the Owner's Neovim: structure an agent as topics, actions, and variables; keep the script in an SFDX project's aiAuthoringBundles; preview conversations with `sf agent preview`; deploy and iterate against a Trailhead Playground or Agentforce dev org. Use when the user asks to "write an agent", "edit this .agent file", "add a topic/action to the agent", "test the agent", or is working Agentforce/Agentblazer modules that involve AgentScript. Companion to sf-org-workflows (org/deploy plumbing) and apex-dev (Apex actions).
content_label: sfw
---

# AgentScript development

AgentScript is Salesforce's text language for defining an Agentforce
agent: one `.agent` file declares the agent's instructions, its topics
(conversation domains), the actions each topic may invoke (Apex classes,
flows, prompt templates), and the variables that carry state between
turns. The file lives in source control and deploys like other metadata —
which is what makes it an editor-and-CLI workflow instead of a clicking
workflow.

Honesty note: on primo, the `sf agent` command surface is verified
present; org-side preview/run was *not* exercised in the prior program
because the available DE org had no agent provisioned (see Edge cases).
Commands below follow Salesforce's Agentforce DX documentation for this
CLI generation — re-check `sf agent --help` on the machine before relying
on a flag.

## File layout

```
force-app/main/default/aiAuthoringBundles/<AgentName>/
├── <AgentName>.agent            # the AgentScript source
└── <AgentName>.agent-meta.xml   # bundle metadata
```

An AgentScript file is a sequence of blocks:

- `system:` — global instructions and messages (tone, guardrails,
  escalation wording). Applies to every topic.
- `config:` — developer name, description, default agent user, and
  other agent-level settings.
- `variables:` — typed state (e.g. `verified_customer: boolean`),
  settable by actions or by the conversation.
- `topic <name>:` — one per job the agent does. Each topic has a
  description (the router reads it to pick the topic — write it like
  you'd brief a human on when this topic applies), `reasoning`
  instructions, and `actions`.
- `action <name>:` — inside a topic; binds a target (Apex class, flow,
  or prompt template) with declared inputs/outputs. Outputs can set
  variables and feed the reasoning step.

Authoring rule of thumb: the topic *description* and the *reasoning*
text do the routing work. Most "the agent picks the wrong topic"
bugs are description bugs, not model bugs.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-agentscript-dev/SKILL.md (~1639 est. tokens)
- skill.yaml — 844 bytes
