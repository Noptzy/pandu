root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
env_file="${PANDU_ENV_FILE:-$root/deploy/env/production.env}"
offsite_env_file="${PANDU_OFFSITE_ENV_FILE:-$root/deploy/env/offsite.env}"
project="${PANDU_PROJECT:-pandu-production}"

say() {
    echo "==> $*"
}

fail() {
    echo "ERROR: $*" >&2
    exit 1
}

env_value() {
    local line
    line=$(grep -E "^$1=" "$env_file" 2> /dev/null | tail -n 1 || true)
    line=${line#*=}
    echo "${line%$'\r'}"
}

compose() {
    local profiles=()
    [ -f "$offsite_env_file" ] && profiles=(--profile offsite)
    PANDU_OFFSITE_ENV_FILE="$offsite_env_file" docker compose \
        --project-name "$project" --env-file "$env_file" \
        --file "$root/deploy/compose.yml" --file "$root/deploy/compose.production.yml" \
        "${profiles[@]}" "$@"
}

running_sha() {
    local id
    id=$(GIT_SHA="${GIT_SHA:-unknown}" compose ps -q api 2> /dev/null || true)
    [ -n "$id" ] || return 0
    docker inspect --format '{{.Config.Image}}' "$id" | sed 's/^.*://'
}

apply_roles() {
    compose run --rm --no-deps -T roles < "$root/deploy/roles.sql"
}

run_job() {
    compose run --rm --no-deps -T "$1" < /dev/null
}

verify_ready() {
    local port base body
    port=$(env_value HTTPS_PORT)
    base="https://127.0.0.1:${port:-443}"
    for _ in $(seq 1 15); do
        body=$(curl -fsSk --max-time 5 "$base/api/readyz" 2> /dev/null || true)
        if [[ $body == *'"status":"ready"'* ]] &&
            curl -fsSk --max-time 5 --output /dev/null "$base/"; then
            return 0
        fi
        sleep 2
    done
    return 1
}
