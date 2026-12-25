-- migrate:up
CREATE TABLE service_period (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    weekday integer NOT NULL CHECK (weekday BETWEEN 1 AND 7),
    opens_minute integer NOT NULL CHECK (opens_minute BETWEEN 0 AND 1439),
    closes_minute integer NOT NULL CHECK (closes_minute > opens_minute AND closes_minute <= opens_minute + 1440),
    ordering_starts_minute integer NOT NULL,
    ordering_stops_minute integer NOT NULL,
    CHECK (opens_minute <= ordering_starts_minute AND ordering_starts_minute < ordering_stops_minute
           AND ordering_stops_minute <= closes_minute),
    UNIQUE (restaurant_id, location_id, weekday, opens_minute),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

ALTER TABLE service_period ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON service_period FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON service_period TO ls_app;

-- migrate:down
DROP TABLE service_period;
