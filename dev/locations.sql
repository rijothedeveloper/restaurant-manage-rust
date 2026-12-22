INSERT INTO location AS l (id, restaurant_id, name, public_code, status, address, time_zone,
    contact_number, logicshades_number, tax_rate_thousandths, tax_method, preparation_minutes,
    automatic_acceptance_limit_cents) VALUES
    ('01900000-0000-7000-8001-000000000001','01900000-0000-7000-8000-000000000001',
     'Main','all-hours','active','1 Demo St','America/Los_Angeles','+12025550101',NULL,9375,'subtotal_half_up',15,5000),
    ('01900000-0000-7000-8001-000000000002','01900000-0000-7000-8000-000000000001',
     'Annex','annex','inactive','2 Demo St','America/Los_Angeles','+12025550102',NULL,9375,'subtotal_half_up',15,5000),
    ('01900000-0000-7000-8001-000000000003','01900000-0000-7000-8000-000000000002',
     'Downtown','night-owl','active','3 Demo St','America/Chicago','+12025550103',NULL,8250,'subtotal_half_up',20,7500),
    ('01900000-0000-7000-8001-000000000004','01900000-0000-7000-8000-000000000003',
     'Park','closed-cafe','active','4 Demo St','America/New_York','+12025550104',NULL,8000,'subtotal_half_up',10,3000)
ON CONFLICT (id) DO UPDATE SET
    (restaurant_id,name,public_code,status,address,time_zone,contact_number,logicshades_number,
     tax_rate_thousandths,tax_method,preparation_minutes,automatic_acceptance_limit_cents,updated_at) =
    (excluded.restaurant_id,excluded.name,excluded.public_code,excluded.status,excluded.address,
     excluded.time_zone,excluded.contact_number,excluded.logicshades_number,excluded.tax_rate_thousandths,
     excluded.tax_method,excluded.preparation_minutes,excluded.automatic_acceptance_limit_cents,now())
WHERE (l.restaurant_id,l.name,l.public_code,l.status,l.address,l.time_zone,l.contact_number,
       l.logicshades_number,l.tax_rate_thousandths,l.tax_method,l.preparation_minutes,l.automatic_acceptance_limit_cents)
   IS DISTINCT FROM
      (excluded.restaurant_id,excluded.name,excluded.public_code,excluded.status,excluded.address,
       excluded.time_zone,excluded.contact_number,excluded.logicshades_number,excluded.tax_rate_thousandths,
       excluded.tax_method,excluded.preparation_minutes,excluded.automatic_acceptance_limit_cents);
