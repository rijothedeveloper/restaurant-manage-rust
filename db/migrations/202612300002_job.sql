-- migrate:up
CREATE TABLE job (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    kind text NOT NULL CHECK (kind COLLATE "C" ~ '^[a-z][a-z0-9_]{0,39}$'),
    subject_kind text NOT NULL CHECK (subject_kind COLLATE "C" ~ '^[a-z][a-z0-9_]{0,39}$'),
    subject_id uuid NOT NULL,
    due_at timestamptz NOT NULL,
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'done', 'failed')),
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts BETWEEN 0 AND max_attempts),
    max_attempts integer NOT NULL CHECK (max_attempts BETWEEN 1 AND 100),
    claim_id uuid,
    claim_expires_at timestamptz,
    error_note text CHECK (error_note COLLATE "C" ~
        '^(error:[a-z][a-z0-9_]{0,39}|(database|unavailable):([A-Z0-9]{5}|pool_timeout|io|none)|panic|timeout|abandoned)$'),
    created_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    updated_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    CHECK ((claim_id IS NULL) = (claim_expires_at IS NULL)),
    CHECK (status = 'pending' OR claim_id IS NULL),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);
CREATE INDEX job_pending ON job (due_at, id) WHERE status = 'pending';

ALTER TABLE job ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON job FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT, INSERT, UPDATE (due_at, status, attempts, claim_id, claim_expires_at, error_note, updated_at)
    ON job TO ls_app;
GRANT SELECT (id, restaurant_id, kind, due_at, status, claim_expires_at) ON job TO ls_resolver;
CREATE POLICY lookup ON job FOR SELECT TO ls_resolver USING (true);

GRANT CREATE ON SCHEMA public TO ls_resolver;
CREATE FUNCTION public.due_jobs(kinds text[])
RETURNS TABLE (job_id uuid, restaurant_id uuid, kind text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
    SELECT j.id, j.restaurant_id, j.kind FROM public.job j
    WHERE j.kind = ANY(kinds) AND j.status = 'pending' AND j.due_at <= now()
        AND (j.claim_expires_at IS NULL OR j.claim_expires_at <= now())
    ORDER BY j.due_at, j.id LIMIT 100
$$;

REVOKE EXECUTE ON FUNCTION public.due_jobs(text[]) FROM PUBLIC, ls_migrate;
GRANT EXECUTE ON FUNCTION public.due_jobs(text[]) TO ls_app;
ALTER FUNCTION public.due_jobs(text[]) OWNER TO ls_resolver;
REVOKE CREATE ON SCHEMA public FROM ls_resolver;

-- migrate:down
SET LOCAL ROLE ls_resolver;
DROP FUNCTION public.due_jobs(text[]);
RESET ROLE;
DROP TABLE job;
