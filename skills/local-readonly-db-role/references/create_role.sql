-- create_role.sql -- provision (or reconcile) a SELECT-only PostgreSQL
-- role for agent read access. Estate skill: local-readonly-db-role.
--
-- WHAT THIS DOES
--   Creates role __ROLE_NAME__ with: LOGIN only (no superuser, no
--   createdb/createrole/replication, NO bypassrls, bounded connection
--   limit); sessions that start read-only
--   (default_transaction_read_only = on) with a statement_timeout;
--   SELECT on every current table in each in-scope schema; default
--   privileges so tables created LATER in those schemas are SELECT-able
--   too; explicit revokes for every denylisted table.
--
-- RENDERING (do this before applying)
--   This file is a template. Substitute every __TOKEN__ and save the
--   rendered file in the target project's database docs folder (never
--   apply the template itself, never commit a rendered file that
--   contains a password -- this template never contains one):
--     __ROLE_NAME__          the reader role, e.g. agent_reader
--     __DB_NAME__            the database the role connects to
--     __OWNER_ROLE__         the role that creates tables in scope
--                            (default privileges are per creating-role:
--                            repeat section 4 once per creating role)
--     __STATEMENT_TIMEOUT__  e.g. 10s (bounded; raise only with Owner
--                            approval and a recorded reason)
--     __CONN_LIMIT__         e.g. 5
--     __SCHEMA__             one in-scope schema; repeat sections 2-4
--                            once per in-scope schema
--     __DENY_SCHEMA__ / __DENY_TABLE__
--                            one denylisted table; repeat section 5
--                            once per denylisted table
--     __PROJECT__            project slug, used only in the pass
--                            entry path in the password step below
--
-- HOW TO APPLY
--   As the database owner / superuser, against the TARGET database:
--     psql -X -v ON_ERROR_STOP=1 -d __DB_NAME__ -f create_role.sql
--   Agents may apply this ONLY to scratch/dev databases they own.
--   Production is applied by the Owner. Muse record databases: never.
--
-- PASSWORD (separate step, never in this file)
--   1. Generate and store the credential in primo pass:
--        pass generate db/__PROJECT__/__ROLE_NAME__ >/dev/null
--      (pass generate echoes the new password on stdout; discard it.)
--   2. Set it on the role, reading it from pass at apply time.
--      The SQL must arrive on stdin (or via -f), as below: psql
--      does NOT interpolate :'variables' inside -c strings
--      (verified live on PostgreSQL 18 -- with -c the server
--      receives :'role_pw' verbatim and raises a syntax error,
--      so the -c form of this command can never work):
--        psql -X -d __DB_NAME__ \
--          -v role_pw="$(pass show db/__PROJECT__/__ROLE_NAME__)" \
--          <<'SQL'
--        ALTER ROLE __ROLE_NAME__ PASSWORD :'role_pw';
--        SQL
--   The password never appears in chat, logs, this file, or a commit.
--
-- HOW TO VERIFY (both layers, in this order)
--   1. references/verify_metadata.sql  (as a privileged role)
--   2. references/verify_live.sh       (connects AS the role)
--   The role is VERIFIED only when both layers pass in full.
--
-- HOW TO REVERT
--   DROP OWNED BY __ROLE_NAME__;  DROP ROLE __ROLE_NAME__;
--   If section 6 revoked TEMPORARY from PUBLIC, restore it:
--   GRANT TEMPORARY ON DATABASE __DB_NAME__ TO PUBLIC;
--
-- RE-RUNS
--   Idempotent by construction: CREATE is guarded, section 2 strips
--   pre-existing object grants, and every remaining ALTER/GRANT/
--   REVOKE converges to the same end state -- so a re-run also
--   REMOVES privilege drift, not just adds missing grants.
-- ============================================================

\set ON_ERROR_STOP on

-- ------------------------------------------------------------
-- 1. Role + hard attributes + soft guardrails. (First, so the
--    reconcile revokes in section 2 have a role to act on even on
--    the very first run.)
--    NOBYPASSRLS is deliberate: if row-level security hides rows,
--    the fix is an Owner-written policy for this role, never bypass.
-- ------------------------------------------------------------
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_catalog.pg_roles
                 WHERE rolname = '__ROLE_NAME__') THEN
    CREATE ROLE __ROLE_NAME__ LOGIN;
  END IF;
END
$$;

ALTER ROLE __ROLE_NAME__ WITH
  LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION
  NOBYPASSRLS CONNECTION LIMIT __CONN_LIMIT__;

ALTER ROLE __ROLE_NAME__ SET default_transaction_read_only = on;
ALTER ROLE __ROLE_NAME__ SET statement_timeout = '__STATEMENT_TIMEOUT__';

-- The role must hold NO memberships: inherited privilege is invisible
-- privilege. Provisioning never grants any; verify_metadata.sql
-- asserts the membership set is empty and names offenders so the
-- applier can REVOKE <group_role> FROM __ROLE_NAME__ manually.

-- ------------------------------------------------------------
-- 2. Reconcile baseline: strip any existing object grants in the
--    in-scope schemas, so the grants below are the role's complete
--    set, not an accretion. (If verify_metadata.sql ever reports
--    grants in schemas NOT covered here, add matching REVOKEs --
--    that is drift from outside this template.)
-- ------------------------------------------------------------
REVOKE ALL ON ALL TABLES IN SCHEMA __SCHEMA__ FROM __ROLE_NAME__;
REVOKE ALL ON ALL SEQUENCES IN SCHEMA __SCHEMA__ FROM __ROLE_NAME__;
REVOKE ALL ON SCHEMA __SCHEMA__ FROM __ROLE_NAME__;

-- ------------------------------------------------------------
-- 3. SELECT-only grants on current objects (per in-scope schema).
-- ------------------------------------------------------------
GRANT USAGE ON SCHEMA __SCHEMA__ TO __ROLE_NAME__;
GRANT SELECT ON ALL TABLES IN SCHEMA __SCHEMA__ TO __ROLE_NAME__;
-- Optional, only if the workload inspects sequence values (currval):
-- GRANT SELECT ON ALL SEQUENCES IN SCHEMA __SCHEMA__ TO __ROLE_NAME__;

-- ------------------------------------------------------------
-- 4. Future tables: default privileges (per creating role AND
--    per in-scope schema). Without this, every new table is a
--    silent coverage gap; with it, every new SENSITIVE table is a
--    silent exposure until denylisted -- see section 5 and the
--    skill's rule: the denylist revoke ships in the same change
--    that creates a sensitive table.
-- ------------------------------------------------------------
ALTER DEFAULT PRIVILEGES FOR ROLE __OWNER_ROLE__ IN SCHEMA __SCHEMA__
  GRANT SELECT ON TABLES TO __ROLE_NAME__;
-- Optional, matching the sequences grant above:
-- ALTER DEFAULT PRIVILEGES FOR ROLE __OWNER_ROLE__ IN SCHEMA __SCHEMA__
--   GRANT SELECT ON SEQUENCES TO __ROLE_NAME__;

-- ------------------------------------------------------------
-- 5. Denylist: explicit revokes (repeat per denylisted table).
--    A table-level REVOKE does not remove column-level grants;
--    verify_metadata.sql checks attacl for exactly that leak.
--    Schemas NOT listed in section 3 get no USAGE grant at all and
--    are unreachable by absence -- the stronger wall. Never grant
--    USAGE on a schema that holds secrets just to revoke tables.
-- ------------------------------------------------------------
REVOKE SELECT ON TABLE __DENY_SCHEMA__.__DENY_TABLE__ FROM __ROLE_NAME__;

-- ------------------------------------------------------------
-- 6. TEMP tables (read carefully -- PostgreSQL makes this subtle).
--    Any role can create TEMP tables because TEMPORARY on the
--    database is granted to PUBLIC by default, and privileges are
--    additive: REVOKE ... FROM __ROLE_NAME__ alone does NOT remove
--    the PUBLIC-granted right.
--    DEDICATED agent database (recommended): uncomment the pair --
--    revoke from PUBLIC, re-grant to the roles that legitimately
--    need temp tables (name them; usually the app/owner role).
--    SHARED database: leave commented; temp tables are then an
--    accepted, bounded exception (session-local, dropped at
--    disconnect, disk burn bounded by statement_timeout vigilance)
--    and verify_live.sh must be run with --temp-posture shared.
-- ------------------------------------------------------------
-- REVOKE TEMPORARY ON DATABASE __DB_NAME__ FROM PUBLIC;
-- GRANT  TEMPORARY ON DATABASE __DB_NAME__ TO __OWNER_ROLE__;
REVOKE CREATE ON DATABASE __DB_NAME__ FROM __ROLE_NAME__;
