INSERT INTO restaurant (id, name, status) VALUES
    ('01900000-0000-7000-8000-000000000001','All Hours','active'),
    ('01900000-0000-7000-8000-000000000002','Night Owl','active'),
    ('01900000-0000-7000-8000-000000000003','Closed Cafe','active')
ON CONFLICT (id) DO UPDATE SET name = excluded.name, status = excluded.status, updated_at = now()
WHERE (restaurant.name, restaurant.status) IS DISTINCT FROM (excluded.name, excluded.status);
