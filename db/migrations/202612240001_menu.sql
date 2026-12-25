-- migrate:up
CREATE TABLE menu_category (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    name text NOT NULL,
    display_order integer NOT NULL,
    is_archived boolean NOT NULL,
    UNIQUE (restaurant_id, location_id, id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

CREATE TABLE menu_item (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    menu_category_id uuid NOT NULL,
    name text NOT NULL,
    other_spoken_names text[] NOT NULL,
    description text NOT NULL,
    display_order integer NOT NULL,
    base_price_cents bigint NOT NULL CHECK (base_price_cents >= 0),
    is_taxable boolean NOT NULL,
    is_staff_needed boolean NOT NULL,
    dietary_labels text[] NOT NULL,
    sold_out_state text NOT NULL CHECK (sold_out_state IN ('available','business_day','until_restored')),
    sold_out_business_date date,
    is_archived boolean NOT NULL,
    CHECK ((sold_out_state = 'business_day') = (sold_out_business_date IS NOT NULL)),
    UNIQUE (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id, menu_category_id)
        REFERENCES menu_category (restaurant_id, location_id, id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

CREATE TABLE modifier_group (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    name text NOT NULL,
    min_options integer NOT NULL CHECK (min_options >= 0),
    max_options integer NOT NULL CHECK (max_options >= 1 AND max_options >= min_options),
    is_size boolean NOT NULL,
    CHECK (NOT is_size OR (min_options = 1 AND max_options = 1)),
    UNIQUE (restaurant_id, location_id, id),
    UNIQUE (restaurant_id, location_id, id, is_size),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

CREATE TABLE modifier_option (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    modifier_group_id uuid NOT NULL,
    name text NOT NULL,
    price_added_cents bigint NOT NULL CHECK (price_added_cents >= 0),
    display_order integer NOT NULL,
    is_archived boolean NOT NULL,
    FOREIGN KEY (restaurant_id, location_id, modifier_group_id)
        REFERENCES modifier_group (restaurant_id, location_id, id),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

CREATE TABLE item_modifier_group (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    menu_item_id uuid NOT NULL,
    modifier_group_id uuid NOT NULL,
    is_size boolean NOT NULL,
    display_order integer NOT NULL,
    UNIQUE (restaurant_id, location_id, menu_item_id, modifier_group_id),
    FOREIGN KEY (restaurant_id, location_id, menu_item_id)
        REFERENCES menu_item (restaurant_id, location_id, id),
    FOREIGN KEY (restaurant_id, location_id, modifier_group_id, is_size)
        REFERENCES modifier_group (restaurant_id, location_id, id, is_size),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (restaurant_id, location_id) REFERENCES location (restaurant_id, id)
);

CREATE UNIQUE INDEX one_size_per_item ON item_modifier_group (restaurant_id, location_id, menu_item_id)
    WHERE is_size;

ALTER TABLE menu_category ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON menu_category FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON menu_category TO ls_app;

ALTER TABLE menu_item ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON menu_item FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON menu_item TO ls_app;

ALTER TABLE modifier_group ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON modifier_group FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON modifier_group TO ls_app;

ALTER TABLE modifier_option ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON modifier_option FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON modifier_option TO ls_app;

ALTER TABLE item_modifier_group ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON item_modifier_group FOR ALL TO ls_app
    USING (restaurant_id = current_restaurant()) WITH CHECK (restaurant_id = current_restaurant());
GRANT SELECT ON item_modifier_group TO ls_app;

-- migrate:down
DROP TABLE item_modifier_group;
DROP TABLE modifier_option;
DROP TABLE modifier_group;
DROP TABLE menu_item;
DROP TABLE menu_category;
