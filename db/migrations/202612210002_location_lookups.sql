-- migrate:up
GRANT SELECT (id, status) ON restaurant TO ls_resolver;
GRANT SELECT (id, restaurant_id, public_code, status) ON location TO ls_resolver;
CREATE POLICY lookup ON restaurant FOR SELECT TO ls_resolver USING (true);
CREATE POLICY lookup ON location FOR SELECT TO ls_resolver USING (true);

GRANT CREATE ON SCHEMA public TO ls_resolver;

CREATE FUNCTION public.location_by_code(code text)
RETURNS TABLE (location_id uuid, restaurant_id uuid, active boolean)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
    SELECT l.id, l.restaurant_id, l.status = 'active'
    FROM public.location l WHERE l.public_code = code
$$;

CREATE FUNCTION public.active_locations()
RETURNS TABLE (location_id uuid, restaurant_id uuid)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
    SELECT l.id, l.restaurant_id FROM public.location l
    JOIN public.restaurant r ON r.id = l.restaurant_id
    WHERE l.status = 'active' AND r.status = 'active'
$$;

-- Remove the owner's explicit ACL entry before ownership passes to the resolver.
REVOKE EXECUTE ON FUNCTION public.location_by_code(text), public.active_locations() FROM PUBLIC, ls_migrate;
GRANT EXECUTE ON FUNCTION public.location_by_code(text), public.active_locations() TO ls_app;
ALTER FUNCTION public.location_by_code(text) OWNER TO ls_resolver;
ALTER FUNCTION public.active_locations() OWNER TO ls_resolver;
REVOKE CREATE ON SCHEMA public FROM ls_resolver;

-- migrate:down
SET LOCAL ROLE ls_resolver;
DROP FUNCTION public.location_by_code(text), public.active_locations();
RESET ROLE;
DROP POLICY lookup ON restaurant;
DROP POLICY lookup ON location;
REVOKE SELECT (id, status) ON restaurant FROM ls_resolver;
REVOKE SELECT (id, restaurant_id, public_code, status) ON location FROM ls_resolver;
