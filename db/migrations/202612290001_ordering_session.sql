-- migrate:up
CREATE TABLE ordering_session (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    credential_hash bytea NOT NULL UNIQUE CHECK (octet_length(credential_hash) = 32),
    created_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    last_used_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    CHECK (last_used_at >= created_at),
    UNIQUE (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

ALTER TABLE ordering_session ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON ordering_session FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT, INSERT, UPDATE (last_used_at) ON ordering_session TO ls_app;

-- migrate:down
DROP TABLE ordering_session;
