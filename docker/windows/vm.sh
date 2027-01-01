#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
compose=(docker compose -f docker/compose.windows.yml)
state=.windows-vm
share=$state/share

check_host() {
    if [[ $(uname -m) != x86_64 || ! -c /dev/kvm || ! -c /dev/net/tun ]]; then
        echo "Use an x86-64 Linux host with /dev/kvm and /dev/net/tun." >&2
        exit 1
    fi
    docker info --format 'Docker server: {{.ServerVersion}} ({{.Architecture}})'
    "${compose[@]}" config --quiet
}

case "${1:-}" in
    check) check_host ;;
    up)
        check_host
        mkdir -p "$share"
        if [[ ! -s $state/guest.env ]]; then
            # Keep the same login for the lifetime of the persistent guest.
            (umask 077; node -e 'console.log("PASSWORD=Ir9" + require("node:crypto").randomBytes(12).toString("hex"))' > "$state/guest.env")
        fi
        cp docker/windows/test-monitors.ps1 "$share/"
        "${compose[@]}" up -d
        echo 'Open http://127.0.0.1:8006 and wait for Windows setup to finish.'
        ;;
    stage)
        if [[ $# != 2 || ! -f $2 || ! $2 =~ \.(exe|msi)$ ]]; then
            echo 'Pass exactly one Windows installer (.exe or .msi).' >&2
            exit 1
        fi
        mkdir -p "$share"
        cp -- "$2" "$share/"
        sha256sum -- "$share/$(basename "$2")"
        ;;
    status) "${compose[@]}" ps -a ;;
    down) "${compose[@]}" down ;;
    *) echo 'Expected check, up, stage, status or down.' >&2; exit 2 ;;
esac
