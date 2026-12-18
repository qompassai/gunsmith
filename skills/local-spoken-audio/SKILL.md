---
name: local-spoken-audio
description: >
  Send the user a voice note or voice message, narrate text for a document
  or a scheduled task, or read supplied text aloud as an audio file. Use
  for short single-voice or dialogue readings. Not for transcribing a
  recording, a live voice conversation, or a researched multi-voice
  episode intended for publication.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'spoken-audio', method-only, 2026-12-17"
---

# Spoken Audio

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Composing natural spoken text, free of markup, citation markers and attachment syntax
- Checking the language of a text sentence by sentence, including text in a related script or in transliteration
- Verifying that a finished audio file exists, is complete, and holds the intended words

Bindings:
- **Speech synthesis service** (required): turn text into an audio file in one call per message or script, offer a catalogue of voices with language, accent and tone labels, accept a language setting, support one voice for a plain message and distinct labelled voices per speaker for a script, and report the output path, size and any voice substitution it made.
- **Supported-language list** (required): the authoritative set of languages the synthesis service can speak, checked before every render.
- **Audio delivery route** (required): attach the finished file to the user's conversation, or pass it through a document's or scheduled task's own output steps.
- **Transcription method** (optional): turn an existing recording into text, which is a different task from this skill.
- **Podcast production method** (optional): research, script and publish a multi-voice episode, which is a different task from this skill.

Approval discipline: making an audio file does not publish it or authorise sending it to anyone else; delivery beyond the user needs its own approval. Never silently translate, transliterate or drop part of a text to make it synthesisable — each of those is the user's choice.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `spoken-audio`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `spoken-audio` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Decide what to make

- To turn an existing recording into text, use the transcription method instead.
- A live spoken back-and-forth is a voice conversation the user starts themselves; this skill does not run one, so do not use it to answer during one.
- For a researched episode, a recurring briefing, an audio story or drama with several characters, or anything published as a series, use the podcast production method. A short story read in one voice stays here.
- This skill covers a voice note or message to the user, narration for a document or scheduled task, and a word-for-word reading of supplied text. For a long document, ask whether the user wants every word read or a spoken summary.

## Prepare the words

- Establish what should be said, the language, and any voice preference, from the request and the conversation.
- For a message you compose, write natural speech. Keep markup, citation markers and attachment syntax out of the spoken text, and write numbers, times and abbreviations as they should sound. Put links and citations in the written message that carries the audio, and add a transcript there when the listener may need to search, copy or check exact details, or when the user asks for one.
- For a verbatim reading, keep the supplied text exactly as given.

## Check the language before synthesis

- Check the language of the words against the supported-language list before synthesising. Judge the language itself, not the language setting or the alphabet: support for one language does not cover a different language written in a related script, and a language written in Latin letters is still itself.
- If the words, or any sentence of them, are in an unsupported language, do not call synthesis with them, schedule retries, or silently translate. Briefly say that voice notes do not support that language yet, and let the user choose: the words as text, a translation into a supported language, or, for mixed text, a voice note of only the supported sentences.
- In mixed-language text a render stops at the first unsupported sentence, but the other sentences can still be spoken. When the user picks that option, render the supported sentences in one call, without the unsupported ones.

## Choose a voice

- Use the user's own speaking voice or saved preference by default, unless they ask for another voice. Never refer to an internal voice identifier when talking to the user; use its name or description, and only when asked.
- For a named voice, require exactly one match; ask when a name is ambiguous. Search the catalogue by the user's own words for accent or tone requests, and if an accent filter returns nothing, drop the filter and search on the accent words.
- Give every other speaker in a script a voice no other speaker uses, unless the user asks for the same voice. If a substitution gives two speakers the same voice and synthesis fails for that reason, ask the user to choose another voice.
- Check any substitution the service reports. If the user requested a particular voice and a default was used instead, tell them which voice was actually used, once. Do not offer designed or saved voices the service cannot actually speak.
- Set the language setting to the text's language; locale forms resolve to their base language. Quality varies by voice and language, so listen to the output when the task calls for a polished result. When the text is not in the user's primary language, say the voice may sound imperfect and offer to try another voice.

## Generate and check the audio

- Render a message or script in one synthesis call, not one call per line. Use one voice for a plain message, or labelled voices per speaker when roles help the listener follow a dialogue. For long text, let the service split at sentence boundaries into its own chunks.
- Save each render under a new, descriptive file name. Never reuse the name of a file an earlier message attached, because a new render at that path replaces the audio that message plays.
- A failed render leaves no finished file and keeps any earlier file at its path; a successful one replaces the file at its own path. Keep a failed or partial render apart from the finished file, and never deliver it as finished.
- Check that synthesis finished and the file holds the intended words. Listen when pronunciation, pacing or polish matters. Use the path the service returns, and keep internal trace identifiers out of the conversation.

## Handle a failure

- Correct input errors before another attempt. Report an authentication failure or an uncorrectable request error at once, without retrying.
- An error stating it does not clear on retry is final, including a refusal of the text's language. Stop at the first one: do not synthesise the remaining lines, change the voice, or schedule retries. Tell the user and offer the language choices above.
- One refusal form is not final on its own: when one engine refused the language and another failed without a reason, check the words. If any sentence is unsupported, treat it as a final refusal; if all are supported, follow the error's voice and retry guidance.
- A message about empty, truncated or cut-off audio does not override a known unsupported language.
- An error saying the audio stopped partway is not transient; retrying the same text fails the same way. For long text, split it and render again.
- An out-of-disk error is not transient either; do not retry it or schedule retries for it.
- For a genuinely transient failure with valid voice choices, retain the exact request and retry on a bounded, widening schedule — roughly five minutes, ten minutes, thirty minutes, then one hour — keeping the conversation available while waiting. Do not hide the failure by changing voice, engine or endpoint. After the final attempt, cancel the retry work and report the outcome.
- When deliberately comparing voices, change the sample text so caching cannot obscure which voice was used.

## Deliver it

- Attach the finished file in the conversation on its own line, using its workspace path.
- For a document or scheduled task, pass the file through that task's own output and delivery steps.
