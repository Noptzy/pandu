\getenv migrator_password MIGRATOR_DB_PASSWORD
\getenv api_password API_DB_PASSWORD
\getenv worker_password WORKER_DB_PASSWORD
\getenv backup_password BACKUP_DB_PASSWORD
\getenv database PGDATABASE

SET client_min_messages = warning;

SELECT format('CREATE ROLE %I', wanted)
FROM unnest(ARRAY['pandu_migrator', 'pandu_api', 'pandu_worker', 'pandu_backup']) AS wanted
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = wanted)
\gexec

ALTER ROLE pandu_migrator WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION PASSWORD :'migrator_password';
ALTER ROLE pandu_api WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION PASSWORD :'api_password';
ALTER ROLE pandu_worker WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION PASSWORD :'worker_password';
ALTER ROLE pandu_backup WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION BYPASSRLS PASSWORD :'backup_password';

GRANT pg_read_all_data TO pandu_backup;

REVOKE ALL ON DATABASE :"database" FROM PUBLIC;
GRANT CONNECT ON DATABASE :"database" TO pandu_migrator, pandu_api, pandu_worker, pandu_backup;

ALTER SCHEMA public OWNER TO pandu_migrator;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO pandu_api, pandu_worker, pandu_backup;

SELECT format('ALTER TABLE public.%I OWNER TO pandu_migrator', tablename)
FROM pg_tables
WHERE schemaname = 'public' AND tableowner <> 'pandu_migrator'
\gexec

GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO pandu_api;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO pandu_api;

SELECT format('REVOKE INSERT, UPDATE, DELETE ON public.%I FROM pandu_api', tablename)
FROM pg_tables
WHERE schemaname = 'public'
  AND tablename IN ('area', 'area_factor', 'fnb_point', 'crowd_puller', 'seaql_migrations')
\gexec

SELECT format('GRANT %s ON public.%I TO pandu_worker', rights, name)
FROM (VALUES
    ('SELECT, UPDATE (updated_at)', 'user'),
    ('SELECT', 'business'),
    ('SELECT, INSERT, UPDATE, DELETE', 'password_reset'),
    ('SELECT, UPDATE, DELETE', 'email_outbox')
) AS needed (rights, name)
WHERE EXISTS (SELECT FROM pg_tables WHERE schemaname = 'public' AND tablename = name)
\gexec
