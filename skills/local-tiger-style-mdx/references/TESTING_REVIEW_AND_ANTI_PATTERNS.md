# Tiger Style MDX — Testing, Review, and Anti-Patterns

Detail for `TIGER_STYLE_MDX.md` §§28–30. Open when testing a document or corpus, reviewing one, or diagnosing a recurring defect shape.

## 28. Testing

Half validation, half adversarial, as everywhere in this family:

**Validation**

- Every document compiles; frontmatter validates; prettier clean;
  linters pass (§27's recipe is the floor).
- Rendered-output review on the surfaces readers use: component
  rendering against fixtures (each component with its §33 contract
  cases: minimum props, maximum list, empty list), link and asset
  checks (§19), heading/anchor integrity (§22).

**Adversarial**

- **Parser hostility**: a `<` and a `{` loose in prose; a component
  closed on the wrong line; markdown inside inline JSX expected to
  render as markdown (it does not, §31) — each must fail the compile
  or render as designed, never silently wrong.
- **Data hostility**: frontmatter with a missing required key, a
  wrong-typed date, a list prop ten times the component's cap, an
  empty list: schema and contracts reject or render the stated
  fallback (§8).
- **Trust hostility**: an MDX document from an untrusted source is
  fed to the pipeline in staging — the pipeline refuses it as MDX
  (§18) and renders it, if at all, as inert markdown.
- **Scale**: the largest document and the largest collection page
  rebuild within the site's stated budget (§5, §16).

---

## 29. Review Checklist

- [ ] Pipeline declared: MDX version, framework or compiler, plugin
      chain with what each plugin provides (§2, §25).
- [ ] Layout canonical: frontmatter, one ESM block, content (§3).
- [ ] Gates can fail: compile, schema, format, lint each stop the
      build (§4).
- [ ] Bounds named: file size, imports, instances, list caps, depth
      (§5).
- [ ] Failures owned: compile, render, missing-value behaviours all
      stated (§7, §8); absence and emptiness distinguished.
- [ ] Expressions pure, bounded, in-scope; components contracted
      (§12, §13, §33).
- [ ] Deterministic: no now, no random, stated date handling,
      explicit ordering (§17).
- [ ] Untrusted content never compiled as MDX (§18); raw-HTML
      policy stated; frontmatter holds no secrets.
- [ ] Names per §22; format prettier-clean; linters pass.
- [ ] Testing covers parser hostility, data hostility, trust
      hostility, and scale (§28).

---

## 30. Anti-Patterns

- **JSX for decoration**: a `<div className="center">` around a
  paragraph that markdown centred fine — machinery without a
  contract (§10).
- **Imports after content** "because it still parsed": the layout
  law (§3) exists so a reader finds the inventory in one place.
- **The `{/* <!-- --> */}` museum**: HTML comments copied into a
  document, discovered at compile time by the next author (§24).
- **Frontmatter as a junk drawer**: thirty keys, four read, none
  schemed (§32).
- **Rendering "all of it"**: the unbounded collection page (§5).
- **`||` as absence handling** (§8): zeroes and empty strings filed
  as missing.
- **Compiling user content as MDX** "because the renderer allows
  it" (§18): the guide's one unforgivable entry.
- **A component defined in twelve documents**, identically, by copy:
  twelve contracts that will diverge (§12).
- **Docs that compute dates** ("x days ago") per render (§17): the
  page that changes under its own citations.
