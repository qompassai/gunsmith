---
name: local-verify-current-state
description: >-
  Verify current state before deciding: check the remote tip, the
  local checkout, and the live machine or service directly, rather
  than trusting an implementer log, a finish-up record, or an earlier
  session note. Use before calling a machine, tunnel or service down
  on a heartbeat or probe failure, and name the exact leg that failed.
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Verify Current State Before Deciding

## Refresh the source of truth

- Check the remote tip directly for every repo a board item names, using a live remote read or a fresh fetch followed by a log of the fetched tip, before stating that work is open, landed or ready to land.

- Compare the local checkout HEAD and dirty state with that remote tip, and treat the primo checkout as the source of truth when a sandbox checkout and primo disagree.

- Check the live machine or live service state for deployed and installed claims rather than trusting an implementer log, a finish-up record or an earlier session note.

- Recheck any claim that rests on a checkout or log older than the current session, because a stale checkout or log produces a confident and wrong board.

## Name the leg that failed before calling a machine down

- Treat a heartbeat or probe failure as evidence about that probe path only, and state which path it tests, such as a fresh connection that deliberately bypasses an established or multiplexed session, before drawing any conclusion about the host.

- Test an independent leg before reporting a host down, such as the normal established connection path, the host uptime and boot time through any path that answers, or a second service on the same host. Report the host as up and name the failing leg when any independent leg answers.

- Keep host, tunnel or transport, new connection handshake, individual service, and wedged device or process as separate findings with separate cures and urgency. Merge two of them into one cause only on evidence that links them, and say plainly when no causal claim is established.

- Read a continuing probe failure after that check as the named leg still being broken, not as fresh evidence that the host went down, and resume or reroute parked work through a leg that works instead of leaving it parked on the broken one.

- Report a probe that could not run as blocked with its blocker named. Never convert a failed probe into an absent payload, a clean run, or a down host.

## Probe the exact installed artifact

- Probe the exact binary path a claim relies on before citing its behaviour, and record its own version report plus its build time or file hash beside the claim.

- Compare that probe against the source tip and the date of the fix the claim is about, and treat an installed binary older than that fix as evidence about the old build only.

- Rebuild or reinstall and probe again before presenting a census, a tool count or a capability claim when the installed artifact predates the source change, rather than reporting the stale binary as the current system.

- Check that a named file or directory path still exists at the exact path a summary gives before repeating the path, and correct the summary when the live path differs.

## Recount from the primary list

- Recount any total, resolved count or keeper count from the primary enumeration itself before presenting it, and make the claimed total equal the enumerated total.

- Count an item as resolved or closed only when that item carries its own evidence handle, such as a run log, a decompile output or a landed commit, and name every item that lacks one as still open.

- Present the reconciled tally in the form resolved out of total with the open items named, instead of presenting a summary note that says all items are resolved.

- Re-derive a status summary from its primary sources before presenting it in a morning report or a board, covering version numbers, tool counts, push state and landed artifacts, and re-hash a frozen or landed artifact rather than trusting the earlier hash note.

## Date and source every claim

- Attach the checked handle to each board item as you present it, such as the exact commit SHA, the remote name or the machine check that proved it.

- Mark an item unverified and leave it off the decision list when the fresh check cannot run, instead of presenting the stale reading as current.

- Correct the board in the same message when a fresh check contradicts what you were about to present, and name the stale source that misled the earlier reading.

## Stop on a moved remote

- Distinguish a remote that moved forward cleanly from one that moved incompatibly, and rebase or fast forward only in the clean case after verifying the result matches the intended content.

- Stop, name the collision and lay out the options when the move is incompatible, rather than asking the user to choose from a board built on the old state.

- Confirm that work presented as still open has not already landed under a different commit or branch name by searching the current history for the same files and change before re-raising it.

## Present only live forks

- Build one consolidated numbered board that contains only items the fresh checks prove still need the user, each with a recommendation and its costs.

- Leave closed and already landed items off the board, and report them only as verified completions when they are worth mentioning at all.

- Keep the report short and in chat, and state plainly when a delay or a stale reading was on the agent side of the house.

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Alternatives for better results

- Prove a disputed checkout lossless by comparing file hashes against the trusted machine copy when history alone cannot settle whether work was lost.

- Ask the user to investigate only when the fresh checks leave a genuine fork, and name exactly what the checks could not settle.
