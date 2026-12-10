# Install steps of the Abstractions server script. server.sh sources this file.

detect_arch() {
	machine=${ABSTRACTIONS_ARCH:-$(uname -m)}
	case "$machine" in
	x86_64 | amd64) echo x86_64 ;;
	aarch64 | arm64) echo aarch64 ;;
	*) fail "no server build for the machine type '$machine'. Builds exist for x86_64 and aarch64 (arm64)." ;;
	esac
}

latest_tag() {
	if dry; then
		echo "<latest>"
		return 0
	fi
	fetch "$API" "$tmp/release.json"
	sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$tmp/release.json" | head -n 1
}

check_tag() {
	[ "$1" = "<latest>" ] && return 0
	printf '%s\n' "$1" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || fail "'$1' is not a version like v0.10.1."
}

sha256() {
	if has sha256sum; then
		sha256sum "$1" | cut -d ' ' -f 1
	elif has shasum; then
		shasum -a 256 "$1" | cut -d ' ' -f 1
	else
		fail "this script needs sha256sum or shasum to check the download."
	fi
}

expected_sum() {
	awk -v a="$2" -v b="$3" '($2 == a || $2 == "*" a || $2 == b || $2 == "*" b) { print $1; exit }' "$1"
}

install_dir() {
	if is_root; then
		echo /usr/local/bin
	else
		echo "$HOME/.local/bin"
	fi
}

download() {
	file="$NAME-$tag-linux-$arch"
	stable="$NAME-linux-$arch"
	sums="SHA256SUMS-server-$tag.txt"
	say "Downloading $NAME $tag for Linux $arch."
	fetch "$DOWNLOADS/$tag/$file" "$tmp/$file"
	fetch "$DOWNLOADS/$tag/$sums" "$tmp/$sums"
	want=$(expected_sum "$tmp/$sums" "$file" "$stable")
	[ -n "$want" ] || fail "$sums has no line for $file."
	got=$(sha256 "$tmp/$file")
	[ "$got" = "$want" ] || fail "the download does not match its checksum. Nothing was installed."
	say "Checksum OK."
}

place() {
	mkdir -p "$dir"
	stage="$dir/.$NAME.new.$$"
	cp "$tmp/$file" "$stage"
	chmod 755 "$stage"
	mv -f "$stage" "$dir/$NAME"
	say "Installed $dir/$NAME."
}
