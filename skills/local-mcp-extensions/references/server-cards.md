# Server Cards (ext-server-card, SEP-2127, experimental)

Source: the primary-source review of
`modelcontextprotocol/ext-server-card` recorded in the Apps
skill's `references/primary-sources.md` §7. Licence: Apache-2.0.
Status as found: experimental, tracking SEP-2127. Volume: one
`schema.ts` source of truth + generated schema + examples —
note-size, correctly a reference here, never a standalone skill.

## What a card is

A Server Card is the registry family's discovery format of
record for **remote** servers: a static JSON document —
recommended served at `GET <http-url>/server-card` — carrying
server identity, remote endpoints, and server-level extension
information.

## What a card deliberately omits

- **Primitive listings.** Tools, resources, and prompts are NOT
  in the card; a card is discovery metadata, not a catalogue.
  (Consequence already recorded in the Apps skill: an Apps
  surface never appears in a card beyond server-level extension
  information.)
- **Local-install metadata.** That belongs to the registry's
  `server.json`, a different document with a different owner.

## The estate boundary

Estate servers are local/stdio — the case cards explicitly do
not cover. Card *authoring* discipline is therefore the
registry T1 lane's, not this family's; this reference exists so
family lanes can cite the format's boundary correctly and so
the graduation trigger is named: cards get estate discipline
when an estate server is published for remote discovery, and
not before.

## Conformance

No scored or dedicated conformance scenarios exist for Server
Cards (SEP-1730: extensions are `not_scored`; this domain has
no scenario tree). The estate proof that substitutes, when a
card is first produced: validate the produced document against
the repo's generated schema, and check the two omission rules
above by inspection (no primitive listings, no local-install
metadata). Until an estate card exists, no proof is claimed.
