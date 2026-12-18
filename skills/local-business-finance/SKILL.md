---
name: local-business-finance
description: >
  Bookkeeping and invoicing: reconcile ledger, payment processor and bank
  records, explain differences, and create, send and chase invoices safely.
  Use for company reports, receivables, reconciliation questions, draft or
  live invoices, payment reminders, refunds and payout checks.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'business-finance', method-only, 2026-12-17"
---

# Bookkeeping and Invoicing

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reasoning over financial records and matching amounts across sources
- Drafting invoices, reminders and reconciliation summaries
- Reading reports and stating their period, method and coverage accurately

Bindings:
- **Accounting ledger** (required for book work): company reports, receivables ageing, invoices, estimates and payment links for one company.
- **Payment processor** (optional): charges, payouts, fees, refunds, disputes, invoices and subscriptions on a merchant account.
- **Business bank** (optional): balances, transactions and statements for the business accounts.
- **Spreadsheet workspace** (optional): a worksheet for reconciliation working papers or an exported ledger.
- **Web access to the business's own finance sites** (optional): reports, exports or statements a binding does not provide, used only on the business's existing accounts.

Approval discipline: creating, sending, reminding, charging and refunding are separate actions. Show each action's exact recipient and content first and proceed only with the user's agreement for that action. Creating a missing customer or product also needs the user's agreement. Never post a balancing entry to hide an unexplained difference.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `business-finance`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `business-finance` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Establish the records

- Identify the company, the currency, the accounting period and whether the books use cash or accrual accounting.
- When a broad question leaves any of those open, ask for them together in one message rather than guessing one at a time.
- Find the records that govern each figure: the ledger, the invoices, the payment processor and the bank.
- Remember that one sale can appear three times — as a card charge, as a processor payout and as a bank deposit — and that these are views of the same event, not three sales.

## Reconcile the amounts

- Match records by identifier, amount, currency and date.
- Account for fees, refunds, tax and settlement delays before comparing gross sales with net deposits.
- Use one reporting period and one time zone throughout a reconciliation.
- Check that every report actually covers the requested period and accounting method before quoting it, and name any incomplete or paginated coverage.
- Keep unmatched items visible, and say what would resolve each one.
- Use bank statements, processor exports and invoice documents to fill gaps or to check the ledger independently.
- Compare any proposed correction with the original record before posting it.
- Prepare a reconciliation worksheet when that answers the need without changing live records.

## Invoice and collect

- Before creating an invoice, verify the customer, the line items, the unit prices, the tax treatment, the due date and the payment terms.
- Learn the application's document states before creating anything. Some applications make an invoice live the moment it is created, so for a draft-only request use a real draft state, or prepare the invoice outside the books.
- Prepare a draft invoice outside the live records when that answers the need without changing them.
- After an uncertain response from a finance service, read the record back instead of trying the action again, so you never create a duplicate.
- For overdue payments, start from the receivables ageing summary and send reminders only to the customers the user picks.
- Report the status of each invoice plainly: created, sent, paid or still processing.

## Report the result

- Return the reconciled totals, the unresolved differences and links to the records behind them.
- State which period and method each total rests on, and flag anything the coverage did not include.
- Report what the books show.
- Leave tax, legal, compliance and collections decisions to the user and their accountant.
- Suggest an accountant's review for tax treatment or year-end adjustments.
