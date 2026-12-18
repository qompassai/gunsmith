-- verify_metadata.sql -- LAYER A verification for local-readonly-db-role.
--
-- Run as a PRIVILEGED role (owner/superuser) against the target
-- database, AFTER create_role.sql has been applied:
--   psql -X -v ON_ERROR_STOP=1 -d __DB_NAME__ -f verify_metadata.sql
--
-- Every numbered check returns exactly one row:
--   check | ok | detail
-- The role is metadata-verified only when EVERY ok is true. Any false
-- row names the drift; fix by reconciling (re-run create_role.sql, or
-- apply the specific REVOKE the detail names) and re-run this file.
-- The final unnumbered query prints the role's effective SELECT set:
-- save it as the provisioning manifest in the project; on re-runs,
-- diff against it -- any table you do not recognise is drift, and any
-- new SENSITIVE table in it must be denylisted immediately.
--
-- Render the same __TOKENS__ as create_role.sql, plus:
--   __IN_SCOPE_SCHEMAS__   SQL list literal, e.g.  'public', 'app'
--   __DENY_LIST__          VALUES rows, e.g.
--                          ('public','secrets'), ('public','audit_log')
--                          (use ('','') alone if the denylist is empty)
--   __TEMP_EXPECTED__      false on a dedicated database (section 6
--                          of create_role.sql applied), true on a
--                          shared database (accepted exception)
-- ============================================================

\set ON_ERROR_STOP on

-- 1. Role exists with exactly the hard attributes intended.
SELECT '1_role_attributes' AS check,
       (r.rolcanlogin AND NOT r.rolsuper AND NOT r.rolcreatedb
        AND NOT r.rolcreaterole AND NOT r.rolreplication
        AND NOT r.rolbypassrls
        AND r.rolconnlimit = __CONN_LIMIT__) AS ok,
       format('login=%s super=%s createdb=%s createrole=%s repl=%s '
              'bypassrls=%s connlimit=%s',
              r.rolcanlogin, r.rolsuper, r.rolcreatedb, r.rolcreaterole,
              r.rolreplication, r.rolbypassrls, r.rolconnlimit) AS detail
FROM pg_catalog.pg_roles r
WHERE r.rolname = '__ROLE_NAME__';

-- 2. Soft guardrails are set on the role (not just the database).
SELECT '2_role_settings' AS check,
       (COALESCE(array_to_string(r.rolconfig, ' '), '') LIKE
          '%default_transaction_read_only=on%'
        AND COALESCE(array_to_string(r.rolconfig, ' '), '') LIKE
          '%statement_timeout=__STATEMENT_TIMEOUT__%') AS ok,
       COALESCE(array_to_string(r.rolconfig, ', '), '(none)') AS detail
FROM pg_catalog.pg_roles r
WHERE r.rolname = '__ROLE_NAME__';

-- 3. No role memberships: privilege must never arrive by inheritance.
SELECT '3_no_memberships' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(g.rolname, ', '), '(none)') AS detail
FROM pg_catalog.pg_auth_members m
JOIN pg_catalog.pg_roles g ON g.oid = m.roleid
JOIN pg_catalog.pg_roles u ON u.oid = m.member
WHERE u.rolname = '__ROLE_NAME__';

-- 4. No write privilege on ANY relation, in ANY schema (system
--    catalogs included -- the count must be zero, not scoped).
--    ONE named exclusion: pg_catalog.pg_settings. Stock PostgreSQL
--    grants UPDATE on that view to PUBLIC, and updating it only
--    changes the caller's OWN session settings -- it is exactly
--    SET, not a data write -- so has_table_privilege reports a
--    write privilege there for EVERY role, and counting it makes
--    this check unpassable on a stock cluster (verified live on
--    PostgreSQL 18). Every other relation, catalogs included,
--    counts in full.
SELECT '4_no_write_privileges' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(n.nspname || '.' || c.relname, ', '),
                '(none)') AS detail
FROM pg_catalog.pg_class c
JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r', 'v', 'm', 'f', 'p')
  AND NOT (n.nspname = 'pg_catalog' AND c.relname = 'pg_settings')
  AND (has_table_privilege('__ROLE_NAME__', c.oid, 'INSERT')
       OR has_table_privilege('__ROLE_NAME__', c.oid, 'UPDATE')
       OR has_table_privilege('__ROLE_NAME__', c.oid, 'DELETE')
       OR has_table_privilege('__ROLE_NAME__', c.oid, 'TRUNCATE')
       OR has_table_privilege('__ROLE_NAME__', c.oid, 'REFERENCES')
       OR has_table_privilege('__ROLE_NAME__', c.oid, 'TRIGGER'));

-- 5. No CREATE on any schema (includes public: on PG >= 15 the
--    default already denies it; assert, never assume).
SELECT '5_no_schema_create' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(nspname, ', '), '(none)') AS detail
FROM pg_catalog.pg_namespace
WHERE has_schema_privilege('__ROLE_NAME__', oid, 'CREATE');

-- 6. USAGE only inside the in-scope set (pg_catalog and
--    information_schema are always usable by design and excluded).
SELECT '6_usage_scope' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(nspname, ', '), '(none)') AS detail
FROM pg_catalog.pg_namespace
WHERE nspname NOT IN ('pg_catalog', 'information_schema')
  AND nspname NOT IN (__IN_SCOPE_SCHEMAS__)
  AND has_schema_privilege('__ROLE_NAME__', oid, 'USAGE');

-- 7. Denylisted tables: table-level SELECT is gone.
WITH deny(schema_name, table_name) AS (
  VALUES __DENY_LIST__
)
SELECT '7_denylist_table_blocked' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(d.schema_name || '.' || d.table_name, ', '),
                '(none)') AS detail
FROM deny d
WHERE d.schema_name <> ''
  AND has_table_privilege('__ROLE_NAME__',
        format('%I.%I', d.schema_name, d.table_name), 'SELECT');

-- 8. Denylisted tables: no column-level grant survives either
--    (a table-level REVOKE does not remove attacl grants).
WITH deny(schema_name, table_name) AS (
  VALUES __DENY_LIST__
)
SELECT '8_denylist_column_blocked' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(DISTINCT d.schema_name || '.' || d.table_name,
                           ', '), '(none)') AS detail
FROM deny d
JOIN pg_catalog.pg_namespace n ON n.nspname = d.schema_name
JOIN pg_catalog.pg_class c ON c.relnamespace = n.oid
                            AND c.relname = d.table_name
JOIN pg_catalog.pg_attribute a ON a.attrelid = c.oid
                              AND a.attnum > 0 AND NOT a.attisdropped
CROSS JOIN LATERAL aclexplode(a.attacl) x
WHERE x.grantee = (SELECT oid FROM pg_catalog.pg_roles
                   WHERE rolname = '__ROLE_NAME__')
  AND x.privilege_type = 'SELECT';

-- 9. Coverage: every non-denylisted table in scope IS selectable
--    (a missing grant is a silent blind spot, so it fails too).
WITH deny(schema_name, table_name) AS (
  VALUES __DENY_LIST__
)
SELECT '9_select_coverage' AS check,
       (count(*) = 0) AS ok,
       COALESCE(string_agg(n.nspname || '.' || c.relname, ', '),
                '(none)') AS detail
FROM pg_catalog.pg_class c
JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r', 'v', 'm', 'f', 'p')
  AND n.nspname IN (__IN_SCOPE_SCHEMAS__)
  AND NOT EXISTS (SELECT 1 FROM deny d
                  WHERE d.schema_name = n.nspname
                    AND d.table_name = c.relname)
  AND NOT has_table_privilege('__ROLE_NAME__', c.oid, 'SELECT');

-- 10. Future tables: a default-privilege SELECT grant to the role
--     exists for tables in every in-scope schema.
SELECT '10_default_privileges' AS check,
       (count(DISTINCT n.nspname) =
          (SELECT count(*) FROM pg_catalog.pg_namespace
           WHERE nspname IN (__IN_SCOPE_SCHEMAS__))) AS ok,
       COALESCE(string_agg(DISTINCT n.nspname, ', '), '(none)')
         AS detail
FROM pg_catalog.pg_default_acl da
JOIN pg_catalog.pg_namespace n ON n.oid = da.defaclnamespace
CROSS JOIN LATERAL aclexplode(da.defaclacl) x
WHERE da.defaclobjtype = 'r'
  AND n.nspname IN (__IN_SCOPE_SCHEMAS__)
  AND x.grantee = (SELECT oid FROM pg_catalog.pg_roles
                   WHERE rolname = '__ROLE_NAME__')
  AND x.privilege_type = 'SELECT';

-- 11. Database level: no CREATE; TEMPORARY matches the posture
--     chosen in create_role.sql section 6.
SELECT '11_database_privileges' AS check,
       (NOT has_database_privilege('__ROLE_NAME__', '__DB_NAME__',
                                    'CREATE')
        AND has_database_privilege('__ROLE_NAME__', '__DB_NAME__',
                                   'TEMPORARY') = __TEMP_EXPECTED__) AS ok,
       format('create=%s temporary=%s (expected temporary=%s)',
              has_database_privilege('__ROLE_NAME__', '__DB_NAME__',
                                     'CREATE'),
              has_database_privilege('__ROLE_NAME__', '__DB_NAME__',
                                     'TEMPORARY'),
              '__TEMP_EXPECTED__') AS detail;

-- Manifest: the effective SELECT set (diff artifact, not a check).
SELECT n.nspname || '.' || c.relname AS selectable_relation
FROM pg_catalog.pg_class c
JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r', 'v', 'm', 'f', 'p')
  AND n.nspname NOT IN ('pg_catalog', 'information_schema')
  AND has_table_privilege('__ROLE_NAME__', c.oid, 'SELECT')
ORDER BY 1;
