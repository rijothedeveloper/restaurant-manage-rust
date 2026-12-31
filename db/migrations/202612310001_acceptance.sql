-- migrate:up
ALTER TABLE quote
    DROP CONSTRAINT quote_status_check,
    ADD outcome text,
    ADD outcome_reason text,
    ADD decided_at timestamptz,
    ADD decided_contact_number text CHECK (decided_contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'),
    ADD CONSTRAINT quote_decision CHECK ((
        (status IN ('current','superseded') AND outcome IS NULL AND outcome_reason IS NULL
            AND decided_at IS NULL AND decided_contact_number IS NULL)
        OR (decided_at IS NOT NULL AND decided_contact_number IS NOT NULL AND (
            (status='accepted' AND outcome='accepted' AND outcome_reason IS NULL)
            OR (status='not_accepted' AND (
                (outcome='needs_staff' AND outcome_reason IN ('allergy','item_needs_staff','large_order'))
                OR (outcome='not_accepted' AND outcome_reason IN ('outside_hours','no_hours','closed_at_pickup'))
            ))
        ))
    ) IS TRUE);
CREATE UNIQUE INDEX one_accepted_quote ON quote (ordering_session_id) WHERE status='accepted';
CREATE INDEX quote_decisions ON quote (location_id, decided_contact_number, decided_at) WHERE outcome IS NOT NULL;
GRANT UPDATE (outcome,outcome_reason,decided_at,decided_contact_number) ON quote TO ls_app;

CREATE TABLE location_ordering_state (
    location_id uuid PRIMARY KEY,
    restaurant_id uuid NOT NULL,
    order_counter_date date,
    order_counter integer NOT NULL DEFAULT 0 CHECK (order_counter >= 0),
    change_counter bigint NOT NULL DEFAULT 0 CHECK (change_counter >= 0),
    CHECK ((order_counter=0) = (order_counter_date IS NULL)),
    UNIQUE (restaurant_id, location_id),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id,id)
);
GRANT UPDATE (order_counter_date,order_counter,change_counter) ON location_ordering_state TO ls_app;

CREATE TABLE customer_order (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    quote_id uuid NOT NULL UNIQUE,
    order_number integer NOT NULL CHECK (order_number >= 1),
    business_date date NOT NULL,
    status text NOT NULL CHECK (status IN ('accepted','acknowledged','ready','collected')),
    version integer NOT NULL CHECK (version >= 1),
    pickup_name text NOT NULL CHECK (char_length(pickup_name) BETWEEN 1 AND 60),
    contact_number text CHECK (contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$') NOT NULL,
    subtotal_cents bigint NOT NULL CHECK (subtotal_cents >= 0),
    taxable_subtotal_cents bigint NOT NULL CHECK (taxable_subtotal_cents BETWEEN 0 AND subtotal_cents),
    tax_cents bigint NOT NULL CHECK (tax_cents >= 0),
    total_cents bigint NOT NULL CHECK (total_cents >= 0 AND total_cents = subtotal_cents + tax_cents),
    tax_rate_thousandths integer NOT NULL CHECK (tax_rate_thousandths >= 0),
    tax_method text NOT NULL CHECK (tax_method='subtotal_half_up'),
    accepted_at timestamptz NOT NULL,
    pickup_at timestamptz NOT NULL CHECK (pickup_at >= accepted_at),
    UNIQUE (restaurant_id, location_id, id),
    UNIQUE (restaurant_id, location_id, business_date, order_number),
    FOREIGN KEY (restaurant_id, location_id, quote_id) REFERENCES quote (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location_ordering_state (restaurant_id, location_id)
);
GRANT UPDATE (version) ON customer_order TO ls_app;

CREATE TABLE order_line (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    order_id uuid NOT NULL,
    position integer NOT NULL CHECK (position >= 0),
    menu_item_id uuid NOT NULL,
    item_name text NOT NULL,
    quantity bigint NOT NULL CHECK (quantity >= 1),
    base_price_cents bigint NOT NULL CHECK (base_price_cents >= 0),
    unit_price_cents bigint NOT NULL CHECK (unit_price_cents >= 0),
    line_total_cents bigint NOT NULL CHECK (line_total_cents >= 0),
    is_taxable boolean NOT NULL,
    options jsonb NOT NULL CHECK (jsonb_typeof(options)='array'),
    UNIQUE (order_id, position),
    FOREIGN KEY (restaurant_id, location_id, order_id) REFERENCES customer_order (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id, menu_item_id) REFERENCES menu_item (restaurant_id, location_id, id)
);

CREATE TABLE order_event (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    order_id uuid NOT NULL,
    action text NOT NULL,
    from_status text,
    to_status text NOT NULL CHECK (to_status IN ('accepted','acknowledged','ready','collected')),
    allergy_answer text,
    order_version integer NOT NULL CHECK (order_version >= 1),
    ordering_session_id uuid NOT NULL,
    occurred_at timestamptz NOT NULL,
    CHECK ((
        (action='accepted' AND from_status IS NULL AND to_status='accepted' AND allergy_answer IS NULL AND order_version=1)
        OR (action='allergy_disclosed' AND from_status=to_status AND allergy_answer IN ('yes','uncertain'))
    ) IS TRUE),
    UNIQUE (order_id, order_version),
    FOREIGN KEY (restaurant_id, location_id, order_id) REFERENCES customer_order (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id, ordering_session_id) REFERENCES ordering_session (restaurant_id, location_id, id)
);
CREATE UNIQUE INDEX one_allergy_disclosure ON order_event (order_id) WHERE action='allergy_disclosed';

ALTER TABLE location_ordering_state ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON location_ordering_state FOR ALL TO ls_app
    USING (restaurant_id=current_restaurant()) WITH CHECK (restaurant_id=current_restaurant());
GRANT SELECT, INSERT ON location_ordering_state TO ls_app;

ALTER TABLE customer_order ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON customer_order FOR ALL TO ls_app
    USING (restaurant_id=current_restaurant()) WITH CHECK (restaurant_id=current_restaurant());
GRANT SELECT, INSERT ON customer_order TO ls_app;

ALTER TABLE order_line ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON order_line FOR ALL TO ls_app
    USING (restaurant_id=current_restaurant()) WITH CHECK (restaurant_id=current_restaurant());
GRANT SELECT, INSERT ON order_line TO ls_app;

ALTER TABLE order_event ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON order_event FOR ALL TO ls_app
    USING (restaurant_id=current_restaurant()) WITH CHECK (restaurant_id=current_restaurant());
GRANT SELECT, INSERT ON order_event TO ls_app;

-- migrate:down
DROP TABLE order_event, order_line, customer_order, location_ordering_state;
DROP INDEX one_accepted_quote, quote_decisions;
ALTER TABLE quote DROP CONSTRAINT quote_decision,
    DROP outcome, DROP outcome_reason, DROP decided_at, DROP decided_contact_number,
    ADD CONSTRAINT quote_status_check CHECK (status IN ('current','superseded'));
