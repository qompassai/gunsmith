# 04 — Failure taxonomy + countermeasures

Every failure below actually happened, most of them repeatedly. Each
entry: the symptom, the mechanism, the counter. When a new failure
doesn't match a row, name it, archive it cause-named, and add the row.

## Design & reference failures

| Failure | Mechanism | Countermeasure |
|---|---|---|
| **Template poisoning** | Another character's strip/art attached as a "layout template"; the generator hybridizes or wholesale copies that design (outfit/props grafted, one panel with the template character's hair outright) | NEVER attach another character's art. Each character's recipe = her OWN references only. |
| **Reference conflict follow-the-sheet** | Portrait and sheet disagree on a trait; attached together, the generator follows the full-body sheet in every figure | Get a governing-reference ruling; pre-compose a single anchor embodying it (`02-anchors.md`); retire the loser as a reference for that class. |
| **Anchor's own hidden trait** | The anchor itself contains a trait nobody noticed (a boom mic in sheet frame 0, found at 6× zoom after two rounds of "model prior" blame) | Zoom-audit anchors before blaming the model. If the trait is later ruled canonical kit, strike the invented rule and re-contextualize past failures. |
| **Invented design rule** | An agent-authored prohibition (e.g. "no boom mic") fails panels for drawing the character's own canonical design | Design rules come from the user or the approved references only. Audit any standing prohibition's provenance before enforcing it. |
| **Filename/reference-chain error** | Work anchored on a mislabeled file (a doc "Current" link pointing at a rejected design while the page displayed the canonical one) | Classify by looking (`01`); the displayed/approved art outranks links and names. |

## Generation-mechanics failures

| Failure | Mechanism | Countermeasure |
|---|---|---|
| **Count instability** | Full-strip generations return 10, 13, ~18 figures against a 12 spec; wording doesn't converge it | Two-halves (6+6) with per-half component-verified count; assemble only passing halves. |
| **Snapshot bundles content + layout** | A resume-chain edit keeps the accepted content AND its broken composition (merged groups, seams, edge-clipped boots, off-spec canvas all survive "composition-only" edit wording) | When layout is the defect, regenerate fresh from the anchor; don't edit-chain. |
| **Resume-chain gesture bleed** | Half B resume-chained from half A re-imports half A's signature gesture (a listening pose reappearing inside the validation beat), blurring the story | Generate each half FRESH from the anchor, script-locked to its own beat (hands pinned, beat-specific wording); keep the passing half byte-verbatim. |
| **Gesture/pose-budget theft** | A big motion arc consumes the pose budget and a held prop vanishes (arc wording shed a phone in every panel) | Confine arcs; spell held props positively in every frame's terms; order wording so the prop lock isn't crowded out. |
| **Prop shed at rest frames** | A prop survives active frames but disappears in frame 1 / closure frames where the hand "relaxes" | Loop-closure wording: first and last frames named as the SAME held pose; "neither arm ever hangs relaxed in any frame"; name the prop (lit screen) in frame 1 explicitly. |
| **Wording seesaw** | Fixing framing (wide-shot paragraph) regresses the prop, and vice versa — the restructure itself is the suspect | Change one variable; fold a fix INTO the proven paragraph as a sentence instead of appending a new paragraph; keep the proven wording verbatim. |
| **Artifact breath clouds** | Naming breath in the prompt ("breathing") makes the generator draw visible puff clouds at the face | No breath nouns in strip prompts. Breathing is conveyed by posture wording, never named. |
| **Head-tilt trait synthesis** | Up-tilted heads re-synthesize a headset boom even from mic-erased anchors (jaw exposure triggers completion) | Word the beat so gaze stays on the work; if the trait is canonical, rule it kit instead of fighting it. |
| **Eyes-closed drift** | Downcast/inspection frames come back with fully closed eyes (contented-blink look) where open downcast was specified; talk frames collapse into closed-crescent smiles | Explicit open-eye wording + 2× head-crop verification per figure; disclose any surviving closed-eye figure to the user for overrule rather than silently passing it. |
| **Panel furniture** | Generator draws divider lines / split seams between figures; figures touch or cross panel edges | Composition locks (separation, margins); background-only deterministic repaint for drawn dividers (`06`). |
| **Aspect/scale mismatch between halves** | Halves arrive at different scales/aspect ratios (one thigh-up cropped) | Height-normalize halves before concat with figure pixels asserted byte-identical through normalization. |

## Service failures

| Failure | Mechanism | Countermeasure |
|---|---|---|
| **Integrity-check refusal** | The media service refuses a call outright (no image); clusters by content family (angry bases, some characters' strip halves) and clears in later rounds | Report plainly. Do NOT retry in-session in any reworded form — that's prompt-gaming around a refusal. Record a labeled gap; retry verbatim in a future round/session. |
| **Dead snapshot tokens** | `invalid_resume_id` mid-run after a service restart | Derive from finished on-disk FILES (file-to-file edits) for fleet work; snapshot chains only for short loops. |

## Review failures (ours, not the model's)

| Failure | Mechanism | Countermeasure |
|---|---|---|
| **Metric-pass / read-fail** | Diff metrics in the reference band while the loop reads as a standing still (diffuse micro-drift; nothing travels; face stays neutral) | Loop-read + strip-read at deployment size are the primary gates (`05`); metrics are a sanity floor only. |
| **Bbox-pass / plan-fail** | Two figures match total height exactly while segment proportions differ wildly (head +34%, legs −25% inside the same box) | Landmark segment audit against the governing plan (`05`). |
| **Relayed PASS the user overturns** | An agent's gate numbers said pass; the user's eye said no — repeatedly (motion, proportions, hair darkness) | The reviewer personally views every "pass" before relaying it; disclosures travel with the artifact (`07`). |
