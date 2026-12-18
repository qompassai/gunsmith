# Tiger Style HTML — Reference Document and Repository Layout

Detail file for `TIGER_STYLE_HTML.md`. Open when building a page from a
worked example or laying out a site repository. The rules themselves live
in the main guide; this file holds the long example that proves them.

## Reference document

A complete page for a small internal tool — a parts-tray inventory —
exercising the contract end to end: one of each landmark, a data table, a
real form, a native disclosure and dialog, media with its absence
discipline, and no script beyond the dialog-opener hook. Declared budgets: under 6 KB of HTML,
under 120 DOM nodes, zero subresources beyond the one photograph. Heading
outline: a single `h1`, one `h2` per `section`, no skips.

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Tray inventory — Field Tools</title>
  <meta name="description"
        content="Parts-tray inventory and check-out for the field crew.">
</head>
<body>
  <a href="#main">Skip to main content</a>

  <header>
    <p>Field Tools</p>
    <nav aria-label="Primary">
      <ul>
        <li><a href="/inventory" aria-current="page">Inventory</a></li>
        <li><a href="/check-out">Check out</a></li>
        <li><a href="/returns">Returns</a></li>
      </ul>
    </nav>
  </header>

  <main id="main">
    <h1>Parts-tray inventory</h1>
    <p>Availability as of
      <time datetime="2026-10-14">October 14, 2026</time>. Quantities are
      generated from the same count as the table below.</p>

    <figure>
      <img src="/img/tray-24.jpg" width="800" height="450"
           alt="A 24-slot parts tray with the lid open, showing twelve
                occupied slots in the left bank."
           decoding="async">
      <figcaption>The standard 24-slot tray, left bank loaded.</figcaption>
    </figure>

    <section aria-labelledby="stock-heading">
      <h2 id="stock-heading">Current stock</h2>
      <table>
        <caption>Trays by type and location</caption>
        <thead>
          <tr>
            <th scope="col">Tray</th>
            <th scope="col">Capacity</th>
            <th scope="col">Location</th>
            <th scope="col">Available</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <th scope="row">Tray 24</th>
            <td>24 slots</td>
            <td>Depot shelf C</td>
            <td>7</td>
          </tr>
          <tr>
            <th scope="row">Tray 48</th>
            <td>48 slots</td>
            <td>Van 2</td>
            <td>2</td>
          </tr>
        </tbody>
      </table>
    </section>

    <section aria-labelledby="reserve-heading">
      <h2 id="reserve-heading">Reserve a tray</h2>
      <!-- POST: a reservation mutates stock. Hints below; the server
           revalidates every field. -->
      <form method="post" action="/api/reservations">
        <fieldset>
          <legend>Reservation details</legend>
          <p>
            <label for="tech-name">Technician name (required)</label>
            <input id="tech-name" name="tech_name" type="text"
                   autocomplete="name" required maxlength="80">
          </p>
          <p>
            <label for="tray-type">Tray type</label>
            <select id="tray-type" name="tray_type" required>
              <option value="">Choose a tray…</option>
              <option value="24">Tray 24</option>
              <option value="48">Tray 48</option>
            </select>
          </p>
          <p>
            <label for="pickup-date">Pickup date</label>
            <input id="pickup-date" name="pickup_date" type="date" required>
          </p>
        </fieldset>
        <p><button type="submit">Reserve tray</button></p>
      </form>
    </section>

    <section aria-labelledby="policy-heading">
      <h2 id="policy-heading">Loan policy</h2>
      <details>
        <summary>How long can a tray stay out?</summary>
        <p>Fourteen days. After that the tray is recalled to the depot
           and its contents are re-inventoried.</p>
      </details>
      <p>
        <button type="button" data-open-dialog="recall-dialog">
          What happens on a recall?
        </button>
      </p>
      <dialog id="recall-dialog" aria-labelledby="recall-heading">
        <h3 id="recall-heading">Recall procedure</h3>
        <p>The depot emails the technician of record; the tray returns
           within two working days, contents intact.</p>
        <form method="dialog">
          <button value="close">Close</button>
        </form>
      </dialog>
    </section>
  </main>

  <footer>
    <p>Field Tools — internal. Inventory data is generated nightly;
       report discrepancies to the depot.</p>
  </footer>
</body>
</html>
```

Notes, as review comments: the one script-shaped behavior (opening the
dialog) is a `data-*` hook for a listener, not an inline handler — the
no-inline-handlers rule holds even in the example. The button that opens
the dialog is `type="button"` and submits nothing. The `dialog`'s own
form uses `method="dialog"`, so closing it needs no script at all. The
`alt` text spends its words on what a reader who cannot see the tray
needs — the occupied-slot count — not on "photo of a tray." Validation
record for documents of this shape: vnu zero errors, SuperHTML check
clean, and the keyboard walk passes with no script loaded except the
dialog opener. This is a deliberately small reference for structure and
contracts, not a claim to exercise every policy in the guide.

## Suggested repository layout

```text
site/
├── pages/          # Complete documents (or their page templates)
├── templates/      # Partials and components, each with its contract noted
├── assets/
│   ├── css/
│   ├── img/        # Sized, compressed, with recorded intrinsic dimensions
│   └── fonts/
├── static/         # Files published verbatim (robots, icons, keys)
├── tests/
│   ├── fixtures/   # Known-good and known-bad documents
│   └── expected/   # Gate outcomes per fixture
├── tools/          # Pipeline: build, validate, link-check, budget-check
├── CONTRACT.md     # Per-page outlines, owners, and budgets
└── VALIDATION.md   # Tool versions pinned and gate results recorded
```
