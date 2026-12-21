#!/usr/bin/env bash
# Run both Chromium seats on a private pair of isolated Linux network stacks.
# No root, no default route, no bridge to the machine's real network.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export AUENWACHT_HOST="${AUENWACHT_HOST:-target/release/auenwacht-lan}"
test -x "$AUENWACHT_HOST" || { echo "Zuerst den Gastgeber bauen"; exit 1; }
unshare --user --map-root-user --net bash -euo pipefail <<'NET'
dir=$(mktemp -d)
mkfifo "$dir/ready" "$dir/done"
unshare --net bash -ec 'echo ready >"$1/ready"; read -r _ <"$1/done"' _ "$dir" &
export GUEST_PID=$!
trap 'kill "$GUEST_PID" 2>/dev/null || true; rm -f "$dir/ready" "$dir/done" "$dir/guest"; rmdir "$dir"' EXIT
read -r _ <"$dir/ready"
ip link add auenwacht type veth peer name rotenfels netns "$GUEST_PID"
ip link set lo up
ip addr add 192.168.248.1/24 dev auenwacht
ip link set auenwacht up
guest=(nsenter -t "$GUEST_PID" --net)
"${guest[@]}" ip link set lo up
"${guest[@]}" ip addr add 192.168.248.2/24 dev rotenfels
"${guest[@]}" ip link set rotenfels up
test -z "$(ip route show default)"
test -z "$("${guest[@]}" ip route show default)"
cat > "$dir/guest" <<'GUEST'
#!/bin/sh
exec nsenter -t "$GUEST_PID" --net -- "$GUEST_CHROMIUM" "$@"
GUEST
chmod +x "$dir/guest"
GUEST_EXEC="$dir/guest" node tests/duel.mjs
NET
