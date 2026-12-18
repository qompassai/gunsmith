# skill-card: local-tiger-style-opengl

Write or review OpenGL / OpenGL ES host code in the Owner's Tiger Style: safety-first standard for GL 3.3/4.x core profile and GLES 3.x: context creation as an explicit contract, core-profile-only new code, KHR_debug callbacks as the wired error channel, bind-to-modify discipline with named VAO/VBO ownership, per-frame draw-call and state-change budgets, no per-frame allocation in render loops. Use when writing, regenerating, refactoring, reviewing, or debugging OpenGL or GLES — especially legacy/interop paths, studied-game GL state reading under static-only RE rules, emulation-adjacent rendering, and tooling viewports where Vulkan/WGSL are overkill. Toolchain pairing: host code follows the C/C++ guides; GLSL sources follow the GLSL guide; frame debugging is RenderDoc and apitrace, both present on primo. Covers the when-NOT-to-choose-GL rule, driver-variance determinism limits, and half-adversarial test splits. Trigger keywords: opengl, gles, gl_core, khr_debug, bind-to-modify, apitrace, renderdoc.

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
    "skill_md_sha256": "cc81155f3c6ceae7105b2959fd79a7aa576e2ffeff88b26a6bf307deb1e55453"
  },
  "files": [
    {
      "digest": "sha256:cc81155f3c6ceae7105b2959fd79a7aa576e2ffeff88b26a6bf307deb1e55453",
      "size": 9024,
      "uri": "skill://local-tiger-style-opengl/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-opengl/flake.lock"
    },
    {
      "digest": "sha256:0bcaf759271074bdf01f6a5bf96d137c35f5f0c9f590bc3f167d15780440ace1",
      "size": 1129,
      "uri": "skill://local-tiger-style-opengl/flake.nix"
    },
    {
      "digest": "sha256:2a70d8bc853d4244a041610b1e401ef09f087ebe4bba2ad6abf90de686fd2ba7",
      "size": 26111,
      "uri": "skill://local-tiger-style-opengl/references/TIGER_STYLE_OPENGL.md"
    },
    {
      "digest": "sha256:1ef0f216f55251b01a9d4276464590bb9fe2bd8369bcb4630d309b0ba7cf611f",
      "size": 1391,
      "uri": "skill://local-tiger-style-opengl/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review OpenGL / OpenGL ES host code in the Owner's Tiger Style: safety-first standard for GL 3.3/4.x core profile and GLES 3.x: context creation as an explicit contract, core-profile-only new code, KHR_debug callbacks as the wired error channel, bind-to-modify discipline with named VAO/VBO ownership, per-frame draw-call and state-change budgets, no per-frame allocation in render loops. Use when writing, regenerating, refactoring, reviewing, or debugging OpenGL or GLES — especially legacy/interop paths, studied-game GL state reading under static-only RE rules, emulation-adjacent rendering, and tooling viewports where Vulkan/WGSL are overkill. Toolchain pairing: host code follows the C/C++ guides; GLSL sources follow the GLSL guide; frame debugging is RenderDoc and apitrace, both present on primo. Covers the when-NOT-to-choose-GL rule, driver-variance determinism limits, and half-adversarial test splits. Trigger keywords: opengl, gles, gl_core, khr_debug, bind-to-modify, apitrace, renderdoc.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-opengl"
  },
  "uri": "skill://local-tiger-style-opengl/SKILL.md"
}
```
