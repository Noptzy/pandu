#!/bin/sh
set -eu

interval="$1"
task="$2"
child=""

stop() {
    if [ -n "$child" ]; then
        kill -TERM "$child" 2> /dev/null || true
        wait "$child" 2> /dev/null || true
    fi
    exit 0
}
trap stop TERM INT

while true; do
    sh "$task" &
    child=$!
    wait "$child"
    sleep "$interval" &
    child=$!
    wait "$child"
done
