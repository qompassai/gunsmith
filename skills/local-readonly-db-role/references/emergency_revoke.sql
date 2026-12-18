-- emergency_revoke.sql -- stop the bleeding when a live-fire probe
-- ever SUCCEEDS at a write, or a reader role is found holding more
-- than SELECT. Run as owner/superuser against the affected database.
-- Render __ROLE_NAME__ / __DB_NAME__ as in create_role.sql.
--
-- Order matters: kill sessions first (a live session keeps its
-- already-checked permissions for some operations), then strip
-- privileges, then lock the login until the Owner decides the
-- role's fate. Revert of the lockdown is the Owner's call, by hand:
--   ALTER ROLE __ROLE_NAME__ WITH LOGIN;
-- ============================================================

\set ON_ERROR_STOP on

-- 1. Disconnect every session of the role on this database.
SELECT pg_terminate_backend(pid)
FROM pg_catalog.pg_stat_activity
WHERE usename = '__ROLE_NAME__' AND datname = '__DB_NAME__';

-- 2. Strip object privileges everywhere they could exist.
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM __ROLE_NAME__;
REVOKE ALL ON ALL SEQUENCES IN SCHEMA public FROM __ROLE_NAME__;
REVOKE ALL ON SCHEMA public FROM __ROLE_NAME__;
REVOKE ALL ON DATABASE __DB_NAME__ FROM __ROLE_NAME__;
-- Repeat the first three lines for every other schema named by
-- verify_metadata.sql checks 4-6 before this incident.

-- 3. Remove default-privilege inflows so nothing re-grants silently.
--    (One line per creating role / schema used at provisioning.)
ALTER DEFAULT PRIVILEGES FOR ROLE __OWNER_ROLE__ IN SCHEMA __SCHEMA__
  REVOKE SELECT ON TABLES FROM __ROLE_NAME__;

-- 4. Lock the door.
ALTER ROLE __ROLE_NAME__ WITH NOLOGIN;
