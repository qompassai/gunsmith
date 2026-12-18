# Tiger Style Groovy — Naming Table and Anti-Patterns

Detail for `references/TIGER_STYLE_GROOVY.md`. Open when naming elements or reviewing against the anti-pattern table.

## 22. Naming

| Element | Convention | Example |
| --- | --- | --- |
| Classes/interfaces | `PascalCase` | `BoundedTotal`, `RetryPolicy` |
| Methods and variables | `camelCase` | `totalMinor`, `readInput` |
| Constants | `UPPER_SNAKE_CASE` | `ITEM_COUNT_MAX` |
| Packages | lowercase dotted, reversed domain | `ai.qompass.billing` |
| Scripts (shell lane) | kebab-case filename | `rotate-logs.groovy` |
| Boolean accessors | predicate form | `isEnabled()`, `hasCapacity()` |

---

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `def` in a shipped signature | Declared types; `@CompileStatic` (§12, §26). |
| `if (count)` guarding a zero-valid count | Explicit `count == null` / range checks (§8). |
| `name ?: 'anon'` replacing a real `""` | Null-coalescing written out (§8). |
| `"SELECT ... $id".executeQuery()` by concatenation | `Sql` GString parameters (§18). |
| `groovyShell.evaluate(userText)` | Committed code; sandboxed subsystem if truly required (§18). |
| `file.text` on an unbounded file | `withInputStream` with a byte budget (§14, §5). |
| `"ls $dir".execute()` | `ProcessBuilder` argv list with deadline (§20). |
| Catching `Throwable` to "keep the build green" | Narrow catches; failure exits nonzero (§7). |
| Monkey-patching a JDK class for one call site | A utility method with a name (§26). |
| `map as Bean` to avoid writing a constructor | An explicit mapping the compiler can check (§10). |
| `@Grab` in a shipped script | Build-managed dependencies (§25). |
