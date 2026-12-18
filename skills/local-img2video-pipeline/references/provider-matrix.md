# Provider matrix — img2video-pipeline

Three provider classes, one pipeline shape: STILL → MOTION → FINISH.
Verified 2026-10-12. Prices live in `cost-ledger.md`; local model
feasibility lives in `local-models.md`.

<details>
<summary>Class A — paid APIs (first-party)</summary>

| Provider | Script | Still route | Motion route | Callable surface (verified) |
| --- | --- | --- | --- | --- |
| Runway | `bin/runway_img2video.py` | Gen-4 Image API (not scripted; use xAI stills) | `POST https://api.dev.runwayml.com/v1/image_to_video`, poll `GET /v1/tasks/{id}` | Models `gen4_turbo` (default), `gen4.5`; durations 5/10 s; header `X-Runway-Version: 2024-11-06`; key env `RUNWAYML_API_SECRET` |
| MiniMax (direct) | `bin/minimax_img2video.py` | image-01 API (not scripted) | `POST https://api.minimax.io/v1/video_generation` → `GET /v1/query/video_generation` → `GET /v1/files/retrieve` | Models `MiniMax-Hailuo-2.3` (default), `-2.3-Fast`, `-02`, H3 family on the same platform; key env `MINIMAX_API_KEY` |
| xAI Grok Imagine | `bin/xai_imagine.py still\|video` | `POST https://api.x.ai/v1/images/generations` (`grok-imagine-image`) | `POST https://api.x.ai/v1/videos/generations`, poll `GET /v1/videos/{request_id}` until `status=done` | Per docs.x.ai Imagine overview: image gen/edit (≤5 refs), T2V + I2V (≤15 s), video edit, reference-to-video (≤14 images on 1.5), video extension; key env `XAI_API_KEY` |
| Google Veo (Gemini API) | — (no script; paid-only, no free tier) | — | Gemini API `veo-3.1-*` operations | Reachable via the fal script instead if ever funded; free tier verified **not available** |

Why these three first-party routes: Runway is the documented,
self-serve developer API Pax verified; MiniMax direct is the cheapest
quality route and the anime-stylization leader (Hailuo is literally the
model family in Sky's timeline); xAI is the **only** first-party API
for Grok Imagine — the aggregators in Sky's orbit resell it.

</details>

<details>
<summary>Class B — aggregators and free-tier APIs</summary>

| Provider | Script | What it fronts | Free position (see ledger) |
| --- | --- | --- | --- |
| fal.ai | `bin/fal_img2video.py` (any fal model id; default `minimax/hailuo-03/image-to-video`) | Hailuo 2.3/H3, Kling, Luma, Wan, Veo, Grok Imagine, LTX — one queue protocol: `POST https://queue.fal.run/{model}` → poll `status_url` → GET `response_url` | Pay-as-you-go; rumored small signup credit, amount UNVERIFIED |
| Pollinations | `bin/pollinations_still.py` | Community-hosted image models (flux-class); video models exposed but endpoint shape unverified here | **Genuinely free, no key**; ~1 req/15 s anonymous; executed live 2026-10-12 |
| Venice.ai | — (no script yet; same REST shape as xAI-style endpoints) | Grok Imagine 1.5 Lite T2V/I2V with native audio | 500 welcome credits + free daily allowance, no card (Venice's own page) |
| Replicate | — (no script yet) | Official + community models incl. Seedance, Kling, Veo | ~$5 new-account credit (secondary) |
| useapi.net and similar resellers | — (deliberately not scripted) | Drive a *consumer* Runway/MiniMax account over REST | They exist and Sky-adjacent tooling uses them, but they broker consumer accounts — account-standing risk sits with the Owner; prefer first-party APIs |

</details>

<details>
<summary>Class C — local Hugging Face models (primo)</summary>

| Route | Script | Verdict |
| --- | --- | --- |
| LTX-Video 2B via diffusers | `bin/local_i2v.py` | The designated RTX 4070 8 GB path: smoke attempt OOM'd under model offload (T5-XXL, root-caused); sequential-offload confirmation run still owed — see local-models.md. $0 marginal cost, fully offline after download, seedable — the only route whose output is reproducible |
| Wan 2.2 TI2V-5B / A14B, HunyuanVideo, MiniMax H3, FramePack, SkyReels-V2 | — (planning only) | A6000-class jobs via ComfyUI/GGUF; per-model verdicts in `local-models.md`. Do not promise these on the 8 GB card |

</details>

<details>
<summary>Choosing a route</summary>

- **Anime fidelity, one-off cinematic clip, account exists** → MiniMax
  direct (Hailuo-2.3) or fal (Hailuo-03). This is the closest route to
  what Sky actually shipped.
- **Character consistency across shots** → xAI reference-to-video
  (≤14 reference images on grok-imagine-video-1.5) or Hailuo
  reference-to-video on fal.
- **Zero budget, drafting stills** → Pollinations; **zero budget,
  motion** → local LTX on primo.
- **Reproducibility / in-game use** → local only. Every API route is
  non-deterministic: same prompt ≠ same clip, and models get versioned.
- **Veo** → only via fal or a billed Gemini project; never free.

</details>
