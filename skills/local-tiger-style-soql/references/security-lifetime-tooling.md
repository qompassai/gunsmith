# SOQL Security, Lifetime, and Tooling — Detail

Full injection/authority rules, locking and state clauses, bind/visibility scope, resource lifetime, `sf` CLI and result-file discipline, and development-org toolchain detail for `TIGER_STYLE_SOQL.md`. Sources [S1]–[S11] are listed in `testing-examples-sources.md` §32.

## 11. State, Mutation, and Locking

SOQL does not mutate records, but three of its features touch state
and must be used as the stateful operations they are:

- **`FOR UPDATE` takes real locks.** It locks the returned rows until
  the transaction completes, serializing other transactions that try
  to lock or update them. It is Apex-only, it cannot be combined with
  `ORDER BY`, and it is not available for a Batch Apex `start` query
  (clause restrictions per the SOQL and SOSL Reference). Rules: lock
  the smallest set that makes the subsequent update safe; do the
  update immediately; never lock "just in case."
- **Locks do not survive callouts.** Record locks obtained with
  `FOR UPDATE` are automatically released when the transaction makes
  a callout, and the platform logs the release [S11]. A design that
  locks, calls out, and then updates is updating unlocked records
  while believing otherwise. If the work needs a callout, the lock
  belongs after it, or the design needs a different consistency
  mechanism (a version field checked at update time).
- **Lock or check, but know which.** The optimistic alternative -
  read freely, then verify a `SystemModstamp` or version value in the
  update's filter - suits most contention profiles and never blocks
  other transactions. Choose per contract; document the choice where
  the query lives.
- **`FOR VIEW` / `FOR REFERENCE` are writes in disguise.** They update
  the record's last-viewed / last-referenced bookkeeping and feed the
  `RecentlyViewed` object (which the platform truncates to 200
  records per object) [S2]. Use them only when that bookkeeping is the
  requirement; a plain read must stay a plain read.
- **`ALL ROWS` crosses the recycle-bin boundary.** In Apex it returns
  deleted and archived records alongside live ones. It is a deliberate
  audit/recovery tool: any query carrying it states why, and filters
  `IsDeleted` explicitly when the contract cares.

---

## 13. Scope and Bind Variables

Three different things are all called "scope" around a query; keep
them separate:

- **Bind scope.** In static Apex SOQL, `:name` resolves against the
  enclosing Apex variables at execution time - the query sees values,
  not expressions, and the values are passed to the platform as data.
  In dynamic SOQL, the binds map passed to
  `Database.queryWithBinds` is the whole scope: a name not in the map
  is a runtime error, which is one more reason dynamic queries get
  their own tests. Via the APIs, literal values are the scope, which
  is why API-built queries demand the injection discipline of
  section 18 with no platform help.
- **`USING SCOPE`.** Narrows which records a query considers (for
  example, records in the running user's territory or team scopes)
  where the object supports it. The supported scopes are per-object;
  discover them from the object's describe rather than assuming. It
  is a filter with platform semantics, not a security boundary -
  sharing still applies on top.
- **Visibility scope.** What a query can see is the intersection of
  the running user's sharing access, the host class's sharing
  declaration (in Apex), and - in user mode - object and field
  permissions (section 18). The same text returns different data for
  different callers; a contract that depends on seeing everything
  says which mode it requires and why.

Bind-variable mechanics worth stating once: binds carry values of
most Apex types (including collections for `IN`), are evaluated when
the query executes, and are never re-parsed as query text. That last
property is the entire injection defence for values (section 18).

---

## 14. Resource Lifetime

Queries own server-side resources with lifetimes the caller must
respect:

- **The Apex transaction is the lifetime.** A SOQL result, a query
  locator created with `Database.getQueryLocator`, and any
  `FOR UPDATE` locks live and die with the transaction. Nothing about
  a query survives a commit boundary; code that needs the data later
  re-queries or carries the values, never the cursor.
- **API query locators are short-lived server cursors.** `query()`
  returns a first batch plus a locator; `queryMore()` (or following
  `nextRecordsUrl` in REST) walks it. Walk promptly and to completion
  or abandon deliberately: open cursors are capped per user (50,
  section 5), and a half-walked export is a corrupt export - the
  contract of an export is all rows or a loud failure.
- **Batch sizes are negotiated, not chosen.** The API batch-size
  setting (at most 2,000; at most 200 with two or more long-text
  fields) is a suggestion the server may override [S2]. Write paging
  code that trusts only `done` and the returned batch contents, never
  the requested size.
- **`FOR VIEW`/`FOR REFERENCE` bookkeeping outlives the query** -
  the one deliberate exception above; see section 11.
- **Result files are resources too.** A CLI or API export sitting in
  a downloads folder is org data at rest: it has an owner, a
  retention decision, and a deletion path (section 19).

---

## 18. Security

SOQL's threat model is the classic one - attacker-controlled text
becoming query structure - plus Salesforce's own: a query that runs
with more authority than its caller should have.

**Injection.**

- **Values are bound, never built.** Static SOQL binds (`:name`) and
  dynamic binds (`Database.queryWithBinds` with a binds map) pass
  values to the platform as data; they are not re-parsed as query
  text, so a value containing `' OR IsActive__c = true OR Name != '`
  matches literally and finds nothing. The moment a value is
  concatenated into the query string, that guarantee is gone and the
  value *is* query text. Concatenated user input in a query is a
  release-blocking defect, full stop.
- **`String.escapeSingleQuotes` is a seatbelt on a motorcycle.** It
  escapes quote characters and nothing else: it does not neutralize
  `LIKE` wildcards (`%`, `_`), does not validate identifiers, and
  does not protect any clause the value lands in besides a quoted
  literal. Salesforce's own guidance for dynamic queries is to bind
  [S8]. Where a legacy dynamic query cannot take a bind for a
  fragment, that fragment comes from a fixed allowlist of literals in
  code - never from escaping user text into shape.
- **Identifiers are the other injection surface.** Object names, field
  names, sort fields, and sort directions cannot be binds. Any of
  them influenced from outside is validated against the schema
  (`Schema.getGlobalDescribe()`, describe results) and an explicit
  allowlist, then inserted as a known-good token. "The user picked
  the sort column" means the user picked an index into your allowlist.
- **`LIKE` patterns from users get wildcard treatment.** Escape `\`,
  `%`, and `_` in user-supplied patterns (SOQL `LIKE` uses `\` as its
  escape character), or the user's `%` becomes a wildcard with both
  correctness and selectivity consequences.

**Authority.**

- **User mode is the default posture.** `WITH USER_MODE` makes the
  query enforce the running user's object permissions, field-level
  security, and sharing: fields the user cannot read fail the query
  instead of leaking. From API 67.0, Apex runs SOQL (and DML) in user
  mode by default, so the clause names explicitly what the version
  already does - write it anyway where the class's version leaves any
  doubt, because the version, not the org, decides [S8].
  `WITH SECURITY_ENFORCED` is the retired predecessor (API 45.0-66.0);
  do not write it in new code.
- **`WITH SYSTEM_MODE` is a named exception.** It bypasses object and
  field permissions (sharing still follows the class declaration).
  Legitimate uses exist - system integrations, rollups across private
  data, writing audit fields users cannot edit - and each carries a
  comment stating the reason at the query site. An unexplained
  `SYSTEM_MODE` in review is a blocker.
- **Sharing is inherited from the calling context.** A query sees the
  records the class's sharing declaration allows (`with sharing`,
  `without sharing`, `inherited sharing`), and an undeclared class
  historically inherited its caller's mode - the silent-disappearance
  bug class that API 67.0's `with sharing` default closes for new
  classes. Declare sharing on the class; the query's contract (section
  1) states the visibility it assumes.
- **Scrubbing beats failing, sometimes.** Where a partial result is
  the right product behavior (a page serving users with different
  field access), query in a stated mode and pass results through
  `Security.stripInaccessible` to strip what the user cannot see,
  rather than either leaking the fields or failing the whole page.
  The choice is deliberate and documented either way.
- **Query results are a disclosure boundary.** Anything a query
  returns to an API client, a file, or a log leaves the platform's
  permission model behind. Export only the fields the consumer is
  entitled to, under the identity the export actually ran as.

---

## 19. Tooling, Scripts, and Result Files

The `sf` CLI is the estate's query workbench: `sf data query` for
SOQL against a named target org, `sf data query --bulk` for Bulk API
2.0 query jobs when the result is large, `--use-tooling-api` when the
question is about metadata objects rather than data.

- **Name the org, every time.** `--target-org` is not optional in
  scripts, and the alias is echoed before a script runs anything
  destructive-adjacent. Querying the wrong org is this guide's
  wrong-filesystem bug: the query succeeds, the answer is plausible,
  and it describes somebody else's data.
- **Script queries are production queries** when the script runs
  unattended: same contracts, same bounds, same review. A nightly
  export script with an unbounded query is an unbounded query.
- **Result files are untrusted output and sensitive input.** CSV
  exports opened in a spreadsheet execute leading `=`, `+`, `-`, `@`
  cell text as formulas - sanitize exported text fields on the way
  out if the file will be opened by humans. Result files contain org
  data: store them like data (named owner, retention, deletion), not
  like logs.
- **Exit codes and row counts are the script's contract.** A query
  script that cannot tell "zero rows" from "the query failed" has the
  section 7 bug in shell form. Check both, report both.

---

## 27. Development Orgs and the Local Toolchain

- **Environments, in order of trust:** scratch orgs and Developer
  Edition orgs for shape (does it parse, do the names exist);
  sandboxes with production-shaped data for behavior (plans,
  selectivity, governor spend); production for nothing experimental,
  ever.
- **The local loop:** queries are drafted where completion can see
  the schema - in the editor, `apex_ls` carries SOQL completion
  inside Apex - and run with `sf data query --target-org <alias>`.
  Keep the alias explicit in every command and script (section 19).
- **Tooling API is a different object set.** Metadata questions
  (which classes, which fields exist) go to the Tooling API
  (`--use-tooling-api`) - do not answer them by querying data objects
  and guessing.
- **No query is "tested" because it returned rows in a dev org.**
  The testing bar is section 28; the dev org's job is syntax and
  shape only.
