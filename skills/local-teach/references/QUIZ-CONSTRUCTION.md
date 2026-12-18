# Quiz Construction

Quizzes exist to build storage strength — durable, retrievable
knowledge — and to expose the exact place a mental model is wrong.
A quiz that can be passed by reading its formatting instead of knowing
its content does neither. This file is the estate's construction
standard for every quiz, flashcard set, and self-check the teach
workflow produces.

The anti-leak rule originates in Matt Pocock's `teach` skill (see
`ATTRIBUTION.md` in this directory); the rest is estate practice.

## The anti-leak rule (absolute)

**Every answer option in a question is the same length and the same
format.** Same number of words; same number of characters as closely
as wording allows; same punctuation pattern; same grammatical shape.

- If the correct answer is "because the borrow checker rejects the
  alias", no distractor may be a bare "yes" or a three-word shrug.
  Pad or trim distractors until a reader who knows nothing cannot
  rank the options by appearance.
- No option may be longer, more detailed, more technical, or more
  hedged than the others. Detail is the classic leak: the option that
  explains itself is the option that is right, and learners learn to
  pick it without learning anything.
- Correct answers are distributed evenly across positions (A/B/C/D).
  Never let position correlate with correctness across a set.
- "All of the above", "none of the above", and joke options are
  banned. Each one leaks structure and tests test-taking, not the
  topic.

Before presenting any quiz, re-read the options with the answers
hidden and ask: could I guess the key from shape alone? If yes,
rebuild the question.

## Mechanism-level questions

The Owner learns at the mechanism level. Quiz to that standard:

- Ask _why_ and _what breaks_, not _what is it called_. "What happens
  to the second borrow, and why does the compiler reject it" tests a
  model; "what is a borrow" tests a glossary. Glossary recall belongs
  in flashcards, and even there the prompt is term → mechanism, not
  term → definition.
- Distractors are plausible misconceptions, ideally ones the Owner has
  actually voiced or that the corrected-misconception records predict.
  A distractor nobody would pick tests nothing.
- Prefer questions whose wrong answers are diagnostic: each distractor
  maps to a specific wrong model, so the answer he picks names the
  misconception for you. Record it; it becomes a learning record when
  corrected.

## Forms

Hardest last, following the estate's drill pattern:

1. **Flashcards** — term or situation → mechanism, answered from
   memory before revealing.
2. **Multiple choice** — built under the anti-leak rule above, with
   an answer key that explains *why each distractor is wrong*, not
   only why the key is right.
3. **Short answer / worked exercise** — a small real task in the real
   tool (write the query, review the snippet, predict the output),
   graded against the mechanism.

## Feedback

Grade against the mechanism, and name the exact misconception when an
answer is wrong — "you treated the cache as write-through; it is
write-back, so the read you predicted as stale is actually fresh."
Feedback pairs that specific correction with the standing expectation
that he can reach the standard. Weak spots found here feed the next
session's warm-up and, once corrected, its learning records.

## Retention mechanics

- **Retrieval first.** Always answer from memory before looking
  anything up; the effort is the mechanism that builds storage.
- **Spacing.** Re-ask the questions a topic got wrong in later
  sessions, at growing intervals. A question answered right once is
  fluency; answered right after a gap, it is storage.
- **Interleaving.** In practice sets (not in first teaching), mix
  questions from related topics so choosing the right model is part
  of the exercise.
