#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
source "$(dirname "${BASH_SOURCE[0]}")/preflight.sh"

stage=persiapan
previous_sha=""
image_prefix="${PANDU_IMAGE_PREFIX:-$(env_value PANDU_IMAGE_PREFIX)}"
image_prefix="${image_prefix:-pandu}"
export PANDU_IMAGE_PREFIX="$image_prefix"

resolve_sha() {
    if [ -z "${GIT_SHA:-}" ]; then
        git -C "$root" rev-parse --git-dir > /dev/null 2>&1 || fail "bukan repositori git; set GIT_SHA secara manual"
        [ -z "$(git -C "$root" status --porcelain)" ] ||
            fail "ada perubahan yang belum di-commit; commit atau buang dulu agar tag image sesuai commit"
        GIT_SHA=$(git -C "$root" rev-parse --short=12 HEAD 2> /dev/null) || fail "repositori belum punya commit"
    fi
    export GIT_SHA
}

build_images() {
    local app
    for app in api web; do
        docker build --file "$root/apps/$app/Dockerfile" --build-arg "GIT_SHA=$GIT_SHA" \
            --tag "$image_prefix/$app:$GIT_SHA" "$root"
    done
    docker build --file "$root/deploy/edge/Dockerfile" --build-arg "GIT_SHA=$GIT_SHA" \
        --tag "$image_prefix/edge:$GIT_SHA" "$root/deploy/edge"
}

provide_images() {
    if [ "$image_prefix" = pandu ]; then
        say "membangun image api, web, dan edge di mesin ini"
        build_images
    else
        say "mengunduh image $GIT_SHA dari $image_prefix"
        compose pull --quiet api web edge
    fi
}

rollback() {
    if [ -z "$previous_sha" ] || [ "$previous_sha" = "$GIT_SHA" ]; then
        echo "tidak ada versi sebelumnya yang bisa dipulihkan; periksa log: docker compose --project-name $project logs" >&2
        return 0
    fi
    echo "memulihkan versi sebelumnya: $previous_sha" >&2
    if GIT_SHA="$previous_sha" compose up --detach --wait --wait-timeout 180 --remove-orphans && verify_ready; then
        echo "versi $previous_sha berjalan kembali; migrasi database tidak dibatalkan otomatis" >&2
    else
        echo "pemulihan ke $previous_sha juga gagal; periksa log: docker compose --project-name $project logs" >&2
    fi
}

on_exit() {
    local code=$?
    trap - EXIT
    [ "$code" -eq 0 ] && return 0
    echo "ERROR: deploy gagal pada tahap '$stage' (kode $code)" >&2
    case "$stage" in
        peralihan | verifikasi) rollback ;;
        *) echo "versi yang sedang berjalan tidak diubah" >&2 ;;
    esac
    exit "$code"
}
trap on_exit EXIT

resolve_sha
preflight
previous_sha=$(running_sha)
say "versi baru: $GIT_SHA, versi berjalan: ${previous_sha:-belum ada}"

stage=image
provide_images
check_tls_readable
check_api_config
check_worker_config

stage=data
say "menyalakan postgres dan valkey"
compose up --detach --wait --wait-timeout 120 postgres valkey

stage=peran
say "menyiapkan role database"
apply_roles

stage=migrasi
say "menjalankan migrasi database"
run_job migrate
apply_roles

stage=bootstrap
say "memuat data wilayah"
run_job bootstrap

stage=peralihan
say "menjalankan versi $GIT_SHA"
compose up --detach --wait --wait-timeout 180 --remove-orphans

stage=verifikasi
say "memeriksa kesiapan lewat edge"
verify_ready

say "deploy $GIT_SHA selesai"
