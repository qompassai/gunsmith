---
name: local-voice-features
description: >-
  Add voice features to an estate app or surface — dictation
  (speech-to-text), read-aloud (text-to-speech), voice notes, and voice
  mode — on estate routes, local first. Route table: whisper STT for
  dictation and transcription, Kokoro and Phonon for utility read-aloud,
  Qwen3-TTS through torori for locked character voices (Aria discipline),
  the spoken-audio surface for conversational voice notes. The Grok
  realtime leg from the source plugin is carried as a designed,
  unverified route — the estate holds no xAI API key of record — and
  realtime duplex, streaming STT, and diarization are named gaps, never
  back-filled with a paid signup. Adapted from grok-voice (MIT) with the
  hosted xAI APIs replaced by local serving. Use when adding dictation,
  transcription, read-aloud, narration, or voice output, or when
  choosing a voice route. Trigger keywords: dictation, transcribe, STT,
  read aloud, TTS, voice mode, narration, voice route.
metadata:
  category: audio-voice
  content_label: sfw
---

# Voice Features — estate routes, local first

Add dictation, read-aloud, or voice output to an estate app or surface.
Every capability below names its route and its state. A capability with
no verified route is a **named gap** (§5): it is never silently dropped
and never back-filled with a new paid signup.

Provenance: adapted 2026-12-17 from `grok-voice` (Eric Zakariasson,
MIT, cursor/plugins) under the Owner's ruling of the same day. The
source's four skills (`add-voice`, `add-dictation`, `add-read-aloud`,
`debug-voice`) are built entirely on xAI's hosted voice APIs
(api.x.ai STT/TTS/realtime, Bearer `XAI_API_KEY`). The procedures and
UX discipline are kept; the hosted APIs are replaced by the estate
routes below. The debug loop lives in the sibling skill
`local-voice-debug`.

Second pass, 2026-12-17: rewritten takes from the same source at commit
21fd23b108e61ccfbc99f48a07a3168dbec8e052. MIT License, Copyright (c)
2026 Cursor. Lane record:
`~/.local/share/claude/skills-deep-pass-20261217/RECORD.md`.

## 1. Route table

| Capability | Estate route | State |
| --- | --- | --- |
| Dictation, transcription of files/recordings | whisper lane on primo (`local-chunked-transcription`) | LIVE — route of record |
| Read-aloud, narration, utility voice | Kokoro-82M (Apache-2.0, ONNX on primo, CPU) | LIVE — fixed preset voices only |
| Embedded / system voice (barks, prompts, readout) | Phonon-31m (Apache-2.0, Rust `ptts`, CPU) | LIVE — fixed catalog voices only |
| Character voice (designed + locked) | Qwen3-TTS via torori: VoiceDesign anchor, Base conditioning on the locked reference | CODE OF RECORD — verify the primo seat before a production run (seat restoration in flight at last check, 2026-12-17) |
| Conversational voice notes (agent → Owner) | spoken-audio surface (`spoken_audio` skill; `/opt/hatch/bin/tts` on hatch) | LIVE — files/voice notes, not duplex |
| Realtime speech-to-speech voice mode | Grok leg (§4) | DESIGNED-UNVERIFIED — no route of record |
| Streaming/interim STT, live captions | — | GAP G-2 |
| Speaker diarization | — | GAP G-3 |

Discipline that binds every route:

- **Local first.** A hosted route is used only where the table says no
  local route covers the capability, and only when its state is LIVE.
- **Character voice is Aria discipline** (`local-voice-pipeline`):
  synthetic anchors only, identity locked at the anchor, admission by
  the Owner's ear. No route in this skill clones a real person's voice.
- **Audio is files.** Nothing is played aloud on any device unless the
  Owner presses play or authorizes playback.
- **Keys never travel.** No API key in a client bundle, a chat message,
  or a log. (The source skills repeat this rule for xAI; it is estate
  law for every provider.)
- **Chatterbox is not an estate route** — rejected at the torori §8
  ear gate; it stays out unless the Owner reopens it. Do not propose
  it as a fallback.

## 2. Add dictation (speech → text)

Source procedure kept, engine substituted: the source wires a mic
button or file transcription to Grok STT (batch `POST /v1/stt`,
streaming `wss://api.x.ai/v1/stt`, word timestamps, diarization,
subtitles). The estate path is the whisper lane.

1. **Map the surface.** Where the mic button or upload lives, where
   the text lands (insert at cursor vs replace), and whether the input
   is a live mic, a recording, or an existing file/URL.
2. **Batch is the default** (the source's default too): record or take
   the file, transcribe whole, insert the text. One request, no
   socket, nothing leaves the estate.
   In a browser, record with `MediaRecorder` and check the type first:
   WebM/Opus where supported, else MP4. Its output is a container, so it
   suits whole-file transcription and is never raw frames for a stream.
   Decode it with ffmpeg on the estate side.
3. **Run the whisper lane** per `local-chunked-transcription`: bounded
   chunks for long media, resume without restarting. On primo, torch
   enumerates the A6000 as `cuda:0` — target it with
   `CUDA_VISIBLE_DEVICES=0` and verify with a device-name probe, never
   by nvidia-smi index (TOOLS.md trap).
4. **Timestamps and subtitles** come from whisper's segment/word
   timing: emit WebVTT/SRT from the same pass when the surface needs
   captions; do not re-run transcription to get them.
5. **Interim text while speaking is GAP G-2.** If the UX truly needs
   live captions, say so in the work record as an unmet requirement —
   do not wire the Grok streaming relay as if it were live (§4), and
   do not substitute a hosted STT signup. When a local streaming
   recognizer does land, keep three separate text states: committed
   (finished utterances), locked (chunk finals that will not change),
   and live (interim, may change). Append locked text; replacing it is
   what makes words vanish at an utterance boundary.
6. **Diarization is GAP G-3.** For meeting-shaped input, the estate
   answer today is one transcript, speakers unseparated; offer the
   `meeting_follow_up` skill's structure on top of the plain
   transcript rather than a diarized feed we do not have.
7. **Smoke:** transcribe a short known recording; check the text
   against the source by eye, check timestamps land inside the audio,
   and confirm no audio or transcript left the estate.

Icon convention (from the source, kept): the **microphone icon is
dictation**. Waveform is voice mode, speaker is read-aloud; never
borrow one for another.

## 3. Add read-aloud (text → speech)

Source procedure kept: the source wires a speaker button on replies to
Grok TTS (batch `POST /v1/tts`, streaming relay, built-in voices,
speech tags, word timestamps). The estate path is local synthesis to
files.

1. **Map the surface.** Where messages render, where per-message
   actions live, how the text stream ends. Render the speaker control
   only once the text is final — never speak a partial reply.
2. **Pick the engine by job, from the table:**
   - Utility read-aloud / narration scratch: **Kokoro** (fast, CPU,
     fixed voices; it cannot condition on a reference, so it is never
     a character voice).
   - Embedded/system voice in a shipped build: **Phonon** (small,
     streaming, Rust-native, publish-clear; fixed catalog only).
   - A named character speaking: **Qwen3-TTS via torori**, only with
     an admitted anchor (`local-voice-pipeline`); an unadmitted voice
     is a fresh admission, not a setting.
   - A voice note to the Owner from the agent: the **spoken-audio
     surface**, not an app engine.
3. **Prepare the text** (the source's text-prep rules, kept verbatim
   in effect): speak prose, not markup — headings to text, links to
   link text, inline code to the code, fenced blocks to a spoken
   omission line, tables to one sentence per row. Keep punctuation; it drives pacing. Strip
   delivery-steering tags that arrive inside content text; citations
   and bracketed notes survive. Strip only the engine's documented tag
   names, never every bracket. This step is a pure function: unit-test
   it with a fenced block, a table, a `[1]` citation, and a stray tag.
4. **Chunk and cache.** Split long text on paragraph, then sentence,
   then word boundaries; synthesize in order, preparing part N+1 while
   part N plays, or every boundary is an audible gap; cache by
   hash(text + voice + language + speed) — the same reply is replayed
   often. Kokoro's ONNX pack quirk is estate record: the voice pack
   ships raw float32 `.bin` where the build expects a pickled dict —
   if a Kokoro run fails at voice load, check that first
   (`local-voice-debug` carries the row).
5. **One utterance at a time** in any player UI: starting a new one
   stops the current one. Auto-speak is opt-in, off by default, and
   only after a user gesture. Keep player state (active message,
   loading or playing, last error) in one shared store, so every button
   agrees and errors have one place to show. In a browser, create the
   audio context synchronously in the click handler, before any
   `await`; Safari leaves a later one suspended. Release each blob URL
   when its audio ends. Safari reports an infinite duration for blob
   audio, so take the duration from the file.
6. **Smoke:** synthesize one short line file-only, verify duration and
   format, and confirm the file — not a speaker — is what was
   produced. The Owner's ear admits voices and batches (Tier 3);
   intelligibility QC is ASR round-trip where the lane defines it
   (`local-voice-pipeline`).

## 4. The Grok leg — designed, unverified

The source's centre of gravity is realtime speech-to-speech
(`wss://api.x.ai/v1/realtime?model=grok-voice-latest`, ephemeral
client secrets, server VAD, duplex PCM with barge-in). The estate
cannot run it today, and this skill does not pretend otherwise:

- **What the estate actually holds** (verified 2026-12-17): Azoth is
  xAI's hosted **Grok Bot agent product** — the Owner's consumer
  account in the Grok app. It is not a developer-console/API account;
  the account established no `XAI_API_KEY` and no API credits (record
  of 2026-10-12, re-confirmed 2026-11-02). Azoth is an agent, not an
  API backend: it cannot serve STT/TTS/realtime calls for an app.
  Its channel is also dormant — the tailnet peer `grok-bot`
  (100.126.7.93) was offline, last seen 16 days before the check, and
  the recorded primo comms files (`~/grok-inbox.md`,
  `~/grok-status.md`, `~/grok-reports/`) were absent at their recorded
  paths. Even the manual scout route needs the Owner's doorbell in
  the Grok app before anything moves.
- **What exists but is unverified:** a primo `pass` entry named
  `api/xai` (name verified; value never read by this lane) and a rose
  provider definition that references `XAI_API_KEY`. Neither
  establishes a live, credited console.x.ai key.
- **The design, kept ready:** if the Owner provisions or verifies a
  console.x.ai key (his act — key creation and any credit purchase are
  never the lane's), the source's wiring applies as written in
  `grok-voice` (cursor/plugins, MIT): server-held key, ephemeral
  tokens for browser/mobile clients, one `AudioContext` per session
  created inside the user gesture, ~150 ms playback lead, barge-in on
  `speech_started`, transcript rows created on commit and filled on
  update, and `/debug-voice` instrumentation before the first human
  test (estate form: `local-voice-debug`). Until that act, every
  artefact built from this section is labelled DESIGNED-UNVERIFIED.
- **The voice-mode UI, also DESIGNED-UNVERIFIED:** one primary
  composer button. An empty composer shows the waveform and starts
  voice mode; typed text shows send, and in voice mode goes into the
  live session; a streaming reply shows stop. While live, the same
  button animates by phase and ends the session on click. Honour
  `prefers-reduced-motion`. Status (connecting, listening, thinking,
  speaking) lives in the composer placeholder, with a screen-reader
  status beside it. The first human test is on headphones: on speakers
  the mic hears the reply and the model answers itself.
- **Key check for any hosted leg:** search the client bundle that a
  running server really serves, not only the source, for the key's
  environment name.
- **Azoth's own boundary stands:** it holds a no-adult-content line
  and approval-gated action review. Nothing in this skill routes
  around either.

## 5. Named gaps

- **G-1 — Realtime duplex voice mode.** No local route of record;
  Grok leg designed-unverified (§4). Queued-not-live, not a route:
  the rose audio-serving amendment (2026-11-17) queues llama.cpp
  audio models into rose (ZONOS3-Mini TTS, Higgs Audio v3 STT,
  VibeVoice-ASR); its landing is unverified, so it changes nothing
  above until a record says it landed.
- **G-2 — Streaming/interim STT and live captions.** Whisper lane is
  batch/chunked. No local streaming recognizer of record.
- **G-3 — Diarization.** No local route of record; Grok STT's
  `diarize=true` sits behind the same unverified key.
- **G-4 — Hosted voice catalogue and speech-tag markup.** Grok's 28
  built-in voices, console custom voices, and inline tags
  (`[laugh]`, `<whisper>`, …) have no local equivalent. The partial
  local analogue for delivery direction is Qwen3-TTS design/conditioning
  text (torori) — direction by prompt, not by tag.
- **G-5 — Word-level TTS timestamps / karaoke timing.** Grok TTS
  `with_timestamps` has no local equivalent of record; read-aloud
  timing needs are met from file duration and chunk boundaries.

## 6. Out of scope

- Building or admitting a character voice (that is
  `local-voice-pipeline`), long-form voiced scenes
  (`local-voiced-long-form-scenes`), and NSFW vocalization staging
  (`local-nsfw-vocalization`) — this skill wires features and routes;
  those own the performances.
- Creating provider accounts, API keys, or credit purchases — the
  Owner's acts, always.
- Inventing endpoints, model ids, or event names for any provider.
