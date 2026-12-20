#!/bin/sh

set -eu

cd "$(dirname "$0")"
. ../tools/android.sh

action=${1:-run}
case "$action" in
    doctor) android_doctor ;;
    device) android_device ;;
    log) adb logcat -d -t 200 -s devela ;;
    check) triple=$(android_target); cargo check --target "$triple" ;;
    build|run) cargo ndk -t "$TARGET" -P "$API" "$action" ;;
    *) echo "usage: $0 [doctor|device|check|build|run|log]" >&2; exit 2 ;;
esac
