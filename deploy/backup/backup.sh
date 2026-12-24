#!/bin/sh
set -eu

backup_dir="${BACKUP_DIR:-/backups}"
retention_minutes=$((7 * 24 * 60))
stamp=$(date -u +%Y%m%dT%H%M%SZ)
target="$backup_dir/pandu-$stamp.dump"
partial="$target.partial"

log() {
    printf '{"time":"%s","level":"%s","message":"%s"}\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2"
}

finish() {
    status=$?
    rm -f "$partial"
    if [ "$status" -ne 0 ]; then
        log error "backup gagal dengan kode $status"
    fi
}
trap finish EXIT

: "${PGHOST:?PGHOST wajib diisi}"
: "${PGUSER:?PGUSER wajib diisi}"
: "${PGPASSWORD:?PGPASSWORD wajib diisi}"
: "${PGDATABASE:?PGDATABASE wajib diisi}"

mkdir -p "$backup_dir"
pg_dump --format=custom --compress=9 --no-owner --file="$partial" &
dump=$!
trap 'kill "$dump" 2> /dev/null || true; exit 143' TERM INT
wait "$dump"
pg_restore --list "$partial" > /dev/null
mv "$partial" "$target"
log info "backup selesai $target"

find "$backup_dir" -maxdepth 1 -type f \( -name 'pandu-*.dump' -o -name 'pandu-*.dump.partial' \) -mmin +"$retention_minutes" -delete
log info "backup lebih tua dari 7 hari sudah dihapus"

if [ -n "${BACKUP_HEARTBEAT_URL:-}" ]; then
    wget -q -O /dev/null -T 10 "$BACKUP_HEARTBEAT_URL" || log warn "heartbeat gagal dikirim"
fi
