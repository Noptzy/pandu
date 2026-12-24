#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

[ $# -eq 1 ] && [[ $1 =~ ^pandu-[0-9]{8}T[0-9]{6}Z\.dump$ ]] ||
    fail "pemakaian: bash deploy/backup/restore.sh pandu-YYYYMMDDTHHMMSSZ.dump"
dump=$1
sha=$(running_sha)
[ -n "$sha" ] || fail "api belum berjalan; jalankan deploy.sh lebih dulu"
export GIT_SHA="$sha"
compose exec -T backup test -s "/backups/$dump" < /dev/null || fail "berkas backup tidak ditemukan: $dump"

stage=memulihkan

on_exit() {
    local code=$?
    trap - EXIT
    [ "$code" -eq 0 ] && return 0
    echo "ERROR: restore gagal pada tahap '$stage' (kode $code)" >&2
    if [ "$stage" = memulihkan ]; then
        echo "database tidak berubah; api dan worker dinyalakan lagi" >&2
        compose start api worker >&2 || echo "api atau worker gagal dinyalakan; periksa log" >&2
    else
        echo "api dan worker dibiarkan mati; periksa log lalu jalankan deploy.sh" >&2
    fi
    exit "$code"
}
trap on_exit EXIT

say "menghentikan api dan worker"
compose stop api worker

safety="pandu-$(date -u +%Y%m%dT%H%M%SZ).dump"
say "menyimpan keadaan sekarang ke $safety"
compose exec -T backup pg_dump --format=custom --compress=9 --no-owner --file="/backups/$safety" < /dev/null

say "memulihkan $dump"
restore_script=$(cat "$root/deploy/backup/restore-database.sh")
compose exec -T backup cat "/backups/$dump" < /dev/null | compose exec -T postgres sh -c "$restore_script"

stage=migrasi
say "menerapkan migrasi dan hak akses"
run_job migrate
apply_roles

stage=verifikasi
say "menyalakan api dan worker"
compose start api worker
verify_ready

say "restore $dump selesai"
