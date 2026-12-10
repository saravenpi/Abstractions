# Service and uninstall steps of the Abstractions server script. server.sh sources this file.

has_systemd() {
	has systemctl && [ -d /run/systemd/system ]
}

warn_path() {
	case ":$PATH:" in
	*":$dir:"*) ;;
	*)
		say "Note: $dir is not on your PATH."
		say "Add it: echo 'export PATH=\"\$HOME/.local/bin:\$PATH\"' >> ~/.profile, then open a new terminal."
		;;
	esac
}

need_service_rights() {
	is_root || fail "--service needs root. Run: curl -fsSL $SCRIPT | sudo sh -s -- --service"
	has_systemd || fail "--service needs systemd, and this machine does not run it."
}

make_user() {
	id "$SERVICE_USER" >/dev/null 2>&1 && return 0
	shell=/usr/sbin/nologin
	[ -x "$shell" ] || shell=/bin/false
	useradd --system --home-dir "$SERVICE_DATA" --no-create-home --shell "$shell" "$SERVICE_USER"
	say "Created the system user $SERVICE_USER."
}

write_unit() {
	cat >"$UNIT" <<EOF
[Unit]
Description=Abstractions server
Wants=network-online.target
After=network-online.target

[Service]
User=$SERVICE_USER
Group=$SERVICE_USER
WorkingDirectory=$SERVICE_DATA
ExecStart=/usr/local/bin/$NAME --data $SERVICE_DATA
Restart=on-failure
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=$SERVICE_DATA
PrivateTmp=true

[Install]
WantedBy=multi-user.target
EOF
}

service() {
	make_user
	mkdir -p "$SERVICE_DATA"
	chown "$SERVICE_USER:$SERVICE_USER" "$SERVICE_DATA"
	chmod 750 "$SERVICE_DATA"
	write_unit
	systemctl daemon-reload
	systemctl enable "$NAME" >/dev/null 2>&1
	systemctl restart "$NAME"
	say "The server runs as a service and starts with the machine."
	say "Data folder: $SERVICE_DATA"
	say "Status: systemctl status $NAME"
	say "Logs: journalctl -u $NAME -f"
}

uninstall() {
	dir=$(install_dir)
	if dry; then
		say "Would remove $dir/$NAME"
		is_root && say "Would remove $UNIT if it exists"
		return 0
	fi
	if [ -f "$UNIT" ]; then
		is_root || fail "the service is installed. Run: curl -fsSL $SCRIPT | sudo sh -s -- --uninstall"
		systemctl disable --now "$NAME" >/dev/null 2>&1 || true
		rm -f "$UNIT"
		systemctl daemon-reload
		say "Removed the service."
		say "The world is still in $SERVICE_DATA. Delete that folder yourself if you want it gone."
	fi
	if [ -e "$dir/$NAME" ]; then
		rm -f "$dir/$NAME"
		say "Removed $dir/$NAME."
	else
		say "No server found in $dir."
	fi
	say "Worlds were not touched."
	say "A server started by hand keeps its world in ./data, in the folder you started it from."
}

dry_run() {
	file="$NAME-$tag-linux-$arch"
	say "Dry run. Nothing is downloaded or changed."
	say "Machine:  Linux $arch"
	[ "$tag" = "<latest>" ] && say "Version:  latest, read from $API"
	[ "$tag" = "<latest>" ] || say "Version:  $tag"
	say "Binary:   $DOWNLOADS/$tag/$file"
	say "Checksum: $DOWNLOADS/$tag/SHA256SUMS-server-$tag.txt"
	say "Install:  $dir/$NAME"
	if [ "$mode" = "service" ]; then
		say "Service:  $UNIT, user $SERVICE_USER, data $SERVICE_DATA"
	fi
}
