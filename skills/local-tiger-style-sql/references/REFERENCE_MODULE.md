# Tiger Style SQL — Reference Module

Detail file for `TIGER_STYLE_SQL.md`. Open when implementing or
checking the ledger example: `schema.sql`, `queries.sql`, and the
12-check `tests.sql` (7 validation, 5 adversarial, one transaction,
rolled back).

## Ledger slice

The reference is a small ledger slice: plans, subscribers, and invoices
in a `ledger` schema. It demonstrates the guide's spine in miniature —
constraints as assertions, a unique index over an expression,
an upsert against it, a keyset-paginated bounded query,
and a window function with an explicit frame. Amounts are
`numeric(19,4)` with a currency code; paid state is the presence of
`paid_at`, guarded so payment cannot precede issue.

Complete source: the three files below — `schema.sql`, `queries.sql`,
`tests.sql`. `schema.sql` and `tests.sql` run against a throwaway
cluster with `psql -v ON_ERROR_STOP=1 -1`; `queries.sql` is a
client-library statement set — its `$1`/`$2` binds are driver
parameters, not psql variables — executed through the project's
data-access layer and shown here for its shape. The test script runs
inside one transaction and rolls back; it performs 12 checks (7 validation,
5 adversarial), raising with the check's label on any failure, and
prints `ledger reference: 12 checks passed` on success. This is a
deliberately small reference for contracts and constraints, not a claim
to implement the pooling, locking, or migration policies in the main
guide.

```sql
-- schema.sql — ledger slice. Dialect: postgres (PostgreSQL 18).
-- Re-run behavior: one-shot; run once against an empty database.
BEGIN;
CREATE SCHEMA ledger;

CREATE TABLE ledger.plans (
    id       bigint GENERATED ALWAYS AS IDENTITY,
    code     text NOT NULL,
    price    numeric(19, 4) NOT NULL,
    currency char(3) NOT NULL,
    CONSTRAINT pk_plans PRIMARY KEY (id),
    CONSTRAINT uq_plans_code UNIQUE (code),
    CONSTRAINT ck_plans_price_nonnegative CHECK (price >= 0)
);

CREATE TABLE ledger.subscribers (
    id           bigint GENERATED ALWAYS AS IDENTITY,
    email        text NOT NULL,
    display_name text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pk_subscribers PRIMARY KEY (id),
    CONSTRAINT ck_subscribers_email_shape CHECK (position('@' IN email) > 1)
);
-- Identity is the case-insensitive address; the index is the contract
-- the upsert in queries.sql targets.
CREATE UNIQUE INDEX uq_subscribers_email_lower
    ON ledger.subscribers (lower(email));

CREATE TABLE ledger.invoices (
    id            bigint GENERATED ALWAYS AS IDENTITY,
    subscriber_id bigint NOT NULL,
    plan_id       bigint NOT NULL,
    amount        numeric(19, 4) NOT NULL,
    currency      char(3) NOT NULL,
    issued_at     timestamptz NOT NULL DEFAULT now(),
    paid_at       timestamptz,
    CONSTRAINT pk_invoices PRIMARY KEY (id),
    CONSTRAINT fk_invoices_subscriber FOREIGN KEY (subscriber_id)
        REFERENCES ledger.subscribers (id) ON DELETE RESTRICT,
    CONSTRAINT fk_invoices_plan FOREIGN KEY (plan_id)
        REFERENCES ledger.plans (id) ON DELETE RESTRICT,
    CONSTRAINT ck_invoices_amount_nonnegative CHECK (amount >= 0),
    CONSTRAINT ck_invoices_paid_after_issued
        CHECK (paid_at IS NULL OR paid_at >= issued_at)
);
COMMIT;
```

```sql
-- queries.sql — the named statements of the ledger slice.
-- Upsert a subscriber by case-insensitive email.
-- Contract: returns the subscriber's id; never creates a duplicate.
INSERT INTO ledger.subscribers (email, display_name)
VALUES ($1, $2)
ON CONFLICT (lower(email))
DO UPDATE SET display_name = EXCLUDED.display_name
RETURNING id;

-- One page of invoices, keyset-paginated.
-- Contract: (issued_at, id) ascending, at most 100 rows; pass the last
-- row's (issued_at, id) of the previous page as ($1, $2).
SELECT id, subscriber_id, plan_id, amount, currency, issued_at, paid_at
FROM ledger.invoices
WHERE (issued_at, id) > ($1, $2)
ORDER BY issued_at, id
LIMIT 100;

-- Running total per subscriber; explicit ROWS frame, unique tiebreaker.
SELECT subscriber_id,
       id,
       issued_at,
       amount,
       sum(amount) OVER (
           PARTITION BY subscriber_id
           ORDER BY issued_at, id
           ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
       ) AS running_total
FROM ledger.invoices
ORDER BY subscriber_id, issued_at, id;
```

```sql
-- tests.sql — 12 checks (7 validation, 5 adversarial). Run after
-- schema.sql with psql -v ON_ERROR_STOP=1. Everything runs in one
-- transaction and rolls back; the database is left as schema.sql made it.
BEGIN;

CREATE FUNCTION pg_temp.assert_eq(actual anyelement,
                                  expected anyelement,
                                  label text)
RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF actual IS DISTINCT FROM expected THEN
        RAISE EXCEPTION 'check failed: % (got %, want %)',
            label, actual, expected;
    END IF;
END $$;

-- Fixtures. V1: well-formed rows are accepted on every table.
-- V7: a zero price is legal (boundary of ck_plans_price_nonnegative).
INSERT INTO ledger.plans (code, price, currency)
VALUES ('basic', 12.0000, 'USD') RETURNING id AS plan_id \gset
INSERT INTO ledger.plans (code, price, currency)
VALUES ('free', 0, 'USD') RETURNING id AS free_plan_id \gset
INSERT INTO ledger.subscribers (email, display_name)
VALUES ('Ada@Example.com', 'Ada') RETURNING id AS sub_id \gset

-- V2: the upsert targets the lower(email) index and keeps one row.
INSERT INTO ledger.subscribers (email, display_name)
VALUES ('ada@example.com', 'Ada L.')
ON CONFLICT (lower(email))
DO UPDATE SET display_name = EXCLUDED.display_name
RETURNING id AS upsert_id \gset
SELECT pg_temp.assert_eq(:upsert_id, :sub_id,
    'V2 upsert returns the same subscriber');
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM ledger.subscribers), 1::bigint,
    'V2 upsert created no duplicate');

-- Invoice fixtures. V6: paid_at is NULL (unpaid) or after issued_at;
-- both shapes are accepted by ck_invoices_paid_after_issued.
INSERT INTO ledger.invoices
    (subscriber_id, plan_id, amount, currency, issued_at, paid_at)
VALUES
    (:sub_id, :plan_id, 12.0000, 'USD',
     '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'),
    (:sub_id, :plan_id, 12.0000, 'USD',
     '2026-02-01T00:00:00Z', NULL),
    (:sub_id, :plan_id, 12.0000, 'USD',
     '2026-03-01T00:00:00Z', NULL);
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM ledger.invoices
     WHERE paid_at IS NULL OR paid_at >= issued_at),
    3::bigint, 'V6 paid_at is absent or not before issue');

-- V5: unpaid selection is exact (IS NULL, never = NULL).
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM ledger.invoices WHERE paid_at IS NULL),
    2::bigint, 'V5 unpaid selection exact');

-- V3: keyset pages are full, disjoint, and together complete.
CREATE TEMPORARY TABLE page1 ON COMMIT DROP AS
SELECT id, issued_at FROM ledger.invoices ORDER BY issued_at, id
LIMIT 2;
CREATE TEMPORARY TABLE cursor1 ON COMMIT DROP AS
SELECT issued_at, id FROM page1 ORDER BY issued_at DESC, id DESC
LIMIT 1;
CREATE TEMPORARY TABLE page2 ON COMMIT DROP AS
SELECT i.id, i.issued_at FROM ledger.invoices i
CROSS JOIN cursor1 c
WHERE (i.issued_at, i.id) > (c.issued_at, c.id)
ORDER BY i.issued_at, i.id
LIMIT 2;
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM page1), 2::bigint, 'V3 first page full');
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM page2), 1::bigint, 'V3 second page size');
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM
        (SELECT id FROM page1 UNION SELECT id FROM page2) u),
    3::bigint, 'V3 pages disjoint, union complete');

-- V4: the running total (explicit ROWS frame) ends at the plain SUM.
SELECT pg_temp.assert_eq(
    (SELECT running_total FROM (
        SELECT sum(amount) OVER (
                   PARTITION BY subscriber_id
                   ORDER BY issued_at, id
                   ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
               ) AS running_total,
               row_number() OVER (
                   PARTITION BY subscriber_id
                   ORDER BY issued_at DESC, id DESC
               ) AS rn
        FROM ledger.invoices) t
     WHERE rn = 1),
    (SELECT sum(amount) FROM ledger.invoices),
    'V4 running total ends at SUM');

-- Adversarial. Each block passes only if the engine rejects the write
-- with the named SQLSTATE; an accepted write raises P0001 instead,
-- which the handler does not catch, and ON_ERROR_STOP aborts the run.
-- A1: negative amount -> check_violation (23514).
DO $$
BEGIN
    INSERT INTO ledger.invoices
        (subscriber_id, plan_id, amount, currency)
    SELECT id, (SELECT id FROM ledger.plans WHERE code = 'basic'),
           -0.01, 'USD'
    FROM ledger.subscribers WHERE lower(email) = 'ada@example.com';
    RAISE EXCEPTION 'check failed: A1 negative amount accepted';
EXCEPTION WHEN check_violation THEN NULL;
END $$;

-- A2: invoice for a missing subscriber -> foreign_key_violation (23503).
DO $$
BEGIN
    INSERT INTO ledger.invoices
        (subscriber_id, plan_id, amount, currency)
    VALUES (9223372036854775807,
            (SELECT id FROM ledger.plans WHERE code = 'basic'),
            1.0000, 'USD');
    RAISE EXCEPTION 'check failed: A2 orphan invoice accepted';
EXCEPTION WHEN foreign_key_violation THEN NULL;
END $$;

-- A3: payment before issue -> check_violation (23514).
DO $$
BEGIN
    INSERT INTO ledger.invoices
        (subscriber_id, plan_id, amount, currency, issued_at, paid_at)
    SELECT id, (SELECT id FROM ledger.plans WHERE code = 'basic'),
           1.0000, 'USD',
           '2026-04-02T00:00:00Z', '2026-04-01T00:00:00Z'
    FROM ledger.subscribers WHERE lower(email) = 'ada@example.com';
    RAISE EXCEPTION 'check failed: A3 early payment accepted';
EXCEPTION WHEN check_violation THEN NULL;
END $$;

-- A4: duplicate plan code -> unique_violation (23505).
DO $$
BEGIN
    INSERT INTO ledger.plans (code, price, currency)
    VALUES ('basic', 1.0000, 'USD');
    RAISE EXCEPTION 'check failed: A4 duplicate code accepted';
EXCEPTION WHEN unique_violation THEN NULL;
END $$;

-- A5: an injection-shaped value is stored as data and matched exactly.
INSERT INTO ledger.subscribers (email)
VALUES ('x'' OR ''1''=''1@example.com');
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM ledger.subscribers
     WHERE email = 'x'' OR ''1''=''1@example.com'),
    1::bigint, 'A5 injection-shaped value stored as data');
SELECT pg_temp.assert_eq(
    (SELECT count(*) FROM ledger.subscribers), 2::bigint,
    'A5 no rows matched or destroyed by the probe');

SELECT 'ledger reference: 12 checks passed' AS result;
ROLLBACK;
```
