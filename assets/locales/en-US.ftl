remote-connections = Connections
remote-new-connection = New connection
remote-search-connections = Search connections…
remote-import = Import
remote-import-export-tooltip = Import or export connections
remote-edit = Edit
remote-cancel = Cancel
remote-save = Save
remote-delete = Delete
remote-connect = Connect
remote-disconnect = Disconnect
remote-retry = Retry
remote-forget = Forget
remote-remove = Remove
remote-name = Name
remote-host = Host
remote-port = Port
remote-username = Username
remote-password = Password
remote-connection = Connection
remote-credentials = Credentials
remote-jump-host = Jump Host
remote-jump-port = Jump Port
remote-jump-username = Jump Username
remote-display = Display
remote-ssh-tunnel = SSH Tunnel
remote-port-forwarding = Port Forwarding
remote-go-up = Go up
remote-refresh = Refresh
remote-close-browser = Close browser
remote-upload-file = Upload file
remote-ask-where-to-save = Ask where to save downloads
remote-save-screenshot = Save screenshot…
remote-cancel-transfer = Cancel transfer
remote-remote-directory = Remote directory
remote-connect-to-the-typed-address = Connect to the typed address
remote-send-clipboard-as-keystrokes = Send clipboard as keystrokes
remote-remove-saved-ssh-password = Remove saved SSH password
remote-saved-ssh-password = Saved SSH password
remote-quick-connect = Quick Connect
remote-saving-credentials = Saving credentials
remote-save-disconnect = Save & disconnect
remote-remote-desktop-rdp = Remote Desktop (.rdp)…
remote-remmina-profile = Remmina profile…
remote-remote-profiles-json = Remote profiles (.json)…
remote-export-all-profiles = Export all profiles…
remote-keyboard-shortcuts = Keyboard shortcuts
remote-focus-session = Focus Session
remote-not-in-build = Not available in this build
remote-edit-menu = Edit…
remote-wake = Wake (WoL)
remote-remove-favorite = Remove Favorite
remote-add-favorite = Add Favorite
remote-duplicate = Duplicate
remote-desktop-input = Remote desktop input; Ctrl+Alt+Shift+Escape releases the keyboard
remote-recent-header = Recent connections
remote-recent-blurb = Reconnect to a recent host, or save it as a connection.
remote-save-no-session = Save as a connection (no session)
remote-not-saved = not saved
remote-clear-recents = Clear all
remote-enter-details = Enter details…
remote-no-recents = No recent connections
remote-no-recents-body = Hosts you connect to appear here.
remote-address = Address
remote-address-placeholder = host or host:port
remote-address-schemes = host, host:port, or { $schemes } URI
remote-connect-endpoint = Connect to { $endpoint }
remote-retry-endpoint = Retry saving { $endpoint }
remote-forget-endpoint = Forget { $endpoint }
remote-address-empty = Enter a host, host:port, or a connection URI.
remote-address-no-host = That address has no host part.
remote-address-scheme-error = "{ $scheme }" is not a connection scheme.
remote-address-port-error = "{ $port }" is not a valid port number.
remote-address-protocol-error = { $protocol }: Not available in this build.
remote-just-now = just now
remote-minutes-ago = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
    }
remote-hours-ago = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
    }
remote-days-ago = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
    }

remote-rustdesk-peer-key = Trusted peer public key
remote-rustdesk-peer-key-hint = Optional Base64 Ed25519 key for a protected endpoint. A configured key refuses plaintext downgrade. Standard direct-IP access is unencrypted and needs explicit acknowledgement.
remote-rustdesk-peer-id = Peer ID (optional for direct access)

remote-moonlight-pin = Pairing PIN
remote-moonlight-pair-hint = For first pairing, enter the same four-digit PIN here and on the Sunshine host's pairing page. A paired identity is reused on later connections.
remote-moonlight-app-id = Sunshine desktop app ID (optional)
remote-moonlight-app-id-hint = Leave empty to select the host's Desktop app. Resuming an active app requires the Media consent below.
remote-moonlight-pair-again = Pair again with this host
remote-moonlight-pair-again-hint = Uses the PIN on the next connection. The existing identity is retained until the new pairing succeeds.

remote-native-copy-ready = Remote text copied. Ready to paste.
remote-vnc-sharing-username = Sharing username
remote-vnc-fingerprint = Certificate fingerprint
remote-vnc-fingerprint-hint = Copy the SHA-256 fingerprint shown on the sharing host. Leave blank to use system certificate authorities and check the hostname.

# Connection failures
remote-failure-password-needed-title = Password required
remote-failure-password-needed-body = { $host } asks for a password. Enter it below to connect this time. To skip this step later, save the password in the connection’s settings.
remote-failure-password-rejected-title = Password not accepted
remote-failure-password-rejected-body = { $host } did not accept the password. Check it and enter it again below.
remote-failure-keyring-locked-title = Saved password is locked
remote-failure-keyring-locked-body = The keyring that holds the password for { $host } is locked. Enter the password below to connect this time, or unlock the keyring and press Retry.
remote-failure-keyring-unavailable-title = Saved password unavailable
remote-failure-keyring-unavailable-body = The saved password for { $host } could not be read because the system keyring is not available. Enter the password below to connect this time.
remote-failure-keyring-denied-title = Saved password not released
remote-failure-keyring-denied-body = The system keyring did not release the password for { $host }. Enter the password below to connect this time, or allow access in the keyring and press Retry.
remote-failure-host-not-found-title = Computer not found
remote-failure-host-not-found-body = No computer named { $host } was found. Check the address and your network connection, then press Retry.
remote-failure-connection-refused-title = Connection refused
remote-failure-connection-refused-body = { $host } refused the connection. Check that remote access is turned on there and that the port is correct, then press Retry.
remote-failure-unreachable-title = Computer unreachable
remote-failure-unreachable-body = { $host } cannot be reached from this network. Check your network connection, then press Retry.
remote-failure-timed-out-title = No response
remote-failure-timed-out-body = { $host } did not respond in time. Check that it is turned on and reachable, then press Retry.
remote-failure-secure-channel-title = Secure connection failed
remote-failure-secure-channel-body = The secure connection to { $host } could not be verified. Check this connection’s certificate settings.
remote-failure-closed-title = Connection closed
remote-failure-closed-body = { $host } closed the connection before its desktop appeared. Press Retry to try again.
remote-failure-unsupported-title = Not supported
remote-failure-unsupported-body = { $host } requires a sign-in method that Remote does not support.
remote-failure-declined-title = Connection not started
remote-failure-declined-body = The connection to { $host } was not started.
remote-failure-other-title = Couldn’t connect
remote-failure-other-body = The connection to { $host } failed. Press Retry to try again, or open Details for more information.
remote-failure-details = Details
remote-failure-password-connect = Connect with password
remote-resize-failed = The remote desktop could not resize. Try adjusting the display on the remote computer.

remote-moonlight-udp-note = Moonlight requires UDP. Use a VPN; ordinary SSH TCP forwarding cannot route its stream.
remote-protocols-summary = VNC, RDP, SPICE, RustDesk direct or ID/relay access, and paired Sunshine/Moonlight desktops. SSH tunnels are available for TCP connections.
remote-rustdesk-host-hint = Numeric hosts use ID discovery automatically. Empty server settings use the official RustDesk service.
remote-ssh-jump-host-hint = Tunnel through this host first. Empty means no tunnel.
remote-ssh-key-hint = Empty uses your SSH agent or default keys. Host keys must already be trusted in OpenSSH.
remote-ssh-password-unsupported = Password login is not supported for SSH tunnels.
remote-ssh-jump-host = SSH jump host
remote-group-path-hint = Slash-delimited path for sidebar grouping. Empty is ungrouped.
remote-disable-clipboard-hint = New sessions for this connection start with the clipboard off.
remote-wol-hint = For Wake-on-LAN.
remote-view-only-hint = New sessions start view-only: no keyboard or pointer is forwarded.
remote-reconnect-hint = After an unexpected disconnection, try again with a growing delay.
remote-reconnect-attempts-hint = How many times to try before giving up.
remote-reconnect-max-delay-hint = The delay stops growing here.
remote-moonlight-clipboard-hint = The Type clipboard text action types into the remote app. Moonlight does not synchronize clipboards in either direction.
remote-vnc-tls-hint = Requires a trusted host certificate and VeNCrypt 0.2. Refuses plaintext downgrade.
remote-display-resize-hint = Requires host display-control support or the SPICE guest agent. Disabled in view-only sessions.
remote-port-forwarding-hint = Additional TCP forwarding rules run while this connection is active.
remote-port-forwarding-desc = SSH tunnel rules (-L, -R, -D)
remote-port-forwarding-title = Port forwarding
