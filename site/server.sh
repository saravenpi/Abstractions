#!/bin/sh
# Installs the Abstractions server on Linux.
#
#   curl -fsSL https://abstractions.facile.studio/server.sh | sh
#   curl -fsSL https://abstractions.facile.studio/server.sh | sudo sh -s -- --service
#   curl -fsSL https://abstractions.facile.studio/server.sh | sh -s -- --uninstall
#
# Environment:
#   ABSTRACTIONS_VERSION=vX.Y.Z  install this version instead of the latest one
#   ABSTRACTIONS_ARCH=aarch64    use this machine type instead of `uname -m`
#   ABSTRACTIONS_DRY_RUN=1       print what would happen, change nothing

set -eu

REPO="saravenpi/Abstractions"
API="https://api.github.com/repos/$REPO/releases/latest"
DOWNLOADS="https://github.com/$REPO/releases/download"
NAME="abstractions-server"
UNIT="/etc/systemd/system/$NAME.service"
SERVICE_USER="abstractions"
SERVICE_DATA="/var/lib/abstractions"
SITE="https://abstractions.facile.studio"
SCRIPT="$SITE/server.sh"

say() {
	printf '%s\n' "$*"
}

fail() {
	printf 'Error: %s\n' "$*" >&2
	exit 1
}

dry() {
	[ "${ABSTRACTIONS_DRY_RUN:-0}" = "1" ]
}

is_root() {
	[ "$(id -u)" = "0" ]
}

has() {
	command -v "$1" >/dev/null 2>&1
}

check_os() {
	os=$(uname -s)
	[ "$os" = "Linux" ] && return 0
	say "The server is built for Linux only. This machine runs $os."
	say "Use Docker instead: docker run -d -p 24650:24650/udp -v abstractions:/data ghcr.io/saravenpi/abstractions-server"
	say "Guide: https://abstractions.facile.studio/server/"
	exit 1
}

fetch() {
	if has curl; then
		curl -fsSL -o "$2" "$1" || fail "could not download $1"
	elif has wget; then
		wget -q -O "$2" "$1" || fail "could not download $1"
	else
		fail "this script needs curl or wget."
	fi
}

main() {
	mode=install
	for arg in "$@"; do
		case "$arg" in
		--service) mode=service ;;
		--uninstall) mode=uninstall ;;
		-h | --help)
			say "Usage: server.sh [--service | --uninstall]"
			say "Guide: https://abstractions.facile.studio/server/"
			return 0
			;;
		*) fail "unknown option '$arg'. Use --service or --uninstall." ;;
		esac
	done
	check_os
	[ "$mode" = "uninstall" ] && {
		uninstall
		return 0
	}
	arch=$(detect_arch)
	dry || [ "$mode" != "service" ] || need_service_rights
	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT INT TERM
	tag=${ABSTRACTIONS_VERSION:-$(latest_tag)}
	[ -n "$tag" ] || fail "could not read the latest version from GitHub."
	check_tag "$tag"
	dir=$(install_dir)
	[ "$mode" = "service" ] && dir=/usr/local/bin
	if dry; then
		dry_run
		return 0
	fi
	download
	place
	if [ "$mode" = "service" ]; then
		service
		return 0
	fi
	warn_path
	say "Start it: $NAME"
	say "It keeps the world in ./data, in the folder you start it from."
}

bundle=
case "$0" in
*server.sh) bundle=$(cd "$(dirname "$0")" && pwd) ;;
esac
for lib in server_install.sh server_service.sh; do
	if [ -n "$bundle" ] && [ -f "$bundle/$lib" ]; then
		. "$bundle/$lib"
	else
		libs=$(mktemp -d)
		fetch "$SITE/$lib" "$libs/$lib"
		. "$libs/$lib"
		rm -rf "$libs"
	fi
done

main "$@"
