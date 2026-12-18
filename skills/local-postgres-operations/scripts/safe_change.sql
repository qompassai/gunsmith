-- A live schema change that gives up instead of queueing behind a long query.
-- Run with: psql -X -v ON_ERROR_STOP=1 -f safe_change.sql
SET lock_timeout = '2s';
SET statement_timeout = '30s';
BEGIN;
ALTER TABLE dive ADD COLUMN diver text;
ALTER TABLE dive ADD CONSTRAINT dive_diver_set CHECK (diver IS NOT NULL) NOT VALID;
COMMIT;
-- Backfill in small batches here, each in its own transaction. Then:
-- ALTER TABLE dive VALIDATE CONSTRAINT dive_diver_set;
