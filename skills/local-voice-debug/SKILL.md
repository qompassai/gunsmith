---
name: local-voice-debug
description: >-
  Debug an estate voice integration from logs, not guesses: propose the
  instrumentation plan and stop for alignment, install a dev-only
  NDJSON log pipeline (client logger to a local sink, audio reduced to
  byte counts — never raw audio, tokens, or keys), then run the fix
  loop: match the reported symptom to a log signature, fix one thing,
  re-test, and append the confirmed row. Hook points and the starter
  symptom table cover the estate's stacks — whisper transcription,
  Kokoro and torori/Qwen3-TTS generation, app mic and playback wiring —
  plus the designed-unverified Grok realtime leg. Adapted from
  grok-voice's debug-voice (MIT), whose log contract is stack-portable.
  Use when voice mode, dictation, or read-aloud misbehaves, when a
  voice feature has no debug logging yet, or when a voice session must
  be reconstructed after the fact. Trigger keywords: debug voice, voice
  logs, NDJSON, voice session, dictation broken, read-aloud broken.
metadata:
  category: audio-voice
  content_label: sfw
---

# Voice Debug — the log is the ears

Make a voice run readable after the fact, then fix from evidence. The
agent cannot hear the app; the log is its ears, the user is its judge.
No audio content, no tokens, never in production.

Provenance: adapted 2026-12-17 from `debug-voice` in `grok-voice`
(Eric Zakariasson, MIT, cursor/plugins). Its pipeline contract —
session ids, redaction, byte-count audio, plan-first install — is
stack-portable and is kept nearly verbatim; the hook points and the
symptom table are re-pointed at the estate's stacks (whisper, Kokoro,
torori/Qwen3-TTS, app wiring) with the source's xAI-specific rows
kept, marked, in the Grok-leg section. Feature wiring itself lives in
`local-voice-features`.

Second pass, 2026-12-17: rewritten takes from the same source at commit
21fd23b108e61ccfbc99f48a07a3168dbec8e052. MIT License, Copyright (c)
2026 Cursor. Lane record:
`~/.local/share/claude/skills-deep-pass-20261217/RECORD.md`.

## Workflow

1. **Map** the voice path (read only).
2. **Plan**: write the change list, show it, **stop**. Nothing is
   edited until the user aligns.
3. **Install** the agreed pieces in the app's own language and
   conventions.
4. **Verify** the sink, hand the app to the user.
5. **Fix loop** from the log (§5).

For a batch lane with no app (a whisper job, a torori pack build),
the same contract applies with the "client" being the job script:
one NDJSON per run, the same redaction, the same fix loop.

## 1. Map

Find, and note the paths:

- The voice path end to end: capture or input file → engine
  (whisper / Kokoro / torori / a surface's TTS) → output file or
  playback → the code that reports errors.
- Conventions: language(s), where scripts or tasks live
  (`package.json`, `Makefile`, `pyproject`, `justfile`), `.gitignore`.
- Where audio deltas or chunks are handled. They must be counted,
  never logged.
- For primo GPU work: which device the job believes it is on (torch
  enumeration ≠ nvidia-smi order on primo — see the symptom table).

## 2. Plan, then stop

Fill this in with real paths and the stack's language, post it, and
wait for a yes or a trimmed list. Do not edit files before that.

```markdown
## Debug voice: plan

Add
- <path>: logger (batch, redact, flush) in <language>
- <path>: dev-only sink → `.voice-logs/<sessionId>.ndjson`
  (an app with a server: `POST /api/voice/log`; a batch job: direct append)
- <path> (optional): summary command `<cmd>`; otherwise read the NDJSON with jq

Modify
- <voice path files>: hook points — start, engine load, input,
  engine events, audio.in (2 s windows), audio.out.first, audio.out,
  play.stop, stop, errors
- <UI or job report>: session id in the status line and in error messages
- .gitignore: `/.voice-logs`

Logged: event names and non-audio fields, timings, byte counts, mic RMS.
Never: tokens, API keys, raw audio, strings over 400 chars.
Off in production unless `VOICE_LOG=1`.

Reply "go", or strike lines you do not want.
```

## 3. Install: the contract

Match the app. Same language as the surrounding code, same route
style, same formatter. Do not introduce a second toolchain for logging.

**Session id**: 8 lowercase hex chars from a UUID. A sink accepts
`^[a-z0-9]{4,64}$`; it becomes a file name.

**Entry** (one JSON object per line):

| Field | Client / job | Server |
| --- | --- | --- |
| `t` | ms since the logger started | absent; the reader aligns by `ts` |
| `ts` | epoch ms | epoch ms |
| `kind` | `start`, `engine`, `client`, `error`, `audio.in`, … | `server.<event>`, … |
| `src` | absent | `"server"` |
| rest | the hook's fields, redacted | the hook's fields |

**Redaction, applied before buffering**: on audio-carrying events
replace the payload with `bytes` = its byte length; strings over
400 chars cut to 400 + `…[N chars]`; objects deeper than 4 →
`"[depth]"`; arrays over 50 items truncated. Transcripts are text,
not audio: log at most the first 400 chars under the same rule, and
never log a transcript the user has not already seen in the UI.

**Logger**: buffer entries; flush every 1 s or at 200 entries; on
stop flush with keepalive (or the platform equivalent); swallow every
transport error — logging must never throw into the voice path.
Mirror entries to the console in dev.

**Sink** (server form): `POST /api/voice/log`, JSON body. `404`
unless dev or `VOICE_LOG=1`. `400` if `sessionId` fails the regex or
`entries` is not an array. Append at most 500 entries per request,
drop any line over 16,000 chars, to `.voice-logs/<sessionId>.ndjson`.
Reply `204`.

## Hook points

`kind` and fields; the shape is the same in every language. Engine
rows name the estate engines; a row that does not apply is skipped,
not faked.

| When | `kind` and fields |
| --- | --- |
| Run start | `start { surface, engine, target_rate }` |
| Engine/model load ok or failed | `engine.load { ms, model, device }` / `error { where: "engine.load", name, message, ms }` |
| Mic granted / denied (app) | `mic.ok { ms, label, settings }` / `error { where: "mic", … }` |
| Audio graph ready (app) | `env { ua, mic_rate, mic_state, play_rate, play_state, target_rate }` |
| Transcription job | `stt.chunk { index, audio_s, words, ms }`, `stt.done { chunks, words, ms }` |
| Synthesis job | `tts.line { index, chars, audio_s, ms }`, `tts.done { lines, audio_s, ms }` |
| Socket (any realtime/streaming leg) | `ws.connecting`, `ws.open { ms }`, `ws.error`, `ws.close { code, reason, wasClean, by }` |
| Every non-audio event sent or received | `client { …redacted }` / `server { …redacted, phase }` |
| Phase change (only when it differs) | `phase { phase }` |
| Early audio sent on open (streaming leg) | `audio.flush { chunks }` |
| Mic chunks, aggregated per 2 s | `audio.in { chunks, bytes, rms_max, rms_avg, pending, mic_state, phase }` |
| First audio out of a turn | `audio.out.first { id, bytes, since_input_done_ms, play_state }` |
| Turn/run output complete | `audio.out { id, status, chunks, bytes, audio_ms, wall_ms, max_gap_ms, underruns, drain_ms_max }` |
| Barge-in / user stop | `play.stop { reason, dropped_ms }` / `stop { by: "client", phase }`, then flush |

Count an underrun when the next scheduled start is already in the past
while output is still arriving. `drain_ms_max` is the largest such
shortfall. Reset both at each new turn.

UI: show the id in the voice status line (`Listening · session
ab12cd34`) and append `(voice session <id>)` to voice errors, so the
user can name the run.

## 4. Verify

```bash
curl -s -o /dev/null -w "%{http_code}\n" -X POST localhost:<port>/api/voice/log \
  -H 'Content-Type: application/json' \
  -d '{"sessionId":"smoke001","entries":[{"t":0,"ts":0,"kind":"start"}]}'   # 204
curl -s -o /dev/null -w "%{http_code}\n" -X POST localhost:<port>/api/voice/log \
  -H 'Content-Type: application/json' -d '{"sessionId":"../x","entries":[]}' # 400
cat .voice-logs/smoke001.ndjson && rm .voice-logs/smoke001.ndjson
```

Then hand off: the user tests in the real app and reports what they
said, what they heard, when it went wrong, and the session id. For a
batch lane, the "test" is a re-run on the failing input, file-only —
nothing is played aloud for diagnosis.

## Reading a log

```bash
f=.voice-logs/<id>.ndjson
jq -r 'select(.kind|IN("start","engine.load","mic.ok","env","ws.open","ws.close","stt.done","tts.done","stop","error")) | "\(.t // .ts)ms \(.kind) \(.message // "")"' $f   # milestones and errors
jq -c 'select(.kind|IN("audio.out.first","audio.out"))' $f   # per-turn latency, gaps, underruns
jq -c 'select(.kind=="audio.in")' $f                          # mic windows, rms
jq -c 'select(.kind|IN("stt.chunk","tts.line"))' $f           # per-chunk / per-line engine timings
```

Or read the file; it is one object per line in time order. Server
entries carry only `ts`; align them to the client clock with the
`start` entry's `ts`. If the user wants a summary command, write one
in the stack's language that prints: milestones, event counts, one
line per output turn with its first-audio latency, mic window totals,
errors and closes, and the last 25 entries.

## 5. Fix loop

1. **Instrument** (§§1–4) if the pipeline does not exist yet.
2. **User tests** (or the lane re-runs the failing input) and
   describes the run.
3. **Read the log** around the failing `t`.
4. **Match** symptom → signature → fix (table below). No matching
   signature: add logging first, re-test, then fix.
5. **Fix one thing**, re-test, confirm the signature is gone in a
   fresh log.
6. **Write it down**: append a confirmed row under "Confirmed from
   sessions". If the fix changes how voice should be built, update
   `local-voice-features` too.

## Symptom → log signature → fix (estate rows)

| Symptom | Signature (log) | Fix |
| --- | --- | --- |
| Silence, but transcript/text appears | `env.play_state` or `audio.out.first.play_state` = `suspended` | Create and resume the playback context inside the user gesture; one context per session, not per turn |
| Assistant interrupts itself | speech detected while `phase` is `speaking`; input activity spikes only during playback; `audio.in.rms_max` rises with output | Echo. Confirm with headphones (if it stops, it is echo). Keep echo cancellation on, lower speaker volume, or gate mic sends while output plays |
| Choppy, stuttering playback | `audio.out.underruns` > 0, `drain_ms_max` high, `max_gap_ms` far above chunk length | Schedule a small lead (150–250 ms) before the first chunk; do not rebuild the audio context per turn |
| Crackle, wrong pitch or speed | negotiated rate ≠ buffer rate; odd `bytes` | One sample rate everywhere (capture, engine, player); even-byte alignment |
| Mic does nothing | `audio.in.rms_max` ≈ 0 in every window; `mic.ok.label` unexpected | Wrong device or OS permission; check `mic.ok.settings`, `label`, `mic_state` |
| Whisper job OOMs or crawls on primo | `engine.load.device` names the 8 GB card; load line shows the laptop GPU | Primo torch order ≠ nvidia-smi: the A6000 is torch `cuda:0`. Pin `CUDA_VISIBLE_DEVICES=0` and verify by device-name probe (TOOLS.md) |
| Kokoro fails at voice load | `error { where: "engine.load" }` from the ONNX session build | The Kokoro-82M ONNX pack ships raw float32 `.bin` where this `kokoro_onnx` build expects a pickled dict — build the dict at construction (pickle scoped to Kokoro construction) and shim speed/style shapes (estate record, 2026-11-29) |
| Qwen3-TTS design call crashes | TypeError on the design entry point in torori's lane | `generate_voice_design()` takes the design text as `instruct`, not `instruction` (estate record, 2026-11-13) |
| First words cut off (streaming leg) | `ws.open.ms` large; `audio.flush.chunks` at the buffer cap | Start capture before the socket, buffer early audio, raise the pre-open cap |
| Slow first audio | `audio.out.first` latency high; `engine.load.ms` dominates | Engine load is the cost: keep the engine resident across turns instead of loading per request |

## Grok-leg rows (DESIGNED-UNVERIFIED — apply only if the leg is activated)

The source's xAI-specific signatures, kept for the day the Grok leg
in `local-voice-features` §4 is activated by the Owner. Do not add a
signature here without confirming the event name in the xAI docs.

| Symptom | Signature | Fix |
| --- | --- | --- |
| Never connects, or closes at once | `ws.close` before `session.updated`; token hook failed | Mint a token per click (300 s), protocol `xai-client-secret.<token>`, `model` in URL; read the token route's status/upstream fields |
| No user transcript | no `conversation.item.input_audio_transcription.updated` | Set `audio.input.transcription.model` in `session.update` |
| Slow first word | first audio long after speech stopped, while `ws.open.ms` and token time are small | From the source, not checked against the xAI docs: lower the reasoning effort and shorten the instructions. If connect or token time is large, fix that first |
| User text appears after the reply | transcription `updated` `t` > `response.created` `t` | Create the user row on `input_audio_buffer.committed` (`item_id`), fill it on `updated` |

## Confirmed from sessions

Append after a fix is verified in a fresh log. Format:
`YYYY-MM-DD · symptom · signature · fix · file(s)`.

- 2026-11-29 · Kokoro synthesis failed at voice load · ONNX session
  build error · voice-pack `.bin` → pickled-dict construction + shape
  shims · primo Kokoro lane (estate record).
- 2026-11-13 · Qwen3-TTS pack generation crashed · TypeError on
  `generate_voice_design` · pass the design text as `instruct` ·
  `generate_qwen_pack.py`, primo.

## Rules

- Plan first; no edits before the user aligns on the change list.
- Never tokens, keys, or raw audio. Audio becomes byte counts.
- Dev only. The sink returns 404 in production unless `VOICE_LOG=1`.
  `.voice-logs/` is gitignored.
- Logging never throws into the voice path.
- Aggregate audio; never log per chunk.
- One change per re-test so the log tells you which fix worked.
- Diagnosis is file-only: never play audio aloud to test a fix.
