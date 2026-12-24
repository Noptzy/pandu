set -eu
trap 'rm -f /tmp/restore.dump /tmp/restore.sql' EXIT
cat > /tmp/restore.dump
{
    echo "DROP SCHEMA public CASCADE;"
    echo "CREATE SCHEMA public AUTHORIZATION pandu_migrator;"
    echo "SET ROLE pandu_migrator;"
    pg_restore --no-owner --no-privileges --file=- /tmp/restore.dump
} > /tmp/restore.sql
psql --no-psqlrc --set ON_ERROR_STOP=1 --single-transaction --quiet \
    --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" --file /tmp/restore.sql > /dev/null
