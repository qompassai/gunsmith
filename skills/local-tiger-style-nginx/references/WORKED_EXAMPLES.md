# Tiger Style Nginx — Worked Examples

Detail for `TIGER_STYLE_NGINX.md` §§31–32. Open when tracing a location match by hand, reviewing an `if`, or checking array-directive inheritance. Section numbers match the main guide.

---

## 31. Location Matching, Worked

The algorithm (nginx's "how it processes a request", restated as the
review procedure):

1. Collect the prefix locations matching the URI; remember the
   longest. An `=` exact location that matches ends the search here
   and wins outright.
2. If the longest prefix location carries `^~`, it wins; regexes are
   never consulted.
3. Otherwise test regex locations (`~`, `~*`) **in file order**; the
   first match wins.
4. No regex matched: the longest prefix from step 1 serves.

Worked trace, for this server block set:

```nginx
location = /healthz { … }              # A
location ^~ /assets/ { … }             # B
location ~ \.(css|js)$ { … }           # C
location / { … }                       # D
```

| Request URI | Winner | Why |
| --- | --- | --- |
| `/healthz` | A | Exact match ends the search (step 1). |
| `/assets/app.css` | B | Longest prefix has `^~`; regex C never runs (step 2). |
| `/app.css` | C | Longest prefix is D (no `^~`); first matching regex wins (step 3). |
| `/about` | D | No exact, no `^~`, no regex match; longest prefix (step 4). |

Review replays this table against the real file for every public path
class and every §28 attack path. The traps are positional: moving C
above B in the file changes nothing (steps are by kind, then order
only within regexes), but *adding* a regex above C re-routes `/app.css`
— a diff-shaped change with routing consequences, which is why regex
locations are few, ordered deliberately, and commented with the paths
they exist to catch.

---

## 32. The `if` Problem and Array Inheritance

Two mechanisms cause a disproportionate share of nginx defects; both
get a worked treatment.

**`if` is evaluated as a rewrite-phase construct.** Inside a location,
an `if` block creates an implicit inner configuration whose directives
execute when the rewrite phase runs — before the content phase the
author is usually imagining. Consequences, all attested in the
project's own "if is evil" documentation:

- Some directives inside `if` are safe (`return`, `rewrite … last`,
  `set` for the variable the `if` computes).
- Others misbehave silently or crash historically (`proxy_pass`,
  `try_files` inside `if` have produced wrong-handler and
  memory-corruption behaviour across versions).
- Conditions themselves can surprise: an `if` testing a variable that
  a later rewrite would have set sees the earlier value.

This guide's rule: `if` appears only for the safe subset, with a
comment naming the phase assumption; routing, gating, and header
logic are expressed as `map` + locations + `return` (§6, §10). An
`if` nobody can phase-explain is deleted in review.

**Array inheritance replaces, never merges.** From §8: a context that
defines any `add_header` inherits none of its parent's:

```nginx
server {
    add_header Strict-Transport-Security "max-age=31536000" always;
    add_header X-Content-Type-Options "nosniff" always;

    location /api/ {
        add_header Cache-Control "no-store";   # the server's two
        proxy_pass http://api_backend;         # headers just vanished
    }                                          # for /api/ only
}
```

The same rule governs `proxy_set_header` (one header in the location
drops the server's whole trusted set — §18's spoofing hole) and
`error_page`. The discipline is one line long: **a child that defines
any member of an array family restates the family's complete set for
its context**, and §28's inheritance probe tests exactly that.
