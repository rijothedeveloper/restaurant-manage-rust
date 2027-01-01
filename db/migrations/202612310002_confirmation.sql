-- migrate:up
ALTER TABLE quote
    ADD first_confirmed_at timestamptz,
    ADD confirmed_details_version integer CHECK (confirmed_details_version >= 0),
    ADD confirmed_contact_number text CHECK (confirmed_contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'),
    ADD CONSTRAINT confirmation_complete CHECK (
        num_nonnulls(first_confirmed_at, confirmed_details_version, confirmed_contact_number) IN (0,3)
    ),
    DROP CONSTRAINT quote_decision,
    ADD CONSTRAINT quote_decision CHECK ((
        (status='confirmation_expired' AND outcome='expired' AND outcome_reason IS NULL
            AND decided_at IS NOT NULL AND decided_contact_number IS NOT NULL AND first_confirmed_at IS NOT NULL)
        OR (status IN ('current','superseded') AND outcome IS NULL AND outcome_reason IS NULL
            AND decided_at IS NULL AND decided_contact_number IS NULL)
        OR (decided_at IS NOT NULL AND decided_contact_number IS NOT NULL AND (
            (status='accepted' AND outcome='accepted' AND outcome_reason IS NULL)
            OR (status='not_accepted' AND (
                (outcome='needs_staff' AND outcome_reason IN ('allergy','item_needs_staff','large_order'))
                OR (outcome='not_accepted' AND outcome_reason IN ('outside_hours','no_hours','closed_at_pickup'))
            ))
        ))
    ) IS TRUE);
CREATE INDEX confirmed_count ON quote(location_id, confirmed_contact_number, first_confirmed_at)
    WHERE first_confirmed_at IS NOT NULL;
CREATE INDEX pending_confirmations ON quote(id)
    WHERE first_confirmed_at IS NOT NULL AND status='current';
GRANT UPDATE (first_confirmed_at,confirmed_details_version,confirmed_contact_number) ON quote TO ls_app;
GRANT SELECT (id,restaurant_id,location_id,status,first_confirmed_at) ON quote TO ls_resolver;
CREATE POLICY lookup ON quote FOR SELECT TO ls_resolver USING (true);

GRANT CREATE ON SCHEMA public TO ls_resolver;
CREATE FUNCTION public.overdue_confirmations(older_than interval, after uuid)
RETURNS TABLE (quote_id uuid, restaurant_id uuid, location_id uuid)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
    SELECT q.id,q.restaurant_id,q.location_id FROM public.quote q
    WHERE q.status='current' AND q.first_confirmed_at <= statement_timestamp() - $1
      AND ($2 IS NULL OR q.id > $2)
    ORDER BY q.id LIMIT 100
$$;
REVOKE EXECUTE ON FUNCTION public.overdue_confirmations(interval,uuid) FROM PUBLIC,ls_migrate;
GRANT EXECUTE ON FUNCTION public.overdue_confirmations(interval,uuid) TO ls_app;
ALTER FUNCTION public.overdue_confirmations(interval,uuid) OWNER TO ls_resolver;
REVOKE CREATE ON SCHEMA public FROM ls_resolver;

-- migrate:down
SET LOCAL ROLE ls_resolver;
DROP FUNCTION public.overdue_confirmations(interval,uuid);
RESET ROLE;
DROP POLICY lookup ON quote;
REVOKE SELECT (id,restaurant_id,location_id,status,first_confirmed_at) ON quote FROM ls_resolver;
ALTER TABLE quote DROP CONSTRAINT quote_decision,
    DROP COLUMN first_confirmed_at, DROP COLUMN confirmed_details_version, DROP COLUMN confirmed_contact_number,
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
