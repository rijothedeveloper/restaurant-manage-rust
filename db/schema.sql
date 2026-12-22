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
-- Name: location location_logicshades_number_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_logicshades_number_key UNIQUE (logicshades_number);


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
-- Name: one_active_location; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX one_active_location ON public.location USING btree (restaurant_id) WHERE (status = 'active'::text);


--
-- Name: location keep_public_code; Type: TRIGGER; Schema: public; Owner: -
--

CREATE TRIGGER keep_public_code BEFORE UPDATE ON public.location FOR EACH ROW WHEN ((old.public_code IS DISTINCT FROM new.public_code)) EXECUTE FUNCTION public.keep_public_code();


--
-- Name: location location_restaurant_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.location
    ADD CONSTRAINT location_restaurant_id_fkey FOREIGN KEY (restaurant_id) REFERENCES public.restaurant(id);


--
-- Name: owner_account owner_account_restaurant_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.owner_account
    ADD CONSTRAINT owner_account_restaurant_id_fkey FOREIGN KEY (restaurant_id) REFERENCES public.restaurant(id);


--
-- Name: location; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.location ENABLE ROW LEVEL SECURITY;

--
-- Name: location lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.location FOR SELECT TO ls_resolver USING (true);


--
-- Name: restaurant lookup; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY lookup ON public.restaurant FOR SELECT TO ls_resolver USING (true);


--
-- Name: owner_account; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.owner_account ENABLE ROW LEVEL SECURITY;

--
-- Name: restaurant; Type: ROW SECURITY; Schema: public; Owner: -
--

ALTER TABLE public.restaurant ENABLE ROW LEVEL SECURITY;

--
-- Name: location tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.location TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: owner_account tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.owner_account TO ls_app USING ((restaurant_id = public.current_restaurant())) WITH CHECK ((restaurant_id = public.current_restaurant()));


--
-- Name: restaurant tenant; Type: POLICY; Schema: public; Owner: -
--

CREATE POLICY tenant ON public.restaurant TO ls_app USING ((id = public.current_restaurant())) WITH CHECK ((id = public.current_restaurant()));


--
-- PostgreSQL database dump complete
--

\unrestrict dbmate


--
-- Dbmate schema migrations
--

INSERT INTO public.schema_migrations (version) VALUES
    ('202612210001'),
    ('202612210002');
