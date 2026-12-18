---
name: local-file-hosting
description: >
  Put a file where the right people can open it and return a safe link, with or
  without a storage account. Use for sharing a file, choosing a host, public or
  named-person links, expiry, large one-time transfers, and verifying that a
  shared link actually opens for its recipients.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'file-hosting', method-only, 2026-12-17"
---

# File Hosting

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over audience, sensitivity, lifetime, and size for a file
- Reading local files and checking their size and version before upload
- Verifying an uploaded copy and the access settings on its link

Bindings:
- **Built-in short-lived storage** (optional): uploads a file and returns a link anyone holding it can open, expiring within a short stated window, with early deletion supported.
- **Storage account** (optional): the user's own lasting cloud storage, with sharing to named people or by link and collaborative editing.
- **No-registration transfer service** (optional): an established service that sends one large file once, without the sender holding an account.
- **Web access** (optional): reaching a storage service that has no direct binding, granted only the file being shared.

Approval discipline: uploading to a service the user has not named or already approved needs their approval first, as does making a file public or widening who can open it. A firm service choice by the user is followed without suggesting alternatives.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `file-hosting`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `file-hosting` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Choose where the file goes

- Work out who needs the file, for how long, and whether they will edit it. If only the user needs it, a direct file link or a download from their own library is enough; no external host is needed.
- Use the service and account the user named or already approved, and do not suggest alternatives to a firm choice.
- For a quick public link with no service chosen, use the host's built-in short-lived storage when available. Its link opens for anyone who has it and expires within its stated window; ask for a shorter lifetime when something will fetch the file only once, and delete the link early when it is no longer needed.
- To publish several files that way, upload them in one batch so one approval covers them all and each file gets its own link. Do not upload them one at a time or pack them into an archive just to save approvals.
- When the file must last longer, reach only named people, be edited together, or exceed the built-in storage size limit, recommend a storage account the user has and ask before uploading.
- On a confidential or isolated host, a public link may be impossible. Explain that, and let the user decide whether a copy may leave that environment.
- To publish a page or app you built, share it through the host's page-sharing route rather than as a hosted file.

## Keep files away from risky hosts

- Never pick an anonymous file host yourself, and never try another host after one refuses.
- Choose established services with clear ownership, privacy terms, and access controls. A sensitive file needs a destination fit for that data, shared only with the intended people.

## When the user has no account

- Start with the built-in short-lived storage. When its limits do not fit, an established no-registration transfer service can send a file. Check its current size limit, expiry, and verification steps before relying on it.
- Keep the sender's needs apart from the recipient's. Recipients can often open links from major storage services without an account, but the sender still needs one to upload.
- A temporary transfer does not meet a request for lasting storage. Say plainly when a link will stop working.

## Match access to the audience

- Keep a stored copy private unless the user wants it shared. Share with named people directly, give edit rights only when asked, and check what the destination folder already shares.
- Anyone can forward a link that opens for anyone. Say so, and set an expiry or a password when the service supports one.
- Clarify the audience before changing access when the choice would expose the file. Never make a file public just to get past an access error.

## Upload, verify, and hand over

- Confirm the file, its version, and the destination. Check the size against the service's limits, keep the original, and replace an existing remote file only when that is the request. Put several files in one folder or archive with clear names.
- Wait for the upload to finish, then check the remote name, size, and location. Open a preview or a downloaded copy when conversion could have changed the content.
- After a timeout, look for the uploaded file before trying again. When you cannot tell whether it arrived, do not retry.
- Use the link the service returns, never one you constructed. Check its permissions, and open it as the recipient would when you can, because the owner's view does not prove others can open it.
- Return the link with who can open it and when it expires. If the upload or the check failed, keep the file and say what remains undone.

## Getting better results

- For a small file going to one person, attaching it to an email or message is often simpler than a link.
- For ongoing work, share one folder rather than many separate links, so everyone sees the same latest copy.
- For a sensitive file, prefer access for named people with an expiry over a link anyone could forward.
