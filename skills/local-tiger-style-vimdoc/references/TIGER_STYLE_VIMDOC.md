# Tiger Style Vimdoc

> Tiger Style for Vim help files: written for this repository's
> conventions (safety > performance > developer experience; explicit
> contracts; bounded work; no hidden behaviour), adapted from the
> supplied family guides and from the format's own primary sources —
> chiefly Vim's shipped `helphelp.txt`, which is the runtime's own
> style manual for help files.

## Table of Contents

1. [The Tiger Style Contract](#1-the-tiger-style-contract)
2. [Format and Toolchain Assumptions](#2-format-and-toolchain-assumptions)
3. [Document Layout](#3-document-layout)
4. [Assertions: The Tag Graph Is the Assertion System](#4-assertions-the-tag-graph-is-the-assertion-system)
5. [Bound Everything](#5-bound-everything)
6. [Control Flow: Reading Order and Navigation](#6-control-flow-reading-order-and-navigation)
7. [Error Handling: Documentation Failures](#7-error-handling-documentation-failures)
8. [Absence and Defaults](#8-absence-and-defaults)
9. [Numbers, Counts, and Units](#9-numbers-counts-and-units)
10. [Sections, Tags, and Shapes](#10-sections-tags-and-shapes)
11. [State and Mutation: The Generated Index](#11-state-and-mutation-the-generated-index)
12. [Topic and Tag Design](#12-topic-and-tag-design)
13. [Scope: One Plugin, One Namespace](#13-scope-one-plugin-one-namespace)
14. [Document Lifetime](#14-document-lifetime)
15. [The Index Is the Data Structure](#15-the-index-is-the-data-structure)
16. [Performance: Lookup Cost](#16-performance-lookup-cost)
17. [Determinism](#17-determinism)
18. [Security](#18-security)
19. [Filesystem Safety](#19-filesystem-safety)
20. [Processes and Shells: The Gates](#20-processes-and-shells-the-gates)
21. [Coexistence: Many Plugins, One Tag Space](#21-coexistence-many-plugins-one-tag-space)
22. [Naming](#22-naming)
23. [Formatting](#23-formatting)
24. [Editorial Rules](#24-editorial-rules)
25. [Dependencies: Links Across Documents](#25-dependencies-links-across-documents)
26. [Format-Specific Engineering](#26-format-specific-engineering)
27. [Arch Linux Development](#27-arch-linux-development)
28. [Testing](#28-testing)
29. [Review Checklist](#29-review-checklist)
30. [Anti-Patterns](#30-anti-patterns)
31. [Reference Document](#31-reference-document)
32. [Suggested Repository Layout](#32-suggested-repository-layout)
33. [Sources](#33-sources)

## 1. The Tiger Style Contract

A help file is the contract between a plugin and a reader who is
usually mid-problem. Tiger Style applied to vimdoc:

1. **The documentation is the interface.** `:help {subject}` is how
   the feature is found; if it is not documented with a tag, it does
   not exist for users — and if the doc says something the code does
   not do, the doc is the bug report.
2. **Every claim is checkable in the file itself**: tags resolve,
   links close, examples are copied from real runs, defaults are
   stated once. Vimdoc has no compiler, so the discipline is the
   toolchain — §28's gates stand in for one.
3. **Bound the reader's work**: 78 columns, one topic per section,
   a contents list that reaches everything. A doc that must be
   scrolled hopefully is a doc that failed the reader at the moment
   of need.
4. **The generated index is derived, never authored** (§11).

## 2. Format and Toolchain Assumptions

| Tool | Role in this guide | Diver status |
| --- | --- | --- |
| Vim 9.2 | `:helptags` gate; runtime docs as style authority | n/a |
| Neovim 0.13 | `:helptags` gate; its docs enforce a stricter vimdoc subset | n/a |
| vimdoc-language-server | LSP for the `help` filetype | catalogued in `lsp/vimdoc_ls.lua`; binary **not installed** on the reference machine at verification time |
| (none) | formatter | `not-configured` — §23's rules are the format |
| — | debug adapter | `not-applicable` (a document format) |

- The targets are plugin help files under `doc/*.txt`. A file may
  also target Vim's runtime-doc readership or Neovim's HTML doc
  pipeline; the strictest applicable rules govern (§26).
- Sources of truth, in order: the file as written; `:helptags`
  output; the shipped runtime docs of the editor that will read
  the file. Vim's `helphelp.txt` ([33](#33-sources) [D1]) is the
  format's own manual — including its rule, quoted in §23, that
  help files are formatted for a textwidth of 78.

## 3. Document Layout

The runtime anatomy, top to bottom:

- **Header line**: the file introduces itself with its own tag —
  `*figment.txt*` followed by a one-line description of the plugin.
  This tag is what `:help figment.txt` lands on.
- **Contents**: a `CONTENTS` section whose `|links|` reach every
  section, so the graph is walkable from the top.
- **Sections in reading order** (§6): each opens with a heading in
  capitals at column 1 carrying its tag on the same line (§10).
- **Body**: prose wrapped at 78, examples in code blocks (§23),
  parameters written `{name}`, optional parameters `{name}?` — the
  notation readers already know from the runtime docs.
- **Footer modeline**: the last line is the runtime's own
  convention, `vim:tw=78:ts=8:noet:ft=help:norl:` — measured on the
  reference machine in 153 of Vim 9.2's 157 shipped doc files
  (the remainder set the same values with small variations). It is
  what makes `gq` in a help buffer behave.

## 4. Assertions: The Tag Graph Is the Assertion System

Code asserts invariants at runtime; a help file asserts them at
gate time:

- **Every `|link|` resolves.** The link graph closing over the
  file's own tags (plus declared externals, §25) is the doc's
  central invariant, checked mechanically (§28).
- **Every tag is defined exactly once** in the `doc/` directory.
  Duplicates are not a style issue: `:helptags` reports them as
  `E154: Duplicate tag "..."` — probed on the reference machine —
  and a duplicated tag makes `:help` land somewhere arbitrary.
- **Examples behave as written.** A documented return value, error
  message, or default is an assertion about the code; the review
  (§29) samples them against real runs, exactly as the vim guide's
  §4 boundary contract is sampled against the real function.
- Assertions that cannot be checked mechanically (does the prose
  describe the *current* behaviour?) are the review checklist's
  job, stated as checks, not hopes.

## 5. Bound Everything

- **Line width**: 78 display columns (tabs expanded at `ts=8`) —
  the runtime's own formatting rule [D1], hard, no exceptions for
  "just this one table": a line that cannot fit is restructured,
  not widened.
- **Section size**: one topic per section; a section a reader must
  search inside is two sections. Contents depth is two levels
  (section, occasional subsection) — deeper trees belong in
  separate files.
- **File size**: a single `doc/<plugin>.txt` serves most plugins;
  splitting is by reader task (reference vs tutorial), and every
  split file still carries its own header tag and modeline.
- **Tag count**: a tag per addressable topic, not per paragraph.
  Every tag is a permanent public name (§12); minting them cheaply
  is how a namespace fills with names nobody can remember.

## 6. Control Flow: Reading Order and Navigation

A help file is read two ways, and both are designed:

- **Sequentially**, by a new user: contents → introduction → usage
  → reference. The reading order puts the smallest complete
  example that works before any reference detail.
- **By jump**, by a user mid-problem: `:help` lands on a tag, and
  the landing section must orient in its first lines — what this
  is, the one example, then detail. A section that begins with
  history or caveats fails the jump reader.
- Cross-references go through tags (`|figment-functions|`), never
  "see above/below": jumps are the only references that survive
  reordering.

## 7. Error Handling: Documentation Failures

The failure classes of a help file, each with its handling:

- **Dead link** (`|tag|` with no definition reachable): the reader
  hits E149 ("Sorry, no help for..."). Handling: the §28 link check
  makes it a gate failure, pre-publication.
- **Duplicate tag**: E154 at `:helptags` (§4). Handling: rename the
  younger tag into the namespace (§22); never let both stand.
- **Stale fact** (default changed, bound changed, function
  renamed): the worst class, because nothing mechanical notices.
  Handling: docs ship in the same change as code (the vim guide's
  §24 rule), and §29 samples facts against the code at review.
- **Misdirected example**: an example that runs but demonstrates a
  neighbour of the intended call. Handling: examples are copied
  from verified runs (SKILL.md operating rules), not typed from
  memory at the doc desk.

## 8. Absence and Defaults

- A plugin with no options documents no options section. Sections
  exist because topics exist, not to fill a template.
- Where a default matters it is stated with its value ("at most
  10,000 lines; see |figment#words#Count()|"), in the owning
  section only (§24's one-fact rule).
- Undocumented behaviour is stated as undocumented when readers
  could rely on it ("the order of equal-count lines is not part of
  the contract") — the honest negative beats the plausible guess.

## 9. Numbers, Counts, and Units

- Numbers in docs are contracts: "9.2" in "requires Vim 9.2" is a
  floor the code actually checks or the ecosystem actually
  requires — not the version the author happened to run. Floors
  are stated as floors ("Vim 9.0 or newer"), not as biographies.
- Bounds quoted from the code are quoted exactly (the figment
  reference's 10,000 matches its `s:max_lines_scanned`), and when
  the code's bound changes the doc's number is part of the same
  diff.
- Sizes and times in examples carry units (lines, bytes,
  milliseconds) — a bare 10000 in prose is a riddle.

## 10. Sections, Tags, and Shapes

- A **section heading** is capitals at column 1; its tag sits on
  the same line, right-aligned by tabs (§23). Subsections title-case
  with their own tags only when independently addressable (§5).
- A **tag** is `*name*` where it is defined and `|name|` where it
  is used. Tag names are plain text between the markers: no spaces,
  and the characters `*`/`|` never appear inside a name.
- **Function entries** document with the runtime's shape: the
  callable signature on its own line, the tag right-aligned on
  that line, parameters described as `{lines}` entries below,
  return and error behaviour as short paragraphs. `§31` shows the
  exact shape.
- **Column headings** inside a section (a row of field names) end
  with `~` — the runtime convention [D1] that highlights the row
  as a heading rather than body text.

## 11. State and Mutation: The Generated Index

- `doc/tags` is **generated state**: produced by `:helptags`,
  consumed by `:help`. It is never edited by hand; a wrong line in
  it is fixed by fixing the text and regenerating.
- Whether `doc/tags` is **committed** is a repository decision,
  made once and recorded (§32's layout note): plugin managers run
  `:helptags` on install, so many projects leave it uncommitted;
  an archive-style distribution commits it. Either way the gate
  (§28) regenerates it in scratch and compares/completes there
  first, so a broken index is caught before a reader is.
- The help text itself is the source of truth; the index is a
  cache with a rebuild command. §17 covers why regeneration is
  byte-stable.

## 12. Topic and Tag Design

- Tags are designed like a library's public functions: few,
  stable, discoverable by guessing. A user who knows the function
  `figment#words#Count()` should guess its tag:
  `*figment#words#Count()*` — which is why function tags carry the
  full function name with `()`.
- Section tags are the plugin name plus the topic
  (`*figment-usage*`); the plugin name is the namespace (§13), and
  beyond it the topic word is the reader's word, not the author's
  internal module name.
- A tag rename is an API break (§1): ship an alias by defining the
  old tag on the same heading line when the topic moved, or do not
  rename. Aliases are listed in the section so readers see the
  continuity.
- Tags for *concepts* (not functions) exist when users search by
  concept ("figment-bound"): one per concept, defined at the
  paragraph that owns the concept.

## 13. Scope: One Plugin, One Namespace

- All of a plugin's tags live under its name — sections, functions,
  options, concepts. No tag begins with a bare generic word
  (`*usage*`, `*install*`): the tag space is shared with every
  plugin the user has installed (§21).
- A plugin's docs live in its own `doc/`; linking into another
  plugin's namespace is a dependency (§25), and defining tags in
  another plugin's namespace is never done.
- Language variants (`doc/*.txt` plus `@xx` translations) follow
  the runtime's own mechanism (`:helptags` scans them); a project
  ships variants only when it can keep them in step — a stale
  translation violates §7 the same way stale facts do.

## 14. Document Lifetime

- A help file's lifetime is its plugin's: created with the first
  user-facing feature, updated in the same changes as the code
  (§7), and removed when the plugin is. An orphaned doc directory
  in a repo is deleted, not left as archaeology.
- Editor floors move: when a plugin raises its Vim/Neovim floor,
  the doc's stated requirement moves in the same diff (§9), and
  examples using newly-available syntax say so at the example.
- The modeline footer and header tag are lifetime invariants:
  tools (§28) check them on every gate run, so drift is caught
  while the file is young, not discovered by a reader.

## 15. The Index Is the Data Structure

- `:help` lookup is: find the tag in each runtimepath entry's
  `doc/tags`, jump to the recorded file and search pattern. The
  tags file is therefore a sorted index the editor trusts — its
  correctness is entirely a function of the text and `:helptags`.
- Duplicate definitions corrupt the index silently apart from the
  E154 warning (§4): the file still writes, with both entries, and
  `:help` picks one. This is why §28 reads `:helptags`' **output**,
  not just its exit status.
- Deep hierarchies of tiny files multiply index entries without
  helping lookup; the §5 file-size guidance is the shape that
  keeps the index — and the reader's mental model — small.

## 16. Performance: Lookup Cost

Documentation performance is reader performance:

- Tag lookup cost is paid by the editor's index search — flat in
  file count, grown by tag count (§5's minting discipline).
- Reader scan cost is governed by section order (§6) and by
  examples early: the fastest doc is the one whose first screen
  answers the common question.
- Generation cost (`:helptags` over a `doc/` dir) is trivial and
  run at gate time, not optimised; a doc set whose helptags run is
  slow has a structural problem §5 already forbids.

## 17. Determinism

- `:helptags` output for a fixed input set is byte-stable: tags
  sorted, one line per definition. The gate can therefore diff a
  regenerated `doc/tags` against the committed one (where the repo
  commits it) and fail on drift — the doc analogue of a formatting
  check.
- Determinism breaks exactly where the inputs are ambiguous:
  duplicate tags (order becomes directory order) — §4 again — and
  platform line-endings; shipped help files are LF, UTF-8 (§19).
- Examples show one canonical output; where real output varies
  (paths, versions), the example names the variable part instead
  of printing the author's machine's value as if universal.

## 18. Security

- Help text is **read as trusted prose but parsed as structure**:
  the markers (`*`, `|`, backtick code spans) toggle highlighting
  and jump behaviour; a stray marker in prose creates a phantom
  tag or a dead jump — a correctness bug with a security flavour
  when the phantom tag shadows another plugin's (§21).
- Modelines in help files are the doc's own (§3) and set only the
  four documented options. (Editors restrict modeline options for
  untrusted files; doc tooling never widens that.)
- Examples are code a reader may paste: they are held to the vim
  guide's §18 standard (no `execute` on unescaped data, no
  shell-outs with interpolated strings) because documentation is a
  copy-paste supply chain.
- A help file never embeds credentials, tokens, or internal URLs
  as "examples" — what ships in `doc/` is public the day the repo
  is.

## 19. Filesystem Safety

- Encoding is UTF-8, line endings LF. Vimdoc markers are ASCII;
  any non-ASCII prose (an author's name, a §-style reference) is
  fine in UTF-8 and must not be smuggled in a legacy encoding that
  renders as mojibake in the reader's editor.
- Filenames are `<plugin>.txt` (and `<topic>.txt` for split
  files): lowercase, the plugin's name, no spaces — the filename
  is part of the header tag (§3) and of `:help <plugin>.txt`.
- `:helptags` writes into the `doc/` directory: gates run it
  against a **scratch copy** (§28), so a validation run never
  dirties the working tree — the same scratch discipline as the
  rest of this estate's reference gates.

## 20. Processes and Shells: The Gates

- The doc gates are two commands on a scratch copy:
  `nvim --headless -u NONE -c 'helptags <dir>' -c 'qa!'` (or the
  Vim equivalent) and the §28 checker script. No build system is
  required or invented for docs.
- Gate output is text that must be **read**: `:helptags` signals
  duplicates as an E154 message while the editor invocation still
  exits 0 (probed, §4) — a gate that only checks exit codes
  certifies broken indexes.
- Everything runs with `-u NONE`: a gate that passes because the
  author's config set something up is the doc version of the vim
  guide's §17 trap.

## 21. Coexistence: Many Plugins, One Tag Space

- The tag space is **global per runtimepath**: every installed
  plugin's `doc/tags` merges into the reader's `:help`. A tag that
  is unique in your repo can still collide in a user's install —
  the namespace (§13) is the whole defence, and it is why generic
  words are never tags.
- Collisions across plugins do not produce E154 (that check is per
  `doc/` directory at `:helptags` time); they produce silent
  shadowing by runtimepath order. Politeness is the protocol:
  prefix everything, and treat another plugin's prefix as theirs.
- A plugin documenting *another* plugin's functions (an extension
  doc) links to their tags as an external dependency (§25) and
  defines only its own.

## 22. Naming

- **Files**: `<plugin>.txt`; split files `<plugin>-<topic>.txt` or
  `<topic>.txt` beside it, chosen once per repo.
- **Section tags**: `*<plugin>-<topic>*` — `*figment-usage*`.
- **Function tags**: the full callable name with parentheses —
  `*figment#words#Count()*` — matching what a user types in
  `:help` after reading code that calls it.
- **Option tags**: the option's full spelling, `*g:figment_*` style
  for plugin variables, matching the runtime's own convention for
  options. Command tags carry the command name (`*:FigmentCount*`
  shape, the runtime's convention for ex-commands).
- All spellings are lowercase except where the documented thing is
  not (function names keep their case — §10's example keeps
  `Count`), and a tag's spelling is byte-identical at definition
  and at every link (§4).

## 23. Formatting

The format, since no formatter is catalogued (§2):

- **78 display columns** for every line, tabs expanded at `ts=8`.
  The authority is the format's own: "Vim help files should be
  formatted for a 'textwidth' of 78 characters" — `helphelp.txt`,
  the style chapter of Vim's shipped docs [D1]. The modeline
  (§3) encodes it in the file.
- Heading tags align by **tabs**, not spaces, to a stop the file
  keeps consistent; body prose is space-wrapped with `gq`-stable
  paragraphs (a paragraph that reflows differently under `gq` at
  tw=78 is miswrapped by hand).
- **Code blocks**: opened by `>` at the end of the introducing
  line, content indented (never tab-dependent for its meaning),
  closed by `<` at column 1. An unclosed block swallows the rest
  of the file's formatting — the formatter's equivalent of an
  unterminated string, and checked by eye in review.
- Blank lines separate blocks; random indentation is not
  decoration — an indented line outside a code block renders as
  preformatted text in the stricter pipeline (§26) whether the
  author meant it or not.
- Trailing whitespace never; the file ends with the modeline line
  and a final newline.

## 24. Editorial Rules

- **Just say it** — Neovim's documentation style rule [D2]:
  describe the behaviour, skip the ceremony. "Returns 0 for an
  empty List" beats "It is important to note that...".
- Active voice, second person where the reader acts, the documented
  name spelled exactly as the code spells it, every time.
- One fact, one home (§1): a default stated in two sections is a
  future inconsistency; the second mention is a link.
- History and rationale live in commit messages and design notes.
  The help file describes the software as it is; a "changed in
  2.0" note is kept only while users plausibly still run the old
  behaviour, and dated when kept.
- Examples are minimal and complete: the smallest input that shows
  the behaviour, with its real result (§7).

## 25. Dependencies: Links Across Documents

- A link into Vim's runtime docs (`|:helptags|` would be one) is a
  dependency on the editor, always satisfiable, and used freely —
  the runtime's tags are the shared vocabulary.
- A link into another plugin's docs is a **declared dependency**:
  the README names the plugin, and the linking text says what the
  reader gets there. If the dependency is optional, the prose must
  stand without the jump.
- Never link to a tag that exists only in a fork, a branch, or the
  author's local runtimepath (§4): if the target cannot be named
  as a shipped thing, the link is removed and the fact is stated
  inline instead.

## 26. Format-Specific Engineering

- **Neovim's pipeline is stricter than Vim's renderer.** Neovim
  renders its docs to HTML from a strict vimdoc subset parsed by
  tree-sitter-vimdoc [D2, D3], and its developer docs state the
  consequences plainly: list items are prefixed `-` (a numbered
  list is written `- 1.` because the parser does not understand
  bare numbered items), blocks are separated by blank lines,
  indentation alone does not make a code block (the `>` marker
  does), and parameters are written `{foo}` with `{foo}?` for
  optional ones. Dual-target docs obey the subset; Vim-only docs
  may relax it, deliberately, in writing.
- **Markers are syntax, not emphasis.** `*tag*` defines, `|tag|`
  links, `` `code` `` marks a command or literal in the runtime's
  highlighting model. Using `*...*` for bold invents a tag (§18);
  using `|...|` for decoration invents a link.
- **The tags file format** is tab-separated (`tag`, file, search
  pattern): another reason tags contain no tabs or spaces (§10)
  and filenames none either (§19).
- **`:help` fallback behaviour**: with no exact tag, `:help`
  searches prefixes and subjects; a well-named tag set (§22) makes
  the fallback land helpfully, which is discoverable design, not
  luck.

## 27. Arch Linux Development

Verified on the reference machine (Arch Linux, 2026-10-17):

```sh
paru -Q vim neovim              # vim 9.2.1178-1, neovim-nightly 0.13.0
ls /usr/share/vim/vim92/doc/helphelp.txt        # the format's own style manual [D1]
sed -n '410,425p' /usr/share/vim/vim92/doc/helphelp.txt   # the modeline + tw=78 rules
mkdir scratch && cp doc/figment.txt scratch/
nvim --headless -u NONE -c 'helptags scratch' -c 'qa!'    # the §28 gate; read its output
```

- The runtime's own shipped docs are the nearest reference corpus:
  when a formatting question arises, the answer is measured in
  `/usr/share/vim/vim92/doc/` (as §3's modeline census was), not
  recalled from blog posts.
- Diver's vimdoc LSP entry (`lsp/vimdoc_ls.lua`) exists; its
  binary is not installed here (§2), so gates in this guide are
  editor-based, which is also what end users' installs will do.

## 28. Testing

On a scratch copy of the `doc/` directory (§19):

1. **Index gate**: `nvim --headless -u NONE -c 'helptags <dir>' -c 'qa!'`
   (or Vim's equivalent) — require **clean output** (the E154 text
   is the failure signal; exit status alone is not, §20) and a
   produced `tags` file whose entries match the text's
   definitions.
2. **Graph gate**: a checker (script, kept with the repo) asserting
   per file: every line ≤ 78 display columns (tabs at `ts=8`),
   header tag present, modeline exactly the §3 string as the last
   line, every `*tag*` defined at most once across the directory,
   and every `|link|` resolving to a defined tag or a declared
   external (§25).
3. **Sampled truth**: review picks documented facts (a default, a
   bound, an error message) and verifies them against the code —
   the human half of §4.

   The split is half validation (a well-formed file passes; every
   section reachable from contents) and half adversarial: a
   duplicated tag (must surface E154 in gate 1's output — probed
   behaviour), a link to a missing tag (gate 2 fails), a 79-column
   line (gate 2 fails), a missing modeline (gate 2 fails). Each
   adversarial case asserts the *designed* failure, in the gate
   that owns it.

## 29. Review Checklist

- [ ] Target declared; §26's subset obeyed if Neovim renders it.
- [ ] Header tag, contents, reading order per §3/§6.
- [ ] Tags namespaced, unique, spelled identically at links (§22).
- [ ] Every `|link|` resolves (own tags + declared externals).
- [ ] Width ≤ 78 everywhere; modeline footer exact (§23).
- [ ] Facts sampled against the code: defaults, bounds, errors (§4).
- [ ] Examples from real runs; no invented outputs (§7, §24).
- [ ] `:helptags` output clean on a scratch copy (§28).
- [ ] `doc/tags` policy (committed or not) followed (§11).

## 30. Anti-Patterns

- **The phantom tag**: `*emphasis*` asterisks creating a tag the
  author never meant — and shadowing someone else's (§18, §26).
- **"See above"**: positional references in a jump-based medium (§6).
- **The duplicated default**: one fact, two homes, eventual
  contradiction (§24).
- **Hand-edited `doc/tags`**: the index patched instead of the
  text fixed (§11).
- **Docs in the release PR**: help written after the code, from
  memory, with invented examples (§7).
- **Bare generic tags** (`*usage*`): namespace squatting in a
  global space (§21).
- **The 120-column help file**: readable on the author's monitor,
  hostile in the reader's split window (§5, §23).


## 31. Reference Document

A complete help file obeying this guide, for the fictional
`figment` plugin whose library the vim guide's §31 defines.
Extraction contract for validation: the `####` heading names the
file the following code block is written to, **at the path the
heading names**; the gates are §28's — `:helptags` on a scratch
directory holding the file (output must be clean, `tags` must list
every tag the file defines — six here: the header tag, four
section tags, and the function tag) and the graph checker (width,
uniqueness, link closure with `:helptags` declared as the one
external target, modeline).

#### doc/figment.txt

```text
*figment.txt*   Bounded word counting for the figment plugin

CONTENTS						*figment-contents*

    1. Introduction .................... |figment-introduction|
    2. Usage ........................... |figment-usage|
    3. Functions ....................... |figment-functions|

INTRODUCTION						*figment-introduction*

Figment counts words. The library is a single autoload function,
|figment#words#Count()|, which counts the whitespace-separated
words in a List of lines. It is pure: it opens no buffer, touches
no register, and changes no option, so it is safe to call from
mappings, expressions, and other plugins.

The library is written in the legacy Vim script dialect and loads
unchanged in Vim 9 and in Neovim.

USAGE							*figment-usage*

Put the plugin on 'runtimepath' and generate this file's index
once with |:helptags| pointing at the plugin's doc/ directory;
after that, :help figment.txt opens this file. Count words in a
list of lines: >
        let l:total = figment#words#Count(['a b', '', 'c'])
        " l:total is 3
<

FUNCTIONS						*figment-functions*

figment#words#Count({lines})			*figment#words#Count()*
        {lines} is a List of Strings. Returns a Number: the
        total count of whitespace-separated words over the first
        at most 10,000 lines of {lines}. Lines past the bound
        are not examined; for inputs longer than the bound the
        result is the count over that prefix, which is the
        documented contract.

        An empty List returns 0. Any other argument type is a
        caller error: the function throws an exception whose
        message begins with "figment:", catchable with the :try
        and :catch commands.

vim:tw=78:ts=8:noet:ft=help:norl:
```

What the document demonstrates, mapped to the guide: the header
tag and contents-first navigation (§3, §6); namespaced tags with
the function tag carrying the full callable name (§22); the bound
quoted exactly as the code states it — 10,000, matching the vim
guide's `s:max_lines_scanned` (§9); the error contract stated in
the owning section (§7, §8); an example copied from a real call
with its real result (§24); a code block for the example so the
line never wraps (§23); and the runtime's modeline as the last
line (§3). One deliberate relaxation to notice: the usage section
links `|:helptags|` into Vim's runtime docs — a §25 dependency on
the editor itself, always satisfiable.

## 32. Suggested Repository Layout

```text
figment/
  autoload/figment/words.vim   # the library (see the vim guide)
  doc/figment.txt              # §31; doc/tags generated by :helptags
  test/test_words.vim
  README.md                    # install, floors, doc/tags committed-or-not (§11)
```

## 33. Sources

The supplied family guides supply the document structure and
engineering priorities; the format rules come from the format's
own sources. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Format/tool references (reviewed 2026-10-17):

- **[D1]** Vim 9.2's shipped `helphelp.txt` ("How to write help files", in `/usr/share/vim/vim92/doc/` on the reference machine): the modeline instruction, the 78-column rule quoted in §23, column headings. The §3 census (153 of 157 files using the `tw=78` footer modeline) is this estate's count over the same corpus.
- **[D2]** [Neovim developer documentation](https://neo.vimhelp.org/dev.txt) — the strict vimdoc subset for generated docs: list markers, block separation, code-block markers, `{param}` notation, and the "just say it" editorial rule.
- **[D3]** [tree-sitter-vimdoc](https://github.com/neovim/tree-sitter-vimdoc) — the parser whose understanding defines the [D2] subset.
- **[D4]** [vimdoc-language-server](https://github.com/barrettruth/vimdoc-language-server) — the LSP Diver catalogues; binary absent on the reference machine at verification time (§2), so no behaviour is claimed for it here beyond existing as the catalogue entry.
- **[D5]** Diver catalogues, this estate: `lsp/vimdoc_ls.lua` (filetype `help`, root markers `doc`/`.git`) and the `vimdoc` row of `lua/config/lang/LANG_TODO.md`.

Probed behaviour the guide relies on: duplicate tags make
`:helptags` report `E154: Duplicate tag ...` while the headless
editor invocation still exits 0, and the generated `tags` file
lists both definitions (reference machine, 2026-10-17) — the
reason §20 and §28 insist gates read output text. The numeric
limits, naming choices, and example plugin are this guide's
policy choices, not claims that the Vim project mandates them.

---

# Compact Tiger Style Vimdoc Card

<details>
<summary><strong>Open the condensed rules</strong></summary>

**Safety:** tags defined once, namespaced, and spelled identically
at every link; the link graph closes; gates read `:helptags`
output (E154 hides behind a 0 exit); examples are real runs.

**Performance:** the reader's time is the budget — contents first,
smallest working example early, sections sized to be read whole.

**Developer experience:** 78 columns, the runtime's modeline last,
one fact one home, just say it.

</details>

**Final rule:** a reader landing on any tag should be able to say
what the thing does, what it returns or changes, and where its
bounds are — from that section alone.
