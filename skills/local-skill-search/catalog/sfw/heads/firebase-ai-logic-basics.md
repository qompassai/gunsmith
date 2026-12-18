---
name: local-firebase-ai-logic-basics
description: >-
  Integrates Firebase AI Logic (formerly Vertex AI for Firebase) into mobile and web apps (Android, iOS, Web, and Flutter) to call Gemini models from client code. Use when provisioning or initializing Firebase AI Logic, or adding Gemini features to an app: text generation, multimodal input, chat, streaming, structured output, hybrid on-device inference, App Check protection, or switching models with Remote Config.
version: 1.0.1
content_label: sfw
metadata:
  author: Google LLC
  category: AiAndMachineLearning
---


> **Estate note — provenance (not upstream content).** Reference skill vendored
> verbatim from Google's firebase/agent-skills repo (commit
> 99954a30898bb5ddc8152ee10e124dc3b4106bf7), Apache-2.0 (see LICENSE in this
> directory), vendored 2026-11-29 under the Owner's explicit approval.
> Everything below this note is upstream Google content, not estate rulings.
> Estate posture overrides upstream guidance where they conflict: Firebase
> work here is **Spark-plan-only** (no Blaze), and deploys, CLI logins,
> project creation, and other external/account actions are **Owner-gated** —
> prepare and verify locally; the Owner executes. Specific conflicts: the
> Agent Platform (Vertex AI) provider and the Nano Banana image-generation
> section both require the Blaze plan — out of scope under the Spark-only
> posture; the Gemini Developer API path is the estate default.

# Firebase AI Logic Basics

## Overview

Firebase AI Logic is a product of Firebase that allows developers to add gen AI
to their mobile and web apps using client-side SDKs. The app can directly call
Gemini models via Firebase AI Logic without the developer needing to manage a
dedicated backend. Firebase AI Logic was previously known as "Vertex AI for
Firebase".

It supports the two Gemini API providers:

- **Gemini Developer API**: It has a free tier ideal for prototyping, and
  pay-as-you-go for production
- **Agent Platform Gemini API** (formerly branded Vertex AI): Ideal for scale
  with enterprise-grade production readiness, requires Blaze pricing plan

Use the Gemini Developer API as a default, and only Agent Platform Gemini API
(formerly branded Vertex AI) if the application requires it.

______________________________________________________________________


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-firebase-ai-logic-basics/SKILL.md (~3369 est. tokens)
- LICENSE — 11358 bytes
- references/flutter_setup.md — 5169 bytes
- references/ios_setup.md — 8275 bytes
- references/tts_generation.md — 22260 bytes
- references/usage_patterns_android.md — 7359 bytes
- references/usage_patterns_web.md — 8804 bytes
