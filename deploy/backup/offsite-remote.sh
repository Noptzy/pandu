minimum_passphrase=24

: "${BACKUP_OFFSITE_TARGET:?BACKUP_OFFSITE_TARGET wajib diisi di deploy/env/offsite.env}"
: "${BACKUP_ENCRYPTION_PASSPHRASE:?BACKUP_ENCRYPTION_PASSPHRASE wajib diisi di deploy/env/offsite.env}"

if [ "${#BACKUP_ENCRYPTION_PASSPHRASE}" -lt "$minimum_passphrase" ]; then
    echo "BACKUP_ENCRYPTION_PASSPHRASE minimal $minimum_passphrase karakter" >&2
    exit 1
fi

export RCLONE_CONFIG=/tmp/rclone.conf
export RCLONE_CONFIG_OFFSITE_TYPE=crypt
export RCLONE_CONFIG_OFFSITE_REMOTE="$BACKUP_OFFSITE_TARGET"
RCLONE_CONFIG_OFFSITE_PASSWORD=$(printf '%s' "$BACKUP_ENCRYPTION_PASSPHRASE" | rclone obscure -)
export RCLONE_CONFIG_OFFSITE_PASSWORD
: > "$RCLONE_CONFIG"
