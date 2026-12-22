\getenv app_password APP_PASSWORD
\getenv migration_password MIGRATION_PASSWORD
-- Avoid echoing password-bearing statements even on setup failure.
SET log_min_error_statement = panic;
SELECT format('CREATE ROLE ls_app LOGIN PASSWORD %L', :'app_password')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname='ls_app') \gexec
SELECT format('CREATE ROLE ls_migrate LOGIN PASSWORD %L', :'migration_password')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname='ls_migrate') \gexec
SELECT 'CREATE ROLE ls_resolver NOLOGIN'
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname='ls_resolver') \gexec
SELECT 'CREATE DATABASE logicshades_dev OWNER ls_migrate'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname='logicshades_dev') \gexec
GRANT ls_resolver TO ls_migrate WITH INHERIT FALSE, SET TRUE, ADMIN FALSE;
