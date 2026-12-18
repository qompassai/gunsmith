# Cost and free-tier ledger — img2video-pipeline

Every row was verified on **2026-10-12** against the source named in the
row. Prices in this space move monthly: re-verify against the source
before any run that will cost real money. Rows marked **UNVERIFIED**
come from secondary sources only — treat them as leads, not facts.

<details>
<summary>Paid APIs — per-use prices</summary>

| Provider / model | Price | Source |
| --- | --- | --- |
| Runway `gen4_turbo` (API) | $0.05 / output second | Runway developer pricing via API profiles, 2026-10-12; matches Pax's earlier verified range $0.05–0.12/s |
| Runway `gen4.5` (API) | $0.12 / output second | Same as above |
| Runway API account terms | $10 minimum top-up; developer credits are separate from app subscription credits and do not expire | Runway developer docs (docs.dev.runwayml.com) |
| MiniMax Hailuo-2.3 (direct API) | $0.28 per 768P 6 s; $0.56 per 768P 10 s; $0.49 per 1080P 6 s | platform.minimax.io pay-as-you-go pricing page (primary) |
| MiniMax Hailuo-2.3-Fast (direct API) | $0.19 per 768P 6 s; $0.32 per 768P 10 s; $0.33 per 1080P 6 s | Same primary page |
| MiniMax Hailuo-02 (direct API) | $0.10 per 512P 6 s; $0.28 per 768P 6 s; $0.49 per 1080P 6 s | Same primary page |
| MiniMax H3 Max (direct API) | $0.05/s at 480p; $0.08/s at 768p, plus input-image/video fees | Secondary (MagicHour's summary of MiniMax's own H3 guide) — re-check on platform.minimax.io before use |
| xAI `grok-imagine-image` | $0.02 per generated image; edits add $0.002 per input image | Secondary (two independent API guides agree); xAI docs confirm flat per-image billing, exact figure on xAI pricing page |
| xAI `grok-imagine-video` (classic) | $0.05/s at 480p; $0.07/s at 720p; +$0.002 per input image | Secondary (two guides agree) |
| xAI `grok-imagine-video-1.5` | $0.08/s at 480p; $0.14/s at 720p; $0.25/s at 1080p; +$0.01 per input image | Secondary (aggregator "official price" column + gateway catalog agree exactly) |
| Google Veo 3.1 Lite (Gemini API) | $0.05/s at 720p; $0.08/s at 1080p | ai.google.dev pricing page (primary) |
| Google Veo 3.1 Fast / Standard | $0.10/s / $0.40/s at 720p | Same primary page |
| fal.ai (aggregator) | Per-model, per-output pricing on each model page; Hailuo, Kling, Luma, Wan, Veo, Grok all hosted | fal.ai model pages |

</details>

<details>
<summary>Free tiers and signup credits — what is actually free</summary>

| Route | What is free | Callable by script? | Source / verdict |
| --- | --- | --- | --- |
| Pollinations | Image generation with no key at all; anonymous use throttled to ~1 request per 15 s; video models also exposed (Seedance-class at 720p). Watermark possible; model catalog rotates | Yes — `bin/pollinations_still.py` (video endpoint shape not verified, so no video script yet) | **Executed live 2026-10-12**: HTTP 200, real JPEG returned, no key. Rate/catalog details from Pollinations' own project docs |
| Venice.ai | Grok Imagine 1.5 Lite (T2V + I2V, up to 1080p, 15 s, native audio): new accounts get a free daily allowance plus 500 welcome credits, no credit card | Yes, with a Venice key | Venice's own model page (venice.ai/models/grok-imagine-1-5-lite) |
| Replicate | ~$5 one-time free credit for new accounts; some models have a limited free-try allowance; billing setup eventually required | Yes, with a Replicate token | Secondary catalog checked Oct 2026 (nopaywall via dev.to) + Replicate's own FAQ summary |
| Runway consumer free plan | ~125 one-time credits; exports watermarked. **Separate** from developer-API credits | No — consumer app only | Secondary catalog checked Oct 2026 |
| MiniMax consumer (hailuoai.video) | One-time ~500 credit grant on signup; free tier ≈ 2–3 watermarked 720p videos/day during launch periods | No — consumer app only | Secondary (multiple reviews agree); API signup credit **UNVERIFIED** — no primary source found, assume none |
| Grok consumer free plan | Limited Imagine image/video access inside the Grok app; outputs watermarked | No — not the API | Secondary (provider roundups). The xAI **API has no verified free tier**: budget from $0.02/image and $0.05/s |
| Hailuo / Luma / Kling / Pika consumer web tiers | Small daily or signup credit allowances, watermarked, typically non-commercial terms | No — web UIs; their APIs are paid (Kling/Luma) or nonexistent first-party (Pika, which is reached via fal) | Secondary roundups; treat exact allowances as volatile |
| Google Veo via Gemini API | **Nothing.** Every Veo row on Google's pricing page says free tier "Not available"; billing must be enabled | n/a | ai.google.dev pricing page (primary) — do not plan around a free Veo API |
| fal.ai signup credit | Small one-time signup credit reported ("enough to test 1–3 shots") | Yes, with a fal key | **UNVERIFIED amount** — no figure found on a fal primary page; assume $0 until the dashboard says otherwise |
| SiliconFlow / Vidu promos | ~$1 bonus (SiliconFlow), ~200 promotional API credits (Vidu) | Yes, with keys | **UNVERIFIED** — single secondary source (a GitHub MCP project README) |

</details>

<details>
<summary>The honest summary</summary>

- The only **no-key, no-cost, scriptable** route today is Pollinations,
  and only its stills endpoint is verified end-to-end here.
- Everything else "free" is one of: a one-time signup credit grant
  (Replicate ~$5, Venice 500 credits, Runway 125 consumer credits), a
  watermarked consumer app tier that no script can drive, or a rumor
  (fal amount, MiniMax API grant).
- Paid API work is genuinely cheap at vignette scale: a 6 s Hailuo-2.3
  clip is $0.28 direct; a 10 s Gen-4 Turbo clip is $0.50; a Grok 1.5
  720p clip runs $0.14/s. Budget dollars, not tens of dollars, per scene
  — but only after an account exists (see SKILL.md, Auth).

</details>
