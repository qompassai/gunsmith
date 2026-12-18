---
name: local-mortgage-comparison
description: >
  Compare home-loan offers on the same assumptions, with rate, APR, fees and
  monthly cost side by side, then follow through on the user's chosen next
  step. Use when the user is comparing mortgages, lenders, refinance offers
  or loan estimates.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'mortgage-comparison', method-only, 2026-12-17"
---

# Mortgage Comparison

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Arithmetic on loan figures: payments, break-even points, total cost
- Reading lender disclosure documents and extracting comparable fields
- Explaining tradeoffs in plain language without overstating certainty

Bindings:
- **Lender rate and quote source** (required): lenders' published rates and quote routes, whether lender websites or a rate-comparison service, returning rate, APR, points and fees with the date quoted.
- **Financial picture source** (optional): the user's income, savings and debts, where a connected finance service exposes them, to ground affordability.
- **Calendar** (optional): records a confirmed call with a lender.
- **Benchmark rate source** (optional): a published weekly survey of average mortgage rates, used as a sanity check on quotes.

Approval discipline: comparing and explaining are free. Sharing the user's financial or contact details with a lender, requesting a pre-approval, or booking a call happens only within the exact task the user asked for, and each lender's conversation stays separate unless the user agrees to share across lenders.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `mortgage-comparison`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `mortgage-comparison` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Set up a fair comparison

- Use the purchase price, down payment, loan purpose, term and rate type
  the user supplied, and keep missing figures explicit.
- An advertised rate is not a personalized quote, and a calculator result
  is not an approval. Say so when presenting either.
- Compare offers on the same loan amount, term, rate type, points and lock
  period, recording when each quote was given and what it assumes.
- For an adjustable rate, note the initial period, the reset rules and the
  caps.
- Explain any difference in assumptions before ranking the offers.
- Give every lender's quote route the same price, down payment, term and
  credit range, and record the rate, APR, points and fees with the date
  they were quoted.

## Explain cost and tradeoffs

- Show the interest rate and APR beside lender fees, points, closing costs
  and the cash needed at closing.
- Separate principal and interest from property tax, insurance, mortgage
  insurance and association fees, and label every estimate as an estimate.
- Weigh upfront cost against how long the user expects to keep the loan,
  and calculate when a lower payment recovers extra points or fees.
- Include prepayment terms and when the rate lock expires.
- In the US, compare lenders' standard loan estimate forms, which make
  fees and payments comparable. Elsewhere, compare what local lenders must
  disclose — for example a UK illustration with its early repayment charges
  and follow-on rate, or the prepayment penalties and term in Canada.
- Present a small comparison of the strongest offers and the tradeoffs
  that matter to this borrower.

## Follow through

- Request an explanation, a written estimate, a pre-approval or a call
  with a banker, according to what the user wants — no more than that.
- Share financial and contact details only within that task, and keep each
  lender's conversation separate unless the user agrees to share.
- Confirm what the lender actually completed. A conversation or a start
  receipt does not establish an approval, a locked rate or a booked call.
- Record a confirmed lender call in the calendar when the user wants it
  recorded, and hand over to a home-search workflow when the financing is
  part of choosing a property.

## Alternatives for better results

- Compare a mix of lenders: a large national lender, the user's own bank
  and a local credit union. Existing-customer discounts can help, but
  check the complete terms.
- Show the preferred lender a competing written estimate and ask whether
  it will match the rate or the fees.
- A mortgage broker can search more lenders; ask how the broker is paid
  and which lenders the comparison covers before relying on it.
- Check quotes against a published benchmark of average rates so an
  outlier quote is spotted before it drives a decision.
