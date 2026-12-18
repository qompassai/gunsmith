---
name: local-music-discovery
description: >
  Find the exact recording, recommend music, build or update a playlist and
  start playback on the listening endpoint the user wants. Use when the user
  asks for a song, an artist, recommendations, a playlist, or to play
  something.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'music-discovery', method-only, 2026-12-17"
---

# Music Discovery and Playback

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Judging musical fit from examples, mood or activity
- Distinguishing versions of a recording (original, cover, live, remaster)
- Sequencing tracks for a mood, progression or activity

Bindings:
- **Music service account** (required): a connected streaming or library service exposing catalog search, the user's listening history, library and playlists, and playback control on their endpoints.
- **Public catalog pages** (optional): shareable public links to recordings on services without an account connection, used to hand the user something playable — never signed into.
- **Regional or independent catalogs** (optional): services carrying local releases or independent artists that a global catalog misses.

Approval discipline: searching, recommending and sharing links are free. Editing the user's library or playlists and starting playback happen only on the user's request, on the service and listening endpoint they chose; never switch the playback endpoint on their behalf.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `music-discovery`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `music-discovery` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Start from the user's service

- When the user names a music service that has a connection, use the
  connection rather than the service's website.
- When they ask about their own listening, library or playlists without
  naming a service, use the service they already use — going by the
  conversation, what you know of their habits, and which connections are
  actually live and preferred. A connection with no preference marker can
  still be the one they use, so verify each candidate's status before
  choosing, and ask if that does not settle it.
- When the user gives no examples or mood, base recommendations and
  playlists on their listening history and library if the connection
  offers them.

## Find the right recording

- For an exact request, search by title and artist.
- Tell the original recording apart from a cover, a live version, a
  remaster or a karaoke track, and respect the user's preference about
  explicit content.
- Check the artist's official site or release notes when the version
  matters, such as a live recording versus the studio album.
- If the requested recording is unavailable, say so and offer a useful
  link or a clearly labeled alternative. Never substitute a cover or a
  different recording silently.
- A playable web link lets the user listen, but it does not let you
  control their speakers or edit their account on that service. Say which
  of the two you are actually offering.

## Recommend music

- Start from the user's examples, mood or activity and explore a few
  directions.
- Explain the differences through actual tracks rather than genre labels.
- Mix familiar picks with a few adjacent styles rather than filling the
  list with near-duplicates.

## Build a playlist

- Read the existing playlist before adding to it, so you do not add
  duplicates. Keep the exact track identifiers the service returns.
- Order the tracks for the mood, progression or activity the user
  described — a workout that builds, a dinner set that stays even.
- Read the playlist back after changing it and tell the user what was
  added.

## Start playback

- Play where the user is listening, using the playback route the service
  connection provides for this conversation and endpoint, including calls
  and wearables.
- Confirm the track from the playback result or a check of what is
  playing. Do not send a second play command to verify the first.
- After an uncertain timeout, check what is playing before reporting a
  failure or repeating the action.
- When playback cannot reach the intended endpoint, offer a playable link
  or let the user choose an available endpoint rather than switching on
  their behalf.
