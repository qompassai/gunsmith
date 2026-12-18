# skill-card: local-mcp-tasks

Author MCP Tasks surfaces (the io.modelcontextprotocol/tasks extension, SEP-2663, Stable 2026-07-28) on estate MCP servers: task-augmented tools/call returning CreateTaskResult with resultType "task", server-sole-decider negotiation, the -32021 missing-capability refusal, the five-state lifecycle driven by tasks/get, tasks/update and tasks/cancel, ttlMs and pollIntervalMs discipline, and status notifications. Conversion of an existing synchronous call to task-shape is never a default: it requires the standing rule's recorded trial-and-compare on the same workload first. Use when adding, reviewing, or ruling fit for a Tasks surface on any fleet MCP server, or when a call's duration or approval-wait shape is being considered for task conversion. Trigger keywords: MCP Tasks, SEP-2663, io.modelcontextprotocol/tasks, CreateTaskResult, task-augmented, tasks/get, long-running tool call.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "465370367c2ed3e13f4626159162358f6199c906a824268729fedcaf40f3e96c"
  },
  "files": [
    {
      "digest": "sha256:465370367c2ed3e13f4626159162358f6199c906a824268729fedcaf40f3e96c",
      "size": 15703,
      "uri": "skill://local-mcp-tasks/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mcp-tasks/flake.lock"
    },
    {
      "digest": "sha256:d8335b9bf67f6f0c45170150600a61e7ca58e988adb410e0c0d535ab2f644f08",
      "size": 1048,
      "uri": "skill://local-mcp-tasks/flake.nix"
    },
    {
      "digest": "sha256:a0d5ec8a47589f89cc64d022c100b77c36f8dd912c1553d0e79c84fc6356099e",
      "size": 3674,
      "uri": "skill://local-mcp-tasks/references/conformance-tasks.md"
    },
    {
      "digest": "sha256:01978bc2f2b33a4a05c6a60a80c2b3a4905d515ad8f2195f9d5a211e70df500d",
      "size": 3364,
      "uri": "skill://local-mcp-tasks/references/task-lifecycle.md"
    },
    {
      "digest": "sha256:8c1d5b94b9335ab9f5149bda0d6781e53a49c0096e3f7b184bd3631e51a6b5b4",
      "size": 949,
      "uri": "skill://local-mcp-tasks/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Author MCP Tasks surfaces (the io.modelcontextprotocol/tasks extension, SEP-2663, Stable 2026-07-28) on estate MCP servers: task-augmented tools/call returning CreateTaskResult with resultType \"task\", server-sole-decider negotiation, the -32021 missing-capability refusal, the five-state lifecycle driven by tasks/get, tasks/update and tasks/cancel, ttlMs and pollIntervalMs discipline, and status notifications. Conversion of an existing synchronous call to task-shape is never a default: it requires the standing rule's recorded trial-and-compare on the same workload first. Use when adding, reviewing, or ruling fit for a Tasks surface on any fleet MCP server, or when a call's duration or approval-wait shape is being considered for task conversion. Trigger keywords: MCP Tasks, SEP-2663, io.modelcontextprotocol/tasks, CreateTaskResult, task-augmented, tasks/get, long-running tool call.",
    "name": "local-mcp-tasks"
  },
  "uri": "skill://local-mcp-tasks/SKILL.md"
}
```
