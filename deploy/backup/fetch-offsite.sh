#!/bin/sh
set -eu

. /backup/offsite-remote.sh

rclone cat "offsite:${1:?pemakaian: fetch-offsite.sh pandu-YYYYMMDDTHHMMSSZ.dump}"
