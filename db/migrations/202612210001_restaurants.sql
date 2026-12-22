-- migrate:up
GRANT SELECT ON public.schema_migrations TO ls_app;

CREATE FUNCTION public.current_restaurant() RETURNS pg_catalog.uuid
LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog
AS $$ SELECT NULLIF(pg_catalog.current_setting('app.restaurant_id', true), '')::pg_catalog.uuid $$;
REVOKE EXECUTE ON FUNCTION public.current_restaurant() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.current_restaurant() TO ls_app;

CREATE TABLE restaurant (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    name text NOT NULL,
    status text NOT NULL CHECK (status IN ('active','suspended','offboarded')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE location (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL REFERENCES restaurant(id),
    name text NOT NULL,
    address text NOT NULL,
    time_zone text NOT NULL,
    contact_number text NOT NULL,
    logicshades_number text UNIQUE CHECK (logicshades_number <> ''),
    public_code text COLLATE "C" NOT NULL UNIQUE
        CHECK (public_code ~ '^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$'),
    tax_rate_thousandths integer NOT NULL CHECK (tax_rate_thousandths >= 0),
    tax_method text NOT NULL CHECK (tax_method = 'subtotal_half_up'),
    preparation_minutes integer NOT NULL CHECK (preparation_minutes >= 0),
    automatic_acceptance_limit_cents bigint NOT NULL CHECK (automatic_acceptance_limit_cents >= 0),
    status text NOT NULL CHECK (status IN ('active','inactive')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (restaurant_id, id)
);
CREATE UNIQUE INDEX one_active_location ON location (restaurant_id) WHERE status = 'active';

CREATE FUNCTION public.keep_public_code() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog AS $$
BEGIN
    RAISE EXCEPTION 'Public code cannot change' USING ERRCODE = '23514';
END
$$;
REVOKE EXECUTE ON FUNCTION public.keep_public_code() FROM PUBLIC;
CREATE TRIGGER keep_public_code BEFORE UPDATE ON location
    FOR EACH ROW WHEN (OLD.public_code IS DISTINCT FROM NEW.public_code)
    EXECUTE FUNCTION public.keep_public_code();

CREATE TABLE owner_account (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    restaurant_id uuid NOT NULL REFERENCES restaurant(id),
    name text NOT NULL,
    email text NOT NULL UNIQUE CHECK (email = lower(email)),
    status text NOT NULL CHECK (status IN ('active','disabled')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (restaurant_id, id)
);

CREATE TABLE admin_account (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    name text NOT NULL,
    email text NOT NULL UNIQUE CHECK (email = lower(email)),
    status text NOT NULL CHECK (status IN ('active','disabled')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE restaurant ENABLE ROW LEVEL SECURITY;
ALTER TABLE location ENABLE ROW LEVEL SECURITY;
ALTER TABLE owner_account ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant ON restaurant FOR ALL TO ls_app
    USING (id = public.current_restaurant()) WITH CHECK (id = public.current_restaurant());
CREATE POLICY tenant ON location FOR ALL TO ls_app
    USING (restaurant_id = public.current_restaurant()) WITH CHECK (restaurant_id = public.current_restaurant());
CREATE POLICY tenant ON owner_account FOR ALL TO ls_app
    USING (restaurant_id = public.current_restaurant()) WITH CHECK (restaurant_id = public.current_restaurant());
GRANT SELECT ON restaurant, location TO ls_app;

-- migrate:down
DROP TABLE admin_account, owner_account, location, restaurant;
DROP FUNCTION public.keep_public_code(), public.current_restaurant();
REVOKE SELECT ON public.schema_migrations FROM ls_app;
