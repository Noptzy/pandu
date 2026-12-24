#!/bin/sh
set -eu

. /backup/offsite-remote.sh

backup_dir="${BACKUP_DIR:-/backups}"
upload=""

log() {
    printf '{"time":"%s","level":"%s","message":"%s"}\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2"
}

trap 'kill "$upload" 2> /dev/null || true; exit 143' TERM INT
rclone copy "$backup_dir" offsite: --include 'pandu-*.dump' --immutable --use-json-log &
upload=$!
wait "$upload"
log info "salinan terenkripsi di luar server sudah terbaru"

if [ -n "${BACKUP_OFFSITE_HEARTBEAT_URL:-}" ]; then
    wget -q -O /dev/null -T 10 "$BACKUP_OFFSITE_HEARTBEAT_URL" || log warn "heartbeat gagal dikirim"
fi
