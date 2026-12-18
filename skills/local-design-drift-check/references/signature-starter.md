# Signature starter set

Each signature: id · tier · the default it catches · evidence.
Stacks: S = Slint, C = CSS/web.

| id | tier | catches | evidence |
|---|---|---|---|
| DD-01 | must | `transition: all` / animate-everything blocks | lock's motion allowances (S,C) |
| DD-02 | must | focus indicator removed with no visible replacement | rendered focus style present (C); focus chain declared (S) |
| DD-03 | must | zoom disabled (`user-scalable=no`, fixed unscalable layout) | viewport/layout source (C) |
| DD-04 | must | text/control contrast below WCAG AA for its size | token pair values, computed ratio |
| DD-05 | drift | hex/rgb literal where a semantic colour token exists | token source diff (S,C) |
| DD-06 | drift | spacing value off the lock's scale | lock Space section (S,C) |
| DD-07 | drift | radius off the lock's shape scale | lock Shape section (S,C) |
| DD-08 | drift | component re-implemented inline where the catalogue has one | component catalogue (S,C) |
| DD-09 | taste | entrance animation from scale 0 / invisible | motion declarations (S,C) |
| DD-10 | taste | lorem ipsum or placeholder copy in a deliverable | text scan (S,C) |
| DD-11 | taste | repeated identical card grid as the whole layout concept | structure scan (C) |
| DD-12 | taste | body text below the lock's minimum size | type tokens (S,C) |

Registry discipline: a signature is added only with a real observed
instance (file, line, date) recorded beside it; a signature that
false-positives twice gains a fixture and a narrowing, or is
retired. Signatures describe defaults seen in output, never personal
taste.

## Portal rule class (P)

Portal usage is a rule class, checked against the lock's Platform
section rather than a generic platform preference:

| class | tier | catches | evidence |
|---|---|---|---|
| P | must | an X11-only or compositor-specific call used as the service path for a service the lock declares as portal-mediated | lock Platform section + Linux/Wayland adapter calls |
| P | drift | a declared file-chooser, share, or notification service with no adapter call, or an adapter whose declared contract is absent from the lock | lock Platform section + platform adapter surface |

Numbered P signatures are minted only when a real observed instance
is recorded, under the registry discipline above. Android/Windows
checks compare service behaviour and declared fallbacks, not Linux
portal API names.
