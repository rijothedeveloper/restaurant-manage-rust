-- migrate:up
ALTER TABLE ordering_session
    ADD pickup_name text CHECK (char_length(pickup_name) BETWEEN 1 AND 60),
    ADD contact_number text CHECK (contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'),
    ADD allergy_answer text NOT NULL DEFAULT 'not_answered' CHECK (allergy_answer IN ('not_answered','yes','no','uncertain')),
    ADD allergy_answered_at timestamptz,
    ADD wants_texts boolean,
    ADD wants_texts_at timestamptz,
    ADD details_version integer NOT NULL DEFAULT 0 CHECK (details_version >= 0),
    ADD CHECK ((allergy_answer='not_answered') = (allergy_answered_at IS NULL)),
    ADD CHECK ((wants_texts IS NULL) = (wants_texts_at IS NULL));

CREATE TABLE quote (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    ordering_session_id uuid NOT NULL,
    revision integer NOT NULL CHECK (revision >= 1),
    status text NOT NULL CHECK (status IN ('current','superseded')),
    subtotal_cents bigint NOT NULL CHECK (subtotal_cents >= 0),
    taxable_subtotal_cents bigint NOT NULL CHECK (taxable_subtotal_cents BETWEEN 0 AND subtotal_cents),
    tax_cents bigint NOT NULL CHECK (tax_cents >= 0),
    total_cents bigint NOT NULL CHECK (total_cents >= 0 AND total_cents = subtotal_cents + tax_cents),
    tax_rate_thousandths integer NOT NULL CHECK (tax_rate_thousandths >= 0),
    tax_method text NOT NULL CHECK (tax_method='subtotal_half_up'),
    preparation_minutes integer NOT NULL CHECK (preparation_minutes >= 0),
    problems jsonb NOT NULL CHECK (jsonb_typeof(problems)='array'),
    created_at timestamptz NOT NULL DEFAULT statement_timestamp(),
    UNIQUE (restaurant_id, location_id, id),
    UNIQUE (ordering_session_id, revision),
    FOREIGN KEY (restaurant_id, location_id, ordering_session_id) REFERENCES ordering_session (restaurant_id, location_id, id)
);
CREATE UNIQUE INDEX one_current_quote ON quote (ordering_session_id) WHERE status='current';

CREATE TABLE quote_line (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    quote_id uuid NOT NULL,
    position integer NOT NULL CHECK (position >= 0),
    menu_item_id uuid NOT NULL,
    item_name text NOT NULL,
    quantity bigint NOT NULL CHECK (quantity >= 1),
    base_price_cents bigint NOT NULL CHECK (base_price_cents >= 0),
    unit_price_cents bigint NOT NULL CHECK (unit_price_cents >= 0),
    line_total_cents bigint NOT NULL CHECK (line_total_cents >= 0),
    is_taxable boolean NOT NULL,
    options jsonb NOT NULL CHECK (jsonb_typeof(options)='array'),
    UNIQUE (quote_id, position),
    FOREIGN KEY (restaurant_id, location_id, quote_id) REFERENCES quote (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id, menu_item_id) REFERENCES menu_item (restaurant_id, location_id, id)
);

ALTER TABLE quote ENABLE ROW LEVEL SECURITY;
ALTER TABLE quote_line ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON quote FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
CREATE POLICY tenant ON quote_line FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT UPDATE (pickup_name, contact_number, allergy_answer, allergy_answered_at, wants_texts, wants_texts_at, details_version) ON ordering_session TO ls_app;
GRANT SELECT, INSERT, UPDATE (status) ON quote TO ls_app;
GRANT SELECT, INSERT ON quote_line TO ls_app;

-- migrate:down
DROP TABLE quote_line, quote;
ALTER TABLE ordering_session DROP pickup_name, DROP contact_number, DROP allergy_answer,
    DROP allergy_answered_at, DROP wants_texts, DROP wants_texts_at, DROP details_version;
