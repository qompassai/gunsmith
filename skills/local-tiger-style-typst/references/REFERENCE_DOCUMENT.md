# Tiger Style Typst — Reference Document and Repository Layout

Detail for `TIGER_STYLE_TYPST.md`: open when writing or validating
against the worked example, or laying out a records repository.

## Reference Document

A complete document that obeys this guide: a one-page **equipment
test record** whose table and verdicts are computed from its data by
contract-checked helpers. It uses only the standard library, so it
compiles offline. Extraction contract for validation: the `####`
heading names the file the following code block is written to; the
gates are `typst compile` (exit 0) and
`typstyle --check --column 100`.

#### test-record.typ

```typst
// test-record.typ - a one-page equipment test record.
//
// Lane: generated document (a record), produced from the data
// below. The record is a pure function of that data: the date
// arrives as data (never datetime.today()), so a reprint is a
// reproduction, not a new measurement. Build:
//   typst compile test-record.typ

#set page(paper: "a4", margin: (x: 18mm, y: 16mm), numbering: "1")
#set text(size: 10pt)
#set heading(numbering: none)

#let record-id = "TR-2026-0117"
#let test-date = "2026-10-17"
#let unit-under-test = "Bench supply, channel 2"

// One entry per measurement: the setpoint and the measured value in
// volts, and the tolerance the row must meet, in millivolts.
#let measurements = (
  (setpoint: 3.3, measured: 3.31, tolerance-mv: 50),
  (setpoint: 5.0, measured: 4.97, tolerance-mv: 50),
  (setpoint: 12.0, measured: 12.04, tolerance-mv: 100),
)

// Error of one measurement in millivolts. The boundary contract:
// the setpoint must be positive; the assert is its teeth.
#let error-mv(measured, setpoint) = {
  assert(setpoint > 0, message: "setpoint must be positive")
  int(calc.round(calc.abs(measured - setpoint) * 1000))
}

#let verdict(row) = if error-mv(row.measured, row.setpoint) <= row.tolerance-mv {
  "PASS"
} else {
  "FAIL"
}

= Test record #record-id

Unit: #unit-under-test \
Date: #test-date

#table(
  columns: (1fr, 1fr, 1fr, 1fr),
  inset: 6pt,
  align: (right, right, right, left),
  table.header([*Setpoint (V)*], [*Measured (V)*], [*Error (mV)*], [*Verdict*]),
  ..measurements
    .map(row => (
      [#row.setpoint],
      [#row.measured],
      [#error-mv(row.measured, row.setpoint)],
      [#verdict(row)],
    ))
    .flatten(),
)

#let failures = measurements.filter(row => verdict(row) == "FAIL").len()
Result: #(measurements.len() - failures) of #measurements.len() measurements within tolerance.
```

What the document demonstrates, mapped to the guide: facts as named
data before any prose (§3 of the guide); a boundary `assert` with a
message (§4); dates and identifiers as inputs, not ambient reads
(§13); unit-carrying key names (`tolerance-mv`, §15); computation
separated from presentation — the table renders what `error-mv` and
`verdict` decide (§11); and a result line computed from the same
data as the table, so the summary cannot drift from the rows (§1).

## Suggested Repository Layout

```text
records/
  test-record.typ      # the document (above)
  template.typ         # shared preamble + record() template fn
  data/                # data files loaded by name (guide §3, §12)
  tests/
    fixtures/          # boundary + adversarial data sets (guide §18)
    baselines/         # approved render PNGs for diffing (guide §18)
  README.md            # lane, formatter choice (guide §15), build command
```
