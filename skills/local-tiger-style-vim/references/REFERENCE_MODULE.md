# Tiger Style Vim — Reference Module, Test Harness, and Layout

Detail for `TIGER_STYLE_VIM.md` §28, §31, §32. Open when validating
the guide's example, copying its shape, or laying out a plugin repo.

## Reference module

A complete autoload library file that obeys the guide: bounded word
counting for the fictional `figment` plugin, in the legacy dialect so
both editors load it. Extraction contract for validation: the `####`
heading names the file the following code block is written to, **at
the path the `####` heading names** — for an autoload library the
path is part of the contract (E746, guide §3); the gates add the
scratch root to the runtimepath and call the function, in Vim and in
Neovim, plus `vint --enable-neovim` on the file itself.

#### autoload/figment/words.vim

```vim
" autoload/figment/words.vim - bounded word counting for figment.
"
" Target: legacy dialect - loads in Vim 9 and Neovim (guide
" section 2). Interface: figment#words#Count({lines}) -> Number.
" Effects: none. The function is pure: it reads its argument and
" returns a count, touching no buffer, window, register, or
" option. Bound: at most s:MAX_LINES_SCANNED lines are examined.
" For longer inputs the result is the count over that prefix,
" which is the documented contract (guide section 5).

let s:MAX_LINES_SCANNED = 10000

" Count whitespace-separated words in {lines} (a List of Strings).
" Throws a 'figment:'-prefixed message on a non-List argument
" (guide section 4).
function! figment#words#Count(lines) abort
  if type(a:lines) !=# v:t_list
    throw 'figment: lines must be a List, got type ' . type(a:lines)
  endif
  let l:total = 0
  let l:seen = 0
  for l:line in a:lines
    if l:seen >= s:MAX_LINES_SCANNED
      break
    endif
    let l:seen += 1
    if l:line !=# ''
      let l:total += len(split(l:line))
    endif
  endfor
  return l:total
endfunction
```

What the module demonstrates, mapped to the guide: the dialect and
target declared in the header, with effects and bound stated as part
of the interface (§1, §3); `function!` + `abort` and boundary
validation that throws a namespaced message (§4); the bound as a
named `s:` constant with its truncation semantics written down (§5);
explicit scopes throughout (§13); exact comparisons only (`!=#`,
§26); and purity that makes it testable by the harness below in both
editors.

## Behaviour-test harness (guide §28)

Test files source the library and drive it with
`assert_equal`/`assert_true`/`assert_fails` (etc.), then
`call writefile(v:errors, ...)` / `cquit` on failure so the shell
sees the verdict:

```vim
" test/test_words.vim - run by the headless gate (guide section 28)
" with the repository root as the working directory.
set runtimepath+=.
call assert_equal(3, figment#words#Count(['a b', '', 'c']))
call assert_equal(0, figment#words#Count([]))
call assert_fails('call figment#words#Count("nope")', 'figment:')
if len(v:errors) > 0
  call writefile(v:errors, '/dev/stderr')
  cquit
endif
quitall!
```

The split is half validation (boundaries accepted: empty input, the
bound itself) and half adversarial (a String for a List, the bound
plus one, a Dictionary whose values lie) — each adversarial case
asserting the *designed* failure, not merely a failure.

## Suggested repository layout

```text
figment/
  plugin/figment.vim
  autoload/figment/words.vim   # reference module above
  autoload/figment.vim         # public entry points, if any
  doc/figment.txt              # help (see the vimdoc guide)
  test/test_words.vim          # harness above
  .vintrc.yaml                 # policy deltas, commented (guide section 28)
  README.md                    # interface, floors, dependencies (guide section 25)
```
