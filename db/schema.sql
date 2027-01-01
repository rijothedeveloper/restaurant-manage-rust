\restrict dbmate

-- Dumped from database version 18.7 (Debian 18.7-1.pgdg13+5)
-- Dumped by pg_dump version 18.7 (Homebrew)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: active_locations(); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.active_locations() RETURNS TABLE(location_id uuid, restaurant_id uuid)
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'public'
    AS $$
    SELECT l.id, l.restaurant_id FROM public.location l
    JOIN public.restaurant r ON r.id = l.restaurant_id
    WHERE l.status = 'active' AND r.status = 'active'
$$;


--
-- Name: current_restaurant(); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.current_restaurant() RETURNS uuid
    LANGUAGE sql STABLE
    SET search_path TO 'pg_catalog'
    AS $$ SELECT NULLIF(pg_catalog.current_setting('app.restaurant_id', true), '')::pg_catalog.uuid $$;


--
-- Name: due_jobs(text[]); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.due_jobs(kinds text[]) RETURNS TABLE(job_id uuid, restaurant_id uuid, kind text)
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'public'
    AS $$
    SELECT j.id, j.restaurant_id, j.kind FROM public.job j
    WHERE j.kind = ANY(kinds) AND j.status = 'pending' AND j.due_at <= now()
        AND (j.claim_expires_at IS NULL OR j.claim_expires_at <= now())
    ORDER BY j.due_at, j.id LIMIT 100
$$;


--
-- Name: keep_public_code(); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.keep_public_code() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path TO 'pg_catalog'
    AS $$
BEGIN
    RAISE EXCEPTION 'Public code cannot change' USING ERRCODE = '23514';
END
$$;


--
-- Name: location_by_code(text); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.location_by_code(code text) RETURNS TABLE(location_id uuid, restaurant_id uuid, active boolean)
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'public'
    AS $$
    SELECT l.id, l.restaurant_id, l.status = 'active'
    FROM public.location l WHERE l.public_code = code
$$;


--
-- Name: overdue_confirmations(interval, uuid); Type: FUNCTION; Schema: public; Owner: -
--

CREATE FUNCTION public.overdue_confirmations(older_than interval, after uuid) RETURNS TABLE(quote_id uuid, restaurant_id uuid, location_id uuid)
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path TO 'pg_catalog', 'public'
    AS $_$
    SELECT q.id,q.restaurant_id,q.location_id FROM public.quote q
    WHERE q.status='current' AND q.first_confirmed_at <= statement_timestamp() - $1
      AND ($2 IS NULL OR q.id > $2)
    ORDER BY q.id LIMIT 100
$_$;


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: admin_account; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.admin_account (
    id uuid DEFAULT uuidv7() NOT NULL,
    name text NOT NULL,
    email text NOT NULL,
    status text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT admin_account_email_check CHECK ((email = lower(email))),
    CONSTRAINT admin_account_status_check CHECK ((status = ANY (ARRAY['active'::text, 'disabled'::text])))
);


--
-- Name: customer_order; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.customer_order (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    quote_id uuid NOT NULL,
    order_number integer NOT NULL,
    business_date date NOT NULL,
    status text NOT NULL,
    version integer NOT NULL,
    pickup_name text NOT NULL,
    contact_number text NOT NULL,
    subtotal_cents bigint NOT NULL,
    taxable_subtotal_cents bigint NOT NULL,
    tax_cents bigint NOT NULL,
    total_cents bigint NOT NULL,
    tax_rate_thousandths integer NOT NULL,
    tax_method text NOT NULL,
    accepted_at timestamp with time zone NOT NULL,
    pickup_at timestamp with time zone NOT NULL,
    CONSTRAINT customer_order_check CHECK (((taxable_subtotal_cents >= 0) AND (taxable_subtotal_cents <= subtotal_cents))),
    CONSTRAINT customer_order_check1 CHECK (((total_cents >= 0) AND (total_cents = (subtotal_cents + tax_cents)))),
    CONSTRAINT customer_order_check2 CHECK ((pickup_at >= accepted_at)),
    CONSTRAINT customer_order_contact_number_check CHECK ((contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'::text)),
    CONSTRAINT customer_order_order_number_check CHECK ((order_number >= 1)),
    CONSTRAINT customer_order_pickup_name_check CHECK (((char_length(pickup_name) >= 1) AND (char_length(pickup_name) <= 60))),
    CONSTRAINT customer_order_status_check CHECK ((status = ANY (ARRAY['accepted'::text, 'acknowledged'::text, 'ready'::text, 'collected'::text]))),
    CONSTRAINT customer_order_subtotal_cents_check CHECK ((subtotal_cents >= 0)),
    CONSTRAINT customer_order_tax_cents_check CHECK ((tax_cents >= 0)),
    CONSTRAINT customer_order_tax_method_check CHECK ((tax_method = 'subtotal_half_up'::text)),
    CONSTRAINT customer_order_tax_rate_thousandths_check CHECK ((tax_rate_thousandths >= 0)),
    CONSTRAINT customer_order_version_check CHECK ((version >= 1))
);


--
-- Name: item_modifier_group; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.item_modifier_group (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    menu_item_id uuid NOT NULL,
    modifier_group_id uuid NOT NULL,
    is_size boolean NOT NULL,
    display_order integer NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: job; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.job (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    kind text NOT NULL,
    subject_kind text NOT NULL,
    subject_id uuid NOT NULL,
    due_at timestamp with time zone NOT NULL,
    status text DEFAULT 'pending'::text NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    max_attempts integer NOT NULL,
    claim_id uuid,
    claim_expires_at timestamp with time zone,
    error_note text,
    created_at timestamp with time zone DEFAULT statement_timestamp() NOT NULL,
    updated_at timestamp with time zone DEFAULT statement_timestamp() NOT NULL,
    CONSTRAINT job_check CHECK (((attempts >= 0) AND (attempts <= max_attempts))),
    CONSTRAINT job_check1 CHECK (((claim_id IS NULL) = (claim_expires_at IS NULL))),
    CONSTRAINT job_check2 CHECK (((status = 'pending'::text) OR (claim_id IS NULL))),
    CONSTRAINT job_error_note_check CHECK (((error_note COLLATE "C") ~ '^(error:[a-z][a-z0-9_]{0,39}|(database|unavailable):([A-Z0-9]{5}|pool_timeout|io|none)|panic|timeout|abandoned)$'::text)),
    CONSTRAINT job_kind_check CHECK (((kind COLLATE "C") ~ '^[a-z][a-z0-9_]{0,39}$'::text)),
    CONSTRAINT job_max_attempts_check CHECK (((max_attempts >= 1) AND (max_attempts <= 100))),
    CONSTRAINT job_status_check CHECK ((status = ANY (ARRAY['pending'::text, 'done'::text, 'failed'::text]))),
    CONSTRAINT job_subject_kind_check CHECK (((subject_kind COLLATE "C") ~ '^[a-z][a-z0-9_]{0,39}$'::text))
);


--
-- Name: location; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.location (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    name text NOT NULL,
    address text NOT NULL,
    time_zone text NOT NULL,
    contact_number text NOT NULL,
    logicshades_number text,
    public_code text NOT NULL COLLATE pg_catalog."C",
    tax_rate_thousandths integer NOT NULL,
    tax_method text NOT NULL,
    preparation_minutes integer NOT NULL,
    automatic_acceptance_limit_cents bigint NOT NULL,
    status text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT location_automatic_acceptance_limit_cents_check CHECK ((automatic_acceptance_limit_cents >= 0)),
    CONSTRAINT location_logicshades_number_check CHECK ((logicshades_number <> ''::text)),
    CONSTRAINT location_preparation_minutes_check CHECK ((preparation_minutes >= 0)),
    CONSTRAINT location_public_code_check CHECK ((public_code ~ '^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$'::text)),
    CONSTRAINT location_status_check CHECK ((status = ANY (ARRAY['active'::text, 'inactive'::text]))),
    CONSTRAINT location_tax_method_check CHECK ((tax_method = 'subtotal_half_up'::text)),
    CONSTRAINT location_tax_rate_thousandths_check CHECK ((tax_rate_thousandths >= 0))
);


--
-- Name: location_ordering_state; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.location_ordering_state (
    location_id uuid NOT NULL,
    restaurant_id uuid NOT NULL,
    order_counter_date date,
    order_counter integer DEFAULT 0 NOT NULL,
    change_counter bigint DEFAULT 0 NOT NULL,
    CONSTRAINT location_ordering_state_change_counter_check CHECK ((change_counter >= 0)),
    CONSTRAINT location_ordering_state_check CHECK (((order_counter = 0) = (order_counter_date IS NULL))),
    CONSTRAINT location_ordering_state_order_counter_check CHECK ((order_counter >= 0))
);


--
-- Name: menu_category; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.menu_category (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    name text NOT NULL,
    display_order integer NOT NULL,
    is_archived boolean NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: menu_item; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.menu_item (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    menu_category_id uuid NOT NULL,
    name text NOT NULL,
    other_spoken_names text[] NOT NULL,
    description text NOT NULL,
    display_order integer NOT NULL,
    base_price_cents bigint NOT NULL,
    is_taxable boolean NOT NULL,
    is_staff_needed boolean NOT NULL,
    dietary_labels text[] NOT NULL,
    sold_out_state text NOT NULL,
    sold_out_business_date date,
    is_archived boolean NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT menu_item_base_price_cents_check CHECK ((base_price_cents >= 0)),
    CONSTRAINT menu_item_check CHECK (((sold_out_state = 'business_day'::text) = (sold_out_business_date IS NOT NULL))),
    CONSTRAINT menu_item_sold_out_state_check CHECK ((sold_out_state = ANY (ARRAY['available'::text, 'business_day'::text, 'until_restored'::text])))
);


--
-- Name: modifier_group; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.modifier_group (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    name text NOT NULL,
    min_options integer NOT NULL,
    max_options integer NOT NULL,
    is_size boolean NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT modifier_group_check CHECK (((max_options >= 1) AND (max_options >= min_options))),
    CONSTRAINT modifier_group_check1 CHECK (((NOT is_size) OR ((min_options = 1) AND (max_options = 1)))),
    CONSTRAINT modifier_group_min_options_check CHECK ((min_options >= 0))
);


--
-- Name: modifier_option; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.modifier_option (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    modifier_group_id uuid NOT NULL,
    name text NOT NULL,
    price_added_cents bigint NOT NULL,
    display_order integer NOT NULL,
    is_archived boolean NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT modifier_option_price_added_cents_check CHECK ((price_added_cents >= 0))
);


--
-- Name: order_event; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.order_event (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    order_id uuid NOT NULL,
    action text NOT NULL,
    from_status text,
    to_status text NOT NULL,
    allergy_answer text,
    order_version integer NOT NULL,
    ordering_session_id uuid NOT NULL,
    occurred_at timestamp with time zone NOT NULL,
    CONSTRAINT order_event_check CHECK (((((action = 'accepted'::text) AND (from_status IS NULL) AND (to_status = 'accepted'::text) AND (allergy_answer IS NULL) AND (order_version = 1)) OR ((action = 'allergy_disclosed'::text) AND (from_status = to_status) AND (allergy_answer = ANY (ARRAY['yes'::text, 'uncertain'::text])))) IS TRUE)),
    CONSTRAINT order_event_order_version_check CHECK ((order_version >= 1)),
    CONSTRAINT order_event_to_status_check CHECK ((to_status = ANY (ARRAY['accepted'::text, 'acknowledged'::text, 'ready'::text, 'collected'::text])))
);


--
-- Name: order_line; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.order_line (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    order_id uuid NOT NULL,
    "position" integer NOT NULL,
    menu_item_id uuid NOT NULL,
    item_name text NOT NULL,
    quantity bigint NOT NULL,
    base_price_cents bigint NOT NULL,
    unit_price_cents bigint NOT NULL,
    line_total_cents bigint NOT NULL,
    is_taxable boolean NOT NULL,
    options jsonb NOT NULL,
    CONSTRAINT order_line_base_price_cents_check CHECK ((base_price_cents >= 0)),
    CONSTRAINT order_line_line_total_cents_check CHECK ((line_total_cents >= 0)),
    CONSTRAINT order_line_options_check CHECK ((jsonb_typeof(options) = 'array'::text)),
    CONSTRAINT order_line_position_check CHECK (("position" >= 0)),
    CONSTRAINT order_line_quantity_check CHECK ((quantity >= 1)),
    CONSTRAINT order_line_unit_price_cents_check CHECK ((unit_price_cents >= 0))
);


--
-- Name: ordering_session; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ordering_session (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    credential_hash bytea NOT NULL,
    created_at timestamp with time zone DEFAULT statement_timestamp() NOT NULL,
    last_used_at timestamp with time zone DEFAULT statement_timestamp() NOT NULL,
    pickup_name text,
    contact_number text,
    allergy_answer text DEFAULT 'not_answered'::text NOT NULL,
    allergy_answered_at timestamp with time zone,
    wants_texts boolean,
    wants_texts_at timestamp with time zone,
    details_version integer DEFAULT 0 NOT NULL,
    CONSTRAINT ordering_session_allergy_answer_check CHECK ((allergy_answer = ANY (ARRAY['not_answered'::text, 'yes'::text, 'no'::text, 'uncertain'::text]))),
    CONSTRAINT ordering_session_check CHECK ((last_used_at >= created_at)),
    CONSTRAINT ordering_session_check1 CHECK (((allergy_answer = 'not_answered'::text) = (allergy_answered_at IS NULL))),
    CONSTRAINT ordering_session_check2 CHECK (((wants_texts IS NULL) = (wants_texts_at IS NULL))),
    CONSTRAINT ordering_session_contact_number_check CHECK ((contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'::text)),
    CONSTRAINT ordering_session_credential_hash_check CHECK ((octet_length(credential_hash) = 32)),
    CONSTRAINT ordering_session_details_version_check CHECK ((details_version >= 0)),
    CONSTRAINT ordering_session_pickup_name_check CHECK (((char_length(pickup_name) >= 1) AND (char_length(pickup_name) <= 60)))
);


--
-- Name: owner_account; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.owner_account (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    name text NOT NULL,
    email text NOT NULL,
    status text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT owner_account_email_check CHECK ((email = lower(email))),
    CONSTRAINT owner_account_status_check CHECK ((status = ANY (ARRAY['active'::text, 'disabled'::text])))
);


--
-- Name: quote; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.quote (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    ordering_session_id uuid NOT NULL,
    revision integer NOT NULL,
    status text NOT NULL,
    subtotal_cents bigint NOT NULL,
    taxable_subtotal_cents bigint NOT NULL,
    tax_cents bigint NOT NULL,
    total_cents bigint NOT NULL,
    tax_rate_thousandths integer NOT NULL,
    tax_method text NOT NULL,
    preparation_minutes integer NOT NULL,
    problems jsonb NOT NULL,
    created_at timestamp with time zone DEFAULT statement_timestamp() NOT NULL,
    outcome text,
    outcome_reason text,
    decided_at timestamp with time zone,
    decided_contact_number text,
    first_confirmed_at timestamp with time zone,
    confirmed_details_version integer,
    confirmed_contact_number text,
    CONSTRAINT confirmation_complete CHECK ((num_nonnulls(first_confirmed_at, confirmed_details_version, confirmed_contact_number) = ANY (ARRAY[0, 3]))),
    CONSTRAINT quote_check CHECK (((taxable_subtotal_cents >= 0) AND (taxable_subtotal_cents <= subtotal_cents))),
    CONSTRAINT quote_check1 CHECK (((total_cents >= 0) AND (total_cents = (subtotal_cents + tax_cents)))),
    CONSTRAINT quote_confirmed_contact_number_check CHECK ((confirmed_contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'::text)),
    CONSTRAINT quote_confirmed_details_version_check CHECK ((confirmed_details_version >= 0)),
    CONSTRAINT quote_decided_contact_number_check CHECK ((decided_contact_number ~ '^[+]1[2-9][0-9]{2}[2-9][0-9]{6}$'::text)),
    CONSTRAINT quote_decision CHECK (((((status = 'confirmation_expired'::text) AND (outcome = 'expired'::text) AND (outcome_reason IS NULL) AND (decided_at IS NOT NULL) AND (decided_contact_number IS NOT NULL) AND (first_confirmed_at IS NOT NULL)) OR ((status = ANY (ARRAY['current'::text, 'superseded'::text])) AND (outcome IS NULL) AND (outcome_reason IS NULL) AND (decided_at IS NULL) AND (decided_contact_number IS NULL)) OR ((decided_at IS NOT NULL) AND (decided_contact_number IS NOT NULL) AND (((status = 'accepted'::text) AND (outcome = 'accepted'::text) AND (outcome_reason IS NULL)) OR ((status = 'not_accepted'::text) AND (((outcome = 'needs_staff'::text) AND (outcome_reason = ANY (ARRAY['allergy'::text, 'item_needs_staff'::text, 'large_order'::text]))) OR ((outcome = 'not_accepted'::text) AND (outcome_reason = ANY (ARRAY['outside_hours'::text, 'no_hours'::text, 'closed_at_pickup'::text])))))))) IS TRUE)),
    CONSTRAINT quote_preparation_minutes_check CHECK ((preparation_minutes >= 0)),
    CONSTRAINT quote_problems_check CHECK ((jsonb_typeof(problems) = 'array'::text)),
    CONSTRAINT quote_revision_check CHECK ((revision >= 1)),
    CONSTRAINT quote_subtotal_cents_check CHECK ((subtotal_cents >= 0)),
    CONSTRAINT quote_tax_cents_check CHECK ((tax_cents >= 0)),
    CONSTRAINT quote_tax_method_check CHECK ((tax_method = 'subtotal_half_up'::text)),
    CONSTRAINT quote_tax_rate_thousandths_check CHECK ((tax_rate_thousandths >= 0))
);


--
-- Name: quote_line; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.quote_line (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    quote_id uuid NOT NULL,
    "position" integer NOT NULL,
    menu_item_id uuid NOT NULL,
    item_name text NOT NULL,
    quantity bigint NOT NULL,
    base_price_cents bigint NOT NULL,
    unit_price_cents bigint NOT NULL,
    line_total_cents bigint NOT NULL,
    is_taxable boolean NOT NULL,
    options jsonb NOT NULL,
    CONSTRAINT quote_line_base_price_cents_check CHECK ((base_price_cents >= 0)),
    CONSTRAINT quote_line_line_total_cents_check CHECK ((line_total_cents >= 0)),
    CONSTRAINT quote_line_options_check CHECK ((jsonb_typeof(options) = 'array'::text)),
    CONSTRAINT quote_line_position_check CHECK (("position" >= 0)),
    CONSTRAINT quote_line_quantity_check CHECK ((quantity >= 1)),
    CONSTRAINT quote_line_unit_price_cents_check CHECK ((unit_price_cents >= 0))
);


--
-- Name: restaurant; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.restaurant (
    id uuid DEFAULT uuidv7() NOT NULL,
    name text NOT NULL,
    status text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT restaurant_status_check CHECK ((status = ANY (ARRAY['active'::text, 'suspended'::text, 'offboarded'::text])))
);


--
-- Name: schema_migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.schema_migrations (
    version character varying NOT NULL
);


--
-- Name: service_period; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.service_period (
    id uuid DEFAULT uuidv7() NOT NULL,
    restaurant_id uuid NOT NULL,
    location_id uuid NOT NULL,
    weekday integer NOT NULL,
    opens_minute integer NOT NULL,
    closes_minute integer NOT NULL,
    ordering_starts_minute integer NOT NULL,
    ordering_stops_minute integer NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT service_period_check CHECK (((closes_minute > opens_minute) AND (closes_minute <= (opens_minute + 1440)))),
    CONSTRAINT service_period_check1 CHECK (((opens_minute <= ordering_starts_minute) AND (ordering_starts_minute < ordering_stops_minute) AND (ordering_stops_minute <= closes_minute))),
    CONSTRAINT service_period_opens_minute_check CHECK (((opens_minute >= 0) AND (opens_minute <= 1439))),
    CONSTRAINT service_period_weekday_check CHECK (((weekday >= 1) AND (weekday <= 7)))
);


--
-- Name: admin_account admin_account_email_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.admin_account
    ADD CONSTRAINT admin_account_email_key UNIQUE (email);


--
-- Name: admin_account admin_account_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.admin_account
    ADD CONSTRAINT admin_account_pkey PRIMARY KEY (id);


--
-- Name: customer_order customer_order_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_pkey PRIMARY KEY (id);


--
-- Name: customer_order customer_order_quote_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_quote_id_key UNIQUE (quote_id);


--
-- Name: customer_order customer_order_restaurant_id_location_id_business_date_orde_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_restaurant_id_location_id_business_date_orde_key UNIQUE (restaurant_id, location_id, business_date, order_number);


--
-- Name: customer_order customer_order_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: item_modifier_group item_modifier_group_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.item_modifier_group
    ADD CONSTRAINT item_modifier_group_pkey PRIMARY KEY (id);


--
-- Name: item_modifier_group item_modifier_group_restaurant_id_location_id_menu_item_id__key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.item_modifier_group
    ADD CONSTRAINT item_modifier_group_restaurant_id_location_id_menu_item_id__key UNIQUE (restaurant_id, location_id, menu_item_id, modifier_group_id);


--
-- Name: job job_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.job
    ADD CONSTRAINT job_pkey PRIMARY KEY (id);


--
-- Name: location location_logicshades_number_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_logicshades_number_key UNIQUE (logicshades_number);


--
-- Name: location_ordering_state location_ordering_state_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location_ordering_state
    ADD CONSTRAINT location_ordering_state_pkey PRIMARY KEY (location_id);


--
-- Name: location_ordering_state location_ordering_state_restaurant_id_location_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location_ordering_state
    ADD CONSTRAINT location_ordering_state_restaurant_id_location_id_key UNIQUE (restaurant_id, location_id);


--
-- Name: location location_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_pkey PRIMARY KEY (id);


--
-- Name: location location_public_code_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_public_code_key UNIQUE (public_code);


--
-- Name: location location_restaurant_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_restaurant_id_id_key UNIQUE (restaurant_id, id);


--
-- Name: menu_category menu_category_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_category
    ADD CONSTRAINT menu_category_pkey PRIMARY KEY (id);


--
-- Name: menu_category menu_category_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_category
    ADD CONSTRAINT menu_category_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: menu_item menu_item_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_item
    ADD CONSTRAINT menu_item_pkey PRIMARY KEY (id);


--
-- Name: menu_item menu_item_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_item
    ADD CONSTRAINT menu_item_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: modifier_group modifier_group_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_group
    ADD CONSTRAINT modifier_group_pkey PRIMARY KEY (id);


--
-- Name: modifier_group modifier_group_restaurant_id_location_id_id_is_size_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_group
    ADD CONSTRAINT modifier_group_restaurant_id_location_id_id_is_size_key UNIQUE (restaurant_id, location_id, id, is_size);


--
-- Name: modifier_group modifier_group_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_group
    ADD CONSTRAINT modifier_group_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: modifier_option modifier_option_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_option
    ADD CONSTRAINT modifier_option_pkey PRIMARY KEY (id);


--
-- Name: order_event order_event_order_id_order_version_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_event
    ADD CONSTRAINT order_event_order_id_order_version_key UNIQUE (order_id, order_version);


--
-- Name: order_event order_event_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_event
    ADD CONSTRAINT order_event_pkey PRIMARY KEY (id);


--
-- Name: order_line order_line_order_id_position_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_line
    ADD CONSTRAINT order_line_order_id_position_key UNIQUE (order_id, "position");


--
-- Name: order_line order_line_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_line
    ADD CONSTRAINT order_line_pkey PRIMARY KEY (id);


--
-- Name: ordering_session ordering_session_credential_hash_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ordering_session
    ADD CONSTRAINT ordering_session_credential_hash_key UNIQUE (credential_hash);


--
-- Name: ordering_session ordering_session_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ordering_session
    ADD CONSTRAINT ordering_session_pkey PRIMARY KEY (id);


--
-- Name: ordering_session ordering_session_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ordering_session
    ADD CONSTRAINT ordering_session_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: owner_account owner_account_email_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.owner_account
    ADD CONSTRAINT owner_account_email_key UNIQUE (email);


--
-- Name: owner_account owner_account_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.owner_account
    ADD CONSTRAINT owner_account_pkey PRIMARY KEY (id);


--
-- Name: owner_account owner_account_restaurant_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.owner_account
    ADD CONSTRAINT owner_account_restaurant_id_id_key UNIQUE (restaurant_id, id);


--
-- Name: quote_line quote_line_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote_line
    ADD CONSTRAINT quote_line_pkey PRIMARY KEY (id);


--
-- Name: quote_line quote_line_quote_id_position_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote_line
    ADD CONSTRAINT quote_line_quote_id_position_key UNIQUE (quote_id, "position");


--
-- Name: quote quote_ordering_session_id_revision_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote
    ADD CONSTRAINT quote_ordering_session_id_revision_key UNIQUE (ordering_session_id, revision);


--
-- Name: quote quote_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote
    ADD CONSTRAINT quote_pkey PRIMARY KEY (id);


--
-- Name: quote quote_restaurant_id_location_id_id_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote
    ADD CONSTRAINT quote_restaurant_id_location_id_id_key UNIQUE (restaurant_id, location_id, id);


--
-- Name: restaurant restaurant_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.restaurant
    ADD CONSTRAINT restaurant_pkey PRIMARY KEY (id);


--
-- Name: schema_migrations schema_migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schema_migrations
    ADD CONSTRAINT schema_migrations_pkey PRIMARY KEY (version);


--
-- Name: service_period service_period_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.service_period
    ADD CONSTRAINT service_period_pkey PRIMARY KEY (id);


--
-- Name: service_period service_period_restaurant_id_location_id_weekday_opens_minu_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.service_period
    ADD CONSTRAINT service_period_restaurant_id_location_id_weekday_opens_minu_key UNIQUE (restaurant_id, location_id, weekday, opens_minute);


--
-- Name: confirmed_count; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX confirmed_count ON public.quote USING btree (location_id, confirmed_contact_number, first_confirmed_at) WHERE (first_confirmed_at IS NOT NULL);


--
-- Name: job_pending; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX job_pending ON public.job USING btree (due_at, id) WHERE (status = 'pending'::text);


--
-- Name: one_accepted_quote; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_accepted_quote ON public.quote USING btree (ordering_session_id) WHERE (status = 'accepted'::text);


--
-- Name: one_active_location; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_active_location ON public.location USING btree (restaurant_id) WHERE (status = 'active'::text);


--
-- Name: one_allergy_disclosure; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_allergy_disclosure ON public.order_event USING btree (order_id) WHERE (action = 'allergy_disclosed'::text);


--
-- Name: one_current_quote; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_current_quote ON public.quote USING btree (ordering_session_id) WHERE (status = 'current'::text);


--
-- Name: one_size_per_item; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_size_per_item ON public.item_modifier_group USING btree (restaurant_id, location_id, menu_item_id) WHERE is_size;


--
-- Name: pending_confirmations; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX pending_confirmations ON public.quote USING btree (id) WHERE ((first_confirmed_at IS NOT NULL) AND (status = 'current'::text));


--
-- Name: quote_decisions; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX quote_decisions ON public.quote USING btree (location_id, decided_contact_number, decided_at) WHERE (outcome IS NOT NULL);


--
-- Name: location keep_public_code; Type: TRIGGER; Schema: public; Owner: -
--

CREATE TRIGGER keep_public_code BEFORE UPDATE ON public.location FOR EACH ROW WHEN ((old.public_code IS DISTINCT FROM new.public_code)) EXECUTE FUNCTION public.keep_public_code();


--
-- Name: customer_order customer_order_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location_ordering_state(restaurant_id, location_id);


--
-- Name: customer_order customer_order_restaurant_id_location_id_quote_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_order
    ADD CONSTRAINT customer_order_restaurant_id_location_id_quote_id_fkey FOREIGN KEY (restaurant_id, location_id, quote_id) REFERENCES public.quote(restaurant_id, location_id, id);


--
-- Name: item_modifier_group item_modifier_group_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.item_modifier_group
    ADD CONSTRAINT item_modifier_group_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: item_modifier_group item_modifier_group_restaurant_id_location_id_menu_item_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.item_modifier_group
    ADD CONSTRAINT item_modifier_group_restaurant_id_location_id_menu_item_id_fkey FOREIGN KEY (restaurant_id, location_id, menu_item_id) REFERENCES public.menu_item(restaurant_id, location_id, id);


--
-- Name: item_modifier_group item_modifier_group_restaurant_id_location_id_modifier_gro_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.item_modifier_group
    ADD CONSTRAINT item_modifier_group_restaurant_id_location_id_modifier_gro_fkey FOREIGN KEY (restaurant_id, location_id, modifier_group_id, is_size) REFERENCES public.modifier_group(restaurant_id, location_id, id, is_size);


--
-- Name: job job_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.job
    ADD CONSTRAINT job_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: location_ordering_state location_ordering_state_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location_ordering_state
    ADD CONSTRAINT location_ordering_state_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: location location_restaurant_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_restaurant_id_fkey FOREIGN KEY (restaurant_id) REFERENCES public.restaurant(id);


--
-- Name: menu_category menu_category_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_category
    ADD CONSTRAINT menu_category_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: menu_item menu_item_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_item
    ADD CONSTRAINT menu_item_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: menu_item menu_item_restaurant_id_location_id_menu_category_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.menu_item
    ADD CONSTRAINT menu_item_restaurant_id_location_id_menu_category_id_fkey FOREIGN KEY (restaurant_id, location_id, menu_category_id) REFERENCES public.menu_category(restaurant_id, location_id, id);


--
-- Name: modifier_group modifier_group_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_group
    ADD CONSTRAINT modifier_group_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: modifier_option modifier_option_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_option
    ADD CONSTRAINT modifier_option_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: modifier_option modifier_option_restaurant_id_location_id_modifier_group_i_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.modifier_option
    ADD CONSTRAINT modifier_option_restaurant_id_location_id_modifier_group_i_fkey FOREIGN KEY (restaurant_id, location_id, modifier_group_id) REFERENCES public.modifier_group(restaurant_id, location_id, id);


--
-- Name: order_event order_event_restaurant_id_location_id_order_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_event
    ADD CONSTRAINT order_event_restaurant_id_location_id_order_id_fkey FOREIGN KEY (restaurant_id, location_id, order_id) REFERENCES public.customer_order(restaurant_id, location_id, id);


--
-- Name: order_event order_event_restaurant_id_location_id_ordering_session_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_event
    ADD CONSTRAINT order_event_restaurant_id_location_id_ordering_session_id_fkey FOREIGN KEY (restaurant_id, location_id, ordering_session_id) REFERENCES public.ordering_session(restaurant_id, location_id, id);


--
-- Name: order_line order_line_restaurant_id_location_id_menu_item_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_line
    ADD CONSTRAINT order_line_restaurant_id_location_id_menu_item_id_fkey FOREIGN KEY (restaurant_id, location_id, menu_item_id) REFERENCES public.menu_item(restaurant_id, location_id, id);


--
-- Name: order_line order_line_restaurant_id_location_id_order_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.order_line
    ADD CONSTRAINT order_line_restaurant_id_location_id_order_id_fkey FOREIGN KEY (restaurant_id, location_id, order_id) REFERENCES public.customer_order(restaurant_id, location_id, id);


--
-- Name: ordering_session ordering_session_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ordering_session
    ADD CONSTRAINT ordering_session_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: owner_account owner_account_restaurant_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.owner_account
    ADD CONSTRAINT owner_account_restaurant_id_fkey FOREIGN KEY (restaurant_id) REFERENCES public.restaurant(id);


--
-- Name: quote_line quote_line_restaurant_id_location_id_menu_item_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote_line
    ADD CONSTRAINT quote_line_restaurant_id_location_id_menu_item_id_fkey FOREIGN KEY (restaurant_id, location_id, menu_item_id) REFERENCES public.menu_item(restaurant_id, location_id, id);


--
-- Name: quote_line quote_line_restaurant_id_location_id_quote_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote_line
    ADD CONSTRAINT quote_line_restaurant_id_location_id_quote_id_fkey FOREIGN KEY (restaurant_id, location_id, quote_id) REFERENCES public.quote(restaurant_id, location_id, id);


--
-- Name: quote quote_restaurant_id_location_id_ordering_session_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.quote
    ADD CONSTRAINT quote_restaurant_id_location_id_ordering_session_id_fkey FOREIGN KEY (restaurant_id, location_id, ordering_session_id) REFERENCES public.ordering_session(restaurant_id, location_id, id);


--
-- Name: service_period service_period_restaurant_id_location_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.service_period
    ADD CONSTRAINT service_period_restaurant_id_location_id_fkey FOREIGN KEY (restaurant_id, location_id) REFERENCES public.location(restaurant_id, id);


--
-- Name: customer_order; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.customer_order ENABLE ROW LEVEL SECURITY;

--
-- Name: item_modifier_group; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.item_modifier_group ENABLE ROW LEVEL SECURITY;

--
-- Name: job; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.job ENABLE ROW LEVEL SECURITY;

--
-- Name: location; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.location ENABLE ROW LEVEL SECURITY;

--
-- Name: location_ordering_state; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.location_ordering_state ENABLE ROW LEVEL SECURITY;

--
-- Name: job lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.job FOR SELECT TO ls_resolver USING (true);


--
-- Name: location lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.location FOR SELECT TO ls_resolver USING (true);


--
-- Name: quote lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.quote FOR SELECT TO ls_resolver USING (true);


--
-- Name: restaurant lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.restaurant FOR SELECT TO ls_resolver USING (true);


--
-- Name: menu_category; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.menu_category ENABLE ROW LEVEL SECURITY;

--
-- Name: menu_item; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.menu_item ENABLE ROW LEVEL SECURITY;

--
-- Name: modifier_group; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.modifier_group ENABLE ROW LEVEL SECURITY;

--
-- Name: modifier_option; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.modifier_option ENABLE ROW LEVEL SECURITY;

--
-- Name: order_event; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.order_event ENABLE ROW LEVEL SECURITY;

--
-- Name: order_line; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.order_line ENABLE ROW LEVEL SECURITY;

--
-- Name: ordering_session; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.ordering_session ENABLE ROW LEVEL SECURITY;

--
-- Name: owner_account; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.owner_account ENABLE ROW LEVEL SECURITY;

--
-- Name: quote; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.quote ENABLE ROW LEVEL SECURITY;

--
-- Name: quote_line; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.quote_line ENABLE ROW LEVEL SECURITY;

--
-- Name: restaurant; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.restaurant ENABLE ROW LEVEL SECURITY;

--
-- Name: service_period; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.service_period ENABLE ROW LEVEL SECURITY;

--
-- Name: customer_order tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.customer_order TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: item_modifier_group tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.item_modifier_group TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: job tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.job TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: location tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.location TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: location_ordering_state tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.location_ordering_state TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: menu_category tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.menu_category TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: menu_item tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.menu_item TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: modifier_group tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.modifier_group TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: modifier_option tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.modifier_option TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: order_event tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.order_event TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: order_line tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.order_line TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: ordering_session tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.ordering_session TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: owner_account tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.owner_account TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: quote tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.quote TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: quote_line tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.quote_line TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: restaurant tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.restaurant TO ls_app USING ((id = public.current_restaurant())) WITH CHECK ((id = public.current_restaurant()));


--
-- Name: service_period tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.service_period TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- PostgreSQL database dump complete
--

\unrestrict dbmate


--
-- Dbmate schema migrations
--

INSERT INTO public.schema_migrations (version) VALUES
    ('202612210001'),
    ('202612210002'),
    ('202612240001'),
    ('202612240002'),
    ('202612290001'),
    ('202612300001'),
    ('202612300002'),
    ('202612310001'),
    ('202612310002');
