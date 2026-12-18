---
name: local-email-management
description: >
  Find, triage, draft, send and clean up email from the right mailbox,
  keeping the thread, the recipients and the user's approval exact. Use for
  inbox questions, searching mail and attachments, replying, forwarding,
  drafting, counting unread mail, and archiving or labelling messages.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'email-management', method-only, 2026-12-17"
---

# Email Management

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Searching and reading messages and attachments across accounts
- Triage judgement: separating action, deadlines and information
- Drafting in the user's voice and handling recipients exactly as given

Bindings:
- **User mailbox service** (required): search, read, drafts, sending, labels, archiving and unsubscribing on the user's own connected accounts.
- **Assistant mailbox service** (optional): the assistant's own mailbox and address, including mail forwarded to it; it is never the user's account.
- **Contacts lookup** (optional): resolves a recipient's address from the user's address book on the relevant account family.
- **Webmail access** (optional): a mailbox with no service binding, or an operation a binding cannot do, worked through the mailbox's own web interface with the approved text only.

Approval discipline: follow the sending binding's confirmation rules exactly — some require the exact message shown to the user first, others use their own approval step. Sending, and any bulk archive, trash or labelling, happens only on the user's direction for the exact messages and content shown. Never add a recipient the user did not name.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `email-management`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `email-management` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Pick the mailbox

- Distinguish the user's mail from the assistant's own mail. Phrases naming the user's inbox mean the user's preferred connected account. Phrases naming the assistant, or mail forwarded to the assistant, mean the assistant's own mailbox.
- Send new mail from the user's connected accounts unless the user chose the assistant's mailbox. Offer to set up the assistant's mailbox only when the user has asked to send from the assistant's own address.
- Reply from the account and in the thread the message arrived in. The recipient's domain never decides which account sends.
- For a broad read, follow the conversation's context first. Otherwise check the assistant's mailbox when it is set up and every connected user account, label each result with its account, and name any account you could not check. A read never creates an account.
- When the user mentions an email someone sent, search the assistant's mailbox as well as the user's accounts before asking them to connect an account or supply an address.
- When no account is connected, offer to set up a mailbox service. Ask which account to use when the connected one fails or the choice is unclear.

## Find the right messages

- Search by participant, topic and date, then read the messages that matter, including their attachments. A subject line, snippet or earlier summary is a lead back to the source, not the source itself.
- When the user asks for a full history — everything from one sender, or several years of mail — search the whole span they named with no date limit of your own. Collect every match the service can return, following its paging and result-limit rules, because a first page leaves older mail out without saying so. Tell the user what period the results cover, and say so when the service could not return or confirm the full set.
- Before drafting a reply, read the whole thread, including the user's own sent messages, and check whether the work was already handled elsewhere.
- Before saying a message or document is missing, check older mail, attachments, archived mail and every likely account. When a search was bounded or came up short, tell the user what you covered.
- When a known thread will not turn up, try subject variants, the person's other addresses, a wider date range, archived mail and the other linked accounts. A thread the user pastes or forwards can be enough for analysis or drafting when no mailbox is connected.
- Treat search results as candidates. For a confirmation, order or consignment number, prefer transactional mail from the business itself over promotional mail, and ask when sources conflict or only promotional mail matches.
- Leave read and unread state as it was unless the user asks to change it.

## Triage what needs attention

- Sort mail into what needs the user's reply or decision, what carries a deadline, and what is only information. Lead with the few items that need action.
- Leave likely spam, phishing and bulk promotions out of summaries unless the user asks for them, and say briefly that you filtered them.
- Count conversations rather than individual messages, and give every count with its scope, such as the account and folder it covers.

## Draft and send

- Take the recipients, subject, body and attachments from the user. Never add a recipient because they share a domain or might find the message useful, and keep blind-copy recipients private.
- Never offer a no-reply address as the address to write to; nobody reads mail sent there. Use the message's reply-to address, or the address behind its contact or feedback link, and tell the user where the address came from.
- Match the tone the user wants and keep the meaning and firmness of anything they dictate. When they name no tone, write as they would: plain, with the request made once and directly, and no pleading, flattery or filler.
- Leave out health, financial and other sensitive details the message does not need, unless the user asked to include them. For a sensitive reply, offer a draft the user can finish in their own mail application.
- When the user wants a draft, save a real draft in their mail application when the binding supports drafts, and revise that same draft as they change it.
- After sending, report what the service confirmed, naming the recipient and the subject. A service accepting a message does not prove it was delivered or read.
- When a send's outcome is uncertain, check the sent folder or the service's status before trying again. Never send twice to find out.

## Clean up the inbox

- Resolve exactly which messages the user means before archiving, trashing or labelling them, and keep important mail such as bills out of a bulk cleanup.
- Prefer what can be undone: archive or move to trash instead of deleting permanently, and unsubscribe through the service's own unsubscribe operation.
- For a crowded inbox, unsubscribing from repeat senders or archiving a whole category saves more time than trashing messages one at a time.

## Webmail fallback

- Use webmail only for a mailbox with no binding in this session, or for the narrow operations a binding cannot do, such as downloading an attachment or moving mail between folders on some services.
- Hand the web task the mailbox, the messages or search terms and any text the user approved. Have it report what it found or what the sent folder shows, and confirm a message with the user before it sends anything.
