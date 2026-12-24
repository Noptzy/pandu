required_values=(POSTGRES_USER POSTGRES_DB VALKEY_URL PANDU_PUBLIC_ORIGIN EMAIL_FROM TLS_DIR ACME_DIR)
required_secrets=(POSTGRES_PASSWORD MIGRATOR_DB_PASSWORD API_DB_PASSWORD WORKER_DB_PASSWORD BACKUP_DB_PASSWORD VALKEY_PASSWORD)
placeholder='^[A-Za-z0-9_]+=.*(GANTI|CHANGE[_-]?ME|domain-anda|example\.(com|org|net))'

check_tools() {
    command -v docker > /dev/null || fail "docker belum terpasang"
    command -v curl > /dev/null || fail "curl belum terpasang"
    docker compose version > /dev/null 2>&1 || fail "plugin docker compose belum terpasang"
    docker info > /dev/null 2>&1 || fail "docker daemon tidak bisa diakses oleh user ini"
}

reject_placeholders() {
    local found
    found=$(grep -Ei "$placeholder" "$1" | cut -d = -f 1 | tr '\n' ' ' || true)
    [ -z "$found" ] || fail "$1 masih berisi nilai contoh pada: $found"
}

check_env_file() {
    local name
    [ -f "$env_file" ] || fail "berkas env tidak ditemukan: $env_file (salin dari deploy/env/production.env.example lalu isi)"
    reject_placeholders "$env_file"
    for name in "${required_values[@]}"; do
        [ -n "$(env_value "$name")" ] || fail "$name wajib diisi di $env_file"
    done
    for name in "${required_secrets[@]}"; do
        [[ "$(env_value "$name")" =~ ^[A-Za-z0-9]{24,}$ ]] ||
            fail "$name harus 24 karakter atau lebih, hanya huruf dan angka (buat dengan: openssl rand -hex 24)"
    done
    [[ "$(env_value PANDU_PUBLIC_ORIGIN)" =~ ^https://[^/]+$ ]] ||
        fail "PANDU_PUBLIC_ORIGIN harus berupa https://domain tanpa path"
    [ "$(env_value PANDU_COOKIE_SECURE)" != false ] || fail "PANDU_COOKIE_SECURE tidak boleh false di production"
    check_email_settings
}

check_email_settings() {
    local smtp api_url api_key
    smtp=$(env_value SMTP_URL)
    api_url=$(env_value EMAIL_API_URL)
    api_key=$(env_value EMAIL_API_KEY)
    if [ -n "$smtp" ]; then
        [ -z "$api_url$api_key" ] ||
            fail "pilih satu cara kirim email: kosongkan SMTP_URL, atau kosongkan EMAIL_API_URL dan EMAIL_API_KEY"
        return 0
    fi
    [ -n "$api_url" ] && [ -n "$api_key" ] ||
        fail "isi EMAIL_API_URL dan EMAIL_API_KEY (atau SMTP_URL) di $env_file"
    [[ $api_url == https://* ]] || fail "EMAIL_API_URL harus diawali https://"
}

check_api_config() {
    local output
    output=$(compose run --rm --no-deps -T api pandu-api health < /dev/null 2>&1) && return 0
    [[ $output == *"health request failed"* ]] || fail "api menolak konfigurasi di $env_file:
$output"
}

check_worker_config() {
    local output
    output=$(compose run --rm --no-deps -T --env DATABASE_URL=postgres://127.0.0.1:1/pandu worker < /dev/null 2>&1) && return 0
    [[ $output == *"cannot reach postgres"* ]] || fail "worker menolak konfigurasi di $env_file:
$output"
}

check_offsite_env_file() {
    if [ ! -f "$offsite_env_file" ]; then
        echo "PERINGATAN: $offsite_env_file belum ada; backup hanya tersimpan di server ini" >&2
        return 0
    fi
    reject_placeholders "$offsite_env_file"
    grep -Eq '^BACKUP_OFFSITE_TARGET=.+' "$offsite_env_file" ||
        fail "BACKUP_OFFSITE_TARGET wajib diisi di $offsite_env_file"
    grep -Eq '^BACKUP_ENCRYPTION_PASSPHRASE=.{24,}' "$offsite_env_file" ||
        fail "BACKUP_ENCRYPTION_PASSPHRASE minimal 24 karakter di $offsite_env_file"
}

check_paths() {
    local tls_dir
    tls_dir=$(env_value TLS_DIR)
    [ -e "$tls_dir/fullchain.pem" ] && [ -e "$tls_dir/privkey.pem" ] ||
        fail "sertifikat TLS tidak ditemukan di '$tls_dir' (fullchain.pem dan privkey.pem); lihat deploy/README.md"
    [ -d "$(env_value ACME_DIR)" ] || fail "folder ACME_DIR belum ada: $(env_value ACME_DIR)"
}

check_tls_readable() {
    docker run --rm --user 100:101 --volume "$(env_value TLS_DIR):/etc/edge-tls:ro" \
        --entrypoint sh "$image_prefix/edge:$GIT_SHA" \
        -c 'test -r /etc/edge-tls/fullchain.pem && test -r /etc/edge-tls/privkey.pem' ||
        fail "edge (uid 100) tidak bisa membaca sertifikat; jalankan: sudo chown -R 100:101 $(env_value TLS_DIR)"
}

preflight() {
    check_tools
    check_env_file
    check_offsite_env_file
    check_paths
    compose config --quiet || fail "konfigurasi compose tidak valid"
}
