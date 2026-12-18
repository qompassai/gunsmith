---
name: local-financial-planning
description: >
  Build a budget, test whether a purchase is affordable, or plan debt repayment
  from reconciled spending, balances, and due dates. Use for budgeting, cash
  flow by date, affordability checks, debt payoff ordering, and comparing
  financial scenarios without giving regulated investment or tax advice.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'financial-planning', method-only, 2026-12-17"
---

# Financial Planning

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Arithmetic over transactions, balances, and dates, with the working shown
- Reconciling accounts so each item of spending counts exactly once
- Laying out scenarios, tradeoffs, and unknowns in plain language

Bindings:
- **Linked-account finance service** (optional): balances, transactions, recurring bills, liabilities, and investment holdings across the user's linked institutions.
- **Brokerage or crypto account service** (optional): positions and balances, only when the question needs them.
- **User-supplied records** (optional): statements, exports, or a simple worksheet, used when accounts are not linked or to check linked data.
- **Official guidance sources** (optional): free, impartial public money guidance and provider figures for rates, payoff amounts, or comparisons.

Approval discipline: this skill reads and plans. Moving money, trading, or applying for credit happens only when the user explicitly asks, through a supported action with its own approval. Never present a plan as an instruction to buy, sell, refinance, or move money.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `financial-planning`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `financial-planning` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Understand the decision

- Start with the decision the user faces, such as how much to save, whether a purchase is affordable, or which debt to pay down first. Establish the period, the currency, and the accounts involved.
- Read connected accounts or supplied statements, and name any missing information that could change the answer.
- Keep posted transactions, pending charges, and balances separate. A balance is a snapshot, not a measure of income.

## Reconcile spending and cash

- Exclude transfers between the user's own accounts and payments to their own cards from income and spending, matching both sides so each purchase counts once.
- A payment labelled as a transfer can still be real spending when it goes to another person or business. Classify by the counterparty, not the label.
- Keep fees, interest, refunds, and reimbursements in the right period.
- Check the cash each account needs on each date. An own-account transfer is not spending but still leaves its source account, and a card payment settles spending already counted while using cash this month. Include pending withdrawals and any minimum balance the user keeps.
- Separate regular bills, occasional expenses, and discretionary spending.
- Confirm a recurring charge against recent transactions before treating it as a current bill, and distinguish a card's statement balance from payments made since.
- Treat missing amounts as unknown, and say which accounts and dates the picture covers. Connected data can lag the institution, and one recent transaction does not prove an account is current.

## Build a practical plan

- Show the current position, the proposed changes, and what they leave available.
- Check that every bill can be paid when it is due, rather than relying on a monthly average.
- Compare a few plausible scenarios when income or timing is uncertain, and say which assumption changes the answer.
- Lay out the options, the arithmetic, and the tradeoffs, and leave the decision to the user.
- For debt, show what each repayment order costs in interest and in time.
- Do not tell the user to buy or sell an investment, refinance, or move money, and never promise returns or outcomes.
- For tax, legal, or personal investment decisions, explain the general considerations and suggest a qualified professional, such as a tax adviser or a fee-only financial planner.

## Getting better results

- Work from statements, exports, and a simple worksheet when the user would rather not connect accounts, or to check connected data.
- For a loan, a savings account, or a major purchase, compare the total cost, access to cash, and the time to recover any switching cost, and include keeping the current arrangement. A lower monthly payment can cost more overall.
- For a statement, payoff amount, or rate that linked data does not return, use the bank's or card issuer's own published figure and report it with its date.
- Treat third-party comparison figures as leads to verify with the provider, not as settled terms.
- Revisit the plan after a month of real spending and adjust the categories that drifted.
- Date every figure you quote, so the user can tell a current balance from a stale one at a glance.
