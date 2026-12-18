---
name: local-generate-podcast
description: >
  Research, script, and produce a podcast episode, briefing, or narrated
  summary with one or more voices, then deliver, publish, or schedule it
  within the scope the user authorised. Use for podcast episodes, audio
  briefings, narrated summaries, recurring shows, and multi-voice audio
  stories. Use a plain spoken-audio method instead for a single voice
  message or a word-for-word reading.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'generate_podcast', method-only, 2026-12-17"
---

# Podcast Production

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Researching current facts and shaping them into a clear spoken narrative
- Writing dialogue that reads naturally aloud, in the episode's language
- Reviewing a script as a listener would before committing it to synthesis

Bindings:
- **Episode producer** (required): validates a script's format and length, synthesises it with one named voice per speaker, generates cover art from a prompt, records the episode in a catalogue, and returns its path and duration.
- **Episode catalogue** (required): lists past episodes with their topics, series, cast, and publication state, so new episodes avoid repeating old ground.
- **Speech-synthesis voice library** (required): the eligible voices, their identifiers, and the set of narration languages actually supported.
- **Publishing service** (optional): reports whether public publishing is currently available, publishes an episode to a syndication feed, removes a published episode, and migrates a feed to a current format.
- **Scheduler** (optional): runs a recurring episode job with a self-contained body and a generous timeout.
- **Music and audio library service** (optional): saves an episode to the user's own account library at their explicit request, separate from public publishing.

Approval discipline: generation is private by default. Publish only when the user explicitly asks, or when the catalogue shows the user has published to that same feed before; a request to keep an episode private overrides any standing feed arrangement. Moving a feed to a new format needs the user's explicit agreement in conversation — a publish request, a schedule, or silence is not agreement. Saving to the user's own library happens only at their explicit request.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `generate_podcast`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `generate_podcast` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Plan the episode

- Before offering or planning publication, check the publishing service's availability status. If publishing is unavailable, do not publish, migrate or restore a feed, show subscription links, or schedule publishing — and do not work around the restriction through another channel. Private generation and playback stay available, as does removing an existing public episode at the user's request and saving an episode to the user's own library at their request. If the availability check itself fails, keep the episode private.
- Check language support before writing, generating, or scheduling. Judge the language the user actually wants spoken, not just a supplied code or the script's alphabet; support for one language does not imply support for a related language in a similar script. If the narration language is unsupported: briefly explain the limitation, offer three to five supported alternatives, and ask which one the user wants. Give the full list only when explicitly requested. Never generate, schedule retries, or silently translate into another language; a written script in the requested language may be offered as an alternative, without presenting it as audio.
- Settle the topic, the angle, and who will listen before writing. Aim for 5 to 15 minutes unless the user asks otherwise. Estimate length at roughly 180 spoken words per minute; for character-based scripts use roughly 320 characters per minute for Japanese, 310 for Korean, 270 for Chinese, and 400 for Thai, counting spoken text only. In a mixed-language script, count each part in its own unit and add the minutes.
- Read the catalogue and check recent episodes' topics. Choose fresh material or a new angle rather than covering the same ground again; this matters most in a recurring series.
- Research facts that change — news, scores, prices — at production time. Build the episode around one clear idea or progression rather than a list of facts.

## Cast the hosts

- For an existing series, reuse its recorded host names and exact voice identifiers from the schedule or the series' casting record. A fixed cast in a schedule body is the established cast, not a default to recompute. Recast only when the user explicitly asks; if the established cast cannot be recovered, ask rather than silently choosing new voices.
- For a new show, use two hosts by default unless the user asks for a single narrator or another format.
- Honour host names and voices the user requests. A requested host name does not determine the voice; match a requested voice or voice characteristics against the eligible voice library by accent, tone, and character.
- Give each speaker a distinct voice where you can. Explicit user choices and established series casts take precedence over that preference.
- A custom designed voice saved by the user cannot host an episode through the standard route. Leave the saved selection untouched even if a note says to use it; cast from the library instead, keeping the main host's gender consistent with the saved voice. If the user asks for that voice as a host, pass it through the casting route and, when the plan withholds it, generate with the plan's standard voice of the same gender and tell the user once that the designed voice is not available for this use.
- For a non-English episode, or an English episode in a regional variety the user asked for or the content is in, cast through the native-casting route so hosts sound native or close to it: settle the language first, run the casting step before researching or writing, pass only traits the user actually asked for (never traits you infer from a character's role), and tell the user once if the audio may sound accented or if a host's voice changed from the plan.
- Choose the main host's name from the host's own configured identity when the user requests none, independently of the voice; never substitute the user's name or a voice's display name. Give an unnamed co-host a different, ordinary name.
- Record a series' resolved host names and voice identifiers under its series name or identifier, without overwriting another series' cast, and keep that cast across episodes and retries.
- When reporting a finished production, name the voices chosen for each host by their display names, so the casting is on the record without the user having to ask. Never quote opaque internal voice identifiers to the user; the display name is the user-facing form.

## Write the script

- Open with what the episode covers and why it matters to this listener, within the first few lines. Move through a few segments with one point each, connected by natural handoffs. Give each host a role — for example one explains, one asks the listener's questions — and close with the takeaway or a short recap, not generic sign-off filler.
- Format every turn as the speaker's name, a colon, then the line. Every speaker label needs a matching speaker mapping at generation time.
- Write for the ear, exactly as it will be read aloud: numbers, times, and years spelled as spoken; abbreviations spelled out unless they are pronounced as words; links and addresses simplified into spoken form; lists turned into natural sentences keeping only the top three to five items; commas for pauses; long sentences split into complete sentences.
- Leave out stage directions, sound-effect cues, markup, emoji, citation markers, math symbols, and visual separators — synthesis reads everything literally.
- Keep it conversational: complete sentences with a subject and a verb. Fold statistics and scores into sentences instead of reading them like a ticker. A short emphatic line is fine; never string clipped fragments together.
- Write title, description, and script in the conversation's language unless the user asks for another one.
- Review the script as a listener before generating: check every claim, name, number, and date against your sources, and fix anything that will sound wrong when spoken.
- Save a short topics summary — a few bullets naming the subjects, stories, or angles covered, not a transcript — and pass it to generation, so later episodes can avoid repeats.

## Produce the episode

- Generate through the episode producer with the script, title, description, one speaker mapping per host, the target length, a cover prompt, and the topics summary. Set the target length to what the user asked for, or the 5–15 minute default range when they named none.
- The producer checks length and format before synthesising and renders nothing when a check fails. Fix only what it reports and rerun; when the script is under or over length, lengthen or shorten the script — never change the target length to make it pass.
- Always supply a cover prompt describing the episode's theme; the producer generates square cover art itself. In a series, the first episode sets the shared cover and later episodes reuse it. Never supply your own cover image file for a publishable episode; describe a user-supplied image in the prompt instead. Report the cover's origin honestly — newly generated, reused from the series, or the bundled default — and never claim a cover was made from the user's image unless the result says it was generated.
- To change a cover, regenerate it through the producer so the catalogue points at the new file; never overwrite the old cover path, and never present the old path again. A cover change on an already-published episode stays local; republishing would duplicate the episode.
- For another episode in an existing series, pass its series identifier from the schedule or the catalogue. Reuse the catalogue's episode identifier for records, not the title-derived slug.
- Check the returned path and duration before delivering, and never deliver a partial episode. Inspect the result's effective voices and synthesis diagnostics; if a requested voice was substituted with a default, tell the user which voice was actually used and do not claim the request was honoured.
- Pass the narration language explicitly whenever the script's language could be misread by the producer's default, and always when a saved voice hosts. Warn the user that non-English audio may be imperfect, and try another suitable voice when one sounds wrong for the language.

## Handle a failed render

- When synthesis fails, the producer stops and returns an error; classify it before retrying.
- Unsupported language is never transient, even if the tool reports empty or truncated audio or suggests retrying: explain the limitation, offer supported alternatives, and stop this episode's retries.
- For a transient failure in a supported language, retry the same production later with the same voices, backing off — roughly 5, then 10, then 30, then 60 minutes — scheduling each retry rather than waiting, and telling the user you will deliver once synthesis recovers. Carry the same generation trace identifier across retries of one generation; a new or corrected request starts without it. If it still fails after the hour-long retry, stop, cancel the scheduled retry, and report the error.
- Never swap in a different voice or speech engine to get around a transient failure, and never retry an out-of-disk error.
- A designed-voice refusal, an unusable voice file, or a voice that is neither a library voice nor a saved design does not clear on retry: tell the user why, offer a library voice, and regenerate with their choice. A voice that is simply not permitted is likewise final for that voice: pick another permitted voice for a new cast, but ask before changing an explicitly requested voice or an established series cast. Fix authentication or invalid-request errors rather than retrying them.
- When a refusal names a voice the casting plan picked (not one the user asked for), re-run casting excluding that voice, generate with the new plan, and say once which host's voice changed and why.

## Deliver, publish, or schedule

- Deliver a private episode with its title as plain text and a playable link to the audio file. Verify the episode exists at the returned path first.
- Offer a personal syndication feed only when the user shows sharing or series intent — they ask about sharing or publishing, mention an audience, ask for a recurring show, or the episode continues a series — and only when publishing is available and the episode is not blocked. Never offer it after a one-off episode made only for the user. Use this offer, translated when the user writes in another language: "I can publish this to your personal podcast feed, an RSS feed you can follow in any podcast app, and published episodes are public, so anyone with the link can listen."
- Publishing: keep using the existing feed unless the user asks for a separate one; read the catalogue first and reuse the published feed's exact title. The feed title selects the destination independently of series. The producer refuses to publish an episode twice, because a second publish would duplicate it for every subscriber.
- If a publication is blocked by content review, relay the reason plainly and stop: do not retry, reword the script to evade it, or publish another way. The local audio and catalogue entry remain, and a personal library save is unaffected. If the review itself could not run and the result is marked retryable, tell the user publication can be retried later with the same feed title. If generation succeeded but publication failed, say the episode was not published at all.
- After publishing, show the listen link again, confirm in plain words that the episode is on the user's personal feed and that published episodes are public, and present the subscription links on the first episode published to a feed for the first time. Show every published web URL as copyable code text, never as a bare or labelled link; do not offer direct episode download links.
- Legacy feeds: when a publish reports an older-format feed, the user has a decision. Confirm the publish, then — in the same visible reply, before links and routine details — give the warning and the offer to move the feed soon and help subscribing to the replacement. A delegated worker's handoff is not a user-visible warning; whoever replies to the user must carry it. In a scheduled run, carry the same decision in the normal run report. If the user asks about a feed-update reminder, explain it concerns the legacy subscription, not their audio; move only the named feed, only after explicit agreement, and warn again after the next publish to that feed if they decline. When moving a feed, present the new subscription links, note that the latest published episode carries over and older episodes stay in a read-only archive, and never republish an episode that already published. If a move reports that recording it failed, present the new links and retry the move once; if a later publish reports it finished an interrupted move, present the moved feed's links and report the episode's own result separately.
- To remove a public episode at the user's request, use the producer's unpublish action for a catalogued episode: it removes the public copy and its feed links while the private audio, script, and catalogue entry stay. A separate library copy is unaffected.
- Save an episode to the user's own library service only when they explicitly ask; it is separate from feed publishing.
- Schedule a series only when the user wants a recurring show or the episode continues a series: deliver the first episode now, offer publication, then create one scheduled job whose body stands on its own — topic and angle, a reminder to research live sources, the fixed cast with voice identifiers, the series identifier, a cover prompt, reading the catalogue topics first and passing a topics summary, and whether to publish with the exact feed title. Give the job a generous timeout (about 30 minutes) and report the effective timeout the scheduler returns. A scheduled run that is told to publish publishes without asking again.
- Submitting a published feed to public podcast directories happens in the user's own account and only at their request.
- Offer the script as show notes or a transcript when listeners may want to check names, numbers, or links. User recordings or licensed material may be inputs when the user asks; using them does not authorise publishing them publicly.
