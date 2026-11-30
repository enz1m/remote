//! Human categories for a failed connection attempt.
//!
//! Backend, socket and Secret Service text varies with protocol, locale and
//! system, and can name D-Bus interfaces or OS error codes. The session surface
//! shows the category's localized title and next step. Transport details can
//! be shown separately, while keyring and D-Bus diagnostics stay internal.

use crate::error_boundary::KeyringFailure;
use crate::protocol::ProtocolError;

/// Why a connection attempt did not reach a desktop.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ConnectFailure {
    /// The remote computer asked for a password and none was supplied.
    PasswordNeeded,
    /// The remote computer refused the password or sign-in.
    PasswordRejected,
    /// The saved password could not be read because the keyring is locked.
    KeyringLocked,
    /// The saved password could not be read because no keyring is available.
    KeyringUnavailable,
    /// The keyring refused to release the saved password.
    KeyringDenied,
    /// The host name did not resolve.
    HostNotFound,
    /// The host answered, but nothing accepts connections on that port.
    ConnectionRefused,
    /// The network has no route to the host.
    Unreachable,
    /// The host did not answer in time.
    TimedOut,
    /// The encrypted channel or its certificate could not be verified.
    SecureChannel,
    /// The remote computer closed the connection during setup.
    Closed,
    /// The remote computer requires a method this build does not perform.
    Unsupported,
    /// A policy or configuration refusal written for the user.
    Declined,
    /// Anything not recognised above.
    Other,
}

impl ConnectFailure {
    /// Classify a backend failure, reading its typed arm before its text.
    pub fn from_protocol_error(error: &ProtocolError) -> Self {
        match error {
            ProtocolError::PasswordRequired(_) => Self::PasswordNeeded,
            ProtocolError::NotSupported(_) => Self::Unsupported,
            ProtocolError::Refused(_) => Self::Declined,
            ProtocolError::Auth(text) => {
                let lc = text.to_lowercase();
                if is_secure_channel(&lc) {
                    Self::SecureChannel
                } else if lc.contains("security method") || lc.contains("no supported security") {
                    Self::Unsupported
                } else {
                    Self::PasswordRejected
                }
            }
            ProtocolError::Transport(text) => Self::classify_transport(text),
        }
    }

    fn classify_transport(text: &str) -> Self {
        let lc = text.to_lowercase();
        if lc.contains("failed to lookup address")
            || lc.contains("name or service not known")
            || lc.contains("temporary failure in name resolution")
            || lc.contains("no address associated")
            || lc.contains("nodename nor servname")
            || lc.contains("could not resolve")
            || lc.contains("dns")
        {
            Self::HostNotFound
        } else if lc.contains("connection refused") {
            Self::ConnectionRefused
        } else if lc.contains("no route to host")
            || lc.contains("network is unreachable")
            || lc.contains("host is unreachable")
        {
            Self::Unreachable
        } else if lc.contains("timed out") || lc.contains("in time") || lc.contains("timeout") {
            Self::TimedOut
        } else if is_secure_channel(&lc) {
            Self::SecureChannel
        } else if lc.contains("connection reset")
            || lc.contains("broken pipe")
            || lc.contains("unexpected end of file")
            || lc.contains("closed")
            || lc.contains("ended unexpectedly")
        {
            Self::Closed
        } else {
            Self::Other
        }
    }

    /// The category for a saved password the credential store would not release.
    pub fn from_keyring(failure: KeyringFailure) -> Self {
        match failure {
            KeyringFailure::Locked => Self::KeyringLocked,
            KeyringFailure::Denied => Self::KeyringDenied,
            KeyringFailure::Unavailable | KeyringFailure::Other => Self::KeyringUnavailable,
        }
    }

    /// Whether the surface offers a one-time password field for the next attempt.
    pub fn offers_password(self) -> bool {
        matches!(
            self,
            Self::PasswordNeeded
                | Self::PasswordRejected
                | Self::KeyringLocked
                | Self::KeyringUnavailable
                | Self::KeyringDenied
        )
    }

    /// Whether the raw backend text is itself the clearest explanation.
    ///
    /// Policy refusals are complete sentences written for the user; every other
    /// category replaces the raw text with its own body.
    pub fn shows_backend_sentence(self) -> bool {
        matches!(self, Self::Declined)
    }

    /// Suppress credential implementation details even when the user asks to
    /// expand the connection's diagnostics.
    pub(crate) fn permits_detail(self, detail: &str) -> bool {
        if matches!(
            self,
            Self::KeyringLocked | Self::KeyringUnavailable | Self::KeyringDenied
        ) {
            return false;
        }
        let detail = detail.to_ascii_lowercase();
        ![
            "org.freedesktop.",
            "secret-service error:",
            "zbus",
            "d-bus error",
        ]
        .iter()
        .any(|marker| detail.contains(marker))
    }

    fn key(self) -> &'static str {
        match self {
            Self::PasswordNeeded => "password-needed",
            Self::PasswordRejected => "password-rejected",
            Self::KeyringLocked => "keyring-locked",
            Self::KeyringUnavailable => "keyring-unavailable",
            Self::KeyringDenied => "keyring-denied",
            Self::HostNotFound => "host-not-found",
            Self::ConnectionRefused => "connection-refused",
            Self::Unreachable => "unreachable",
            Self::TimedOut => "timed-out",
            Self::SecureChannel => "secure-channel",
            Self::Closed => "closed",
            Self::Unsupported => "unsupported",
            Self::Declined => "declined",
            Self::Other => "other",
        }
    }

    /// The localized surface title.
    pub fn title(self) -> String {
        crate::l10n::text(&format!("remote-failure-{}-title", self.key()))
    }

    /// The localized explanation and next step, naming the bounded host.
    pub fn body(self, host: &str) -> String {
        crate::l10n::with(&format!("remote-failure-{}-body", self.key()), "host", host)
    }
}

/// A password typed for one connection, zeroed on drop and redacted from `Debug`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct PromptPassword(zeroize::Zeroizing<String>);

impl PromptPassword {
    pub fn new(value: String) -> Self {
        Self(zeroize::Zeroizing::new(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for PromptPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PromptPassword(..)")
    }
}

fn is_secure_channel(lc: &str) -> bool {
    lc.contains("tls")
        || lc.contains("certificate")
        || lc.contains("fingerprint")
        || lc.contains("handshake failure")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_diagnostics_stay_out_of_the_details_disclosure() {
        let raw = "secret-service error: org.freedesktop.DBus.Error.UnknownObject";
        assert!(!ConnectFailure::KeyringUnavailable.permits_detail(raw));
        assert!(!ConnectFailure::Declined.permits_detail(raw));
        assert!(ConnectFailure::TimedOut.permits_detail("TCP connection timed out"));
    }

    #[test]
    fn backend_failures_map_to_categories_without_raw_text() {
        let cases = [
            (
                ProtocolError::PasswordRequired("VNC password".into()),
                ConnectFailure::PasswordNeeded,
            ),
            (
                ProtocolError::Auth("authentication failure".into()),
                ConnectFailure::PasswordRejected,
            ),
            (
                ProtocolError::Auth("VNC TLS: invalid peer certificate: UnknownIssuer".into()),
                ConnectFailure::SecureChannel,
            ),
            (
                ProtocolError::Transport("connecting: Connection refused (os error 111)".into()),
                ConnectFailure::ConnectionRefused,
            ),
            (
                ProtocolError::Transport(
                    "resolving: failed to lookup address information: Name or service not known"
                        .into(),
                ),
                ConnectFailure::HostNotFound,
            ),
            (
                ProtocolError::Transport("connecting: No route to host (os error 113)".into()),
                ConnectFailure::Unreachable,
            ),
            (
                ProtocolError::Transport(
                    "the server did not finish the VNC handshake in time".into(),
                ),
                ConnectFailure::TimedOut,
            ),
            (
                ProtocolError::Transport(
                    "reading ServerInit: Connection reset by peer (os error 104)".into(),
                ),
                ConnectFailure::Closed,
            ),
            (
                ProtocolError::NotSupported(crate::model::Protocol::Ssh),
                ConnectFailure::Unsupported,
            ),
            (
                ProtocolError::Refused("Certificate fingerprint mismatch".into()),
                ConnectFailure::Declined,
            ),
            (
                ProtocolError::Transport("zrle: corrupt stream".into()),
                ConnectFailure::Other,
            ),
        ];
        for (error, expected) in cases {
            let failure = ConnectFailure::from_protocol_error(&error);
            assert_eq!(failure, expected, "{error}");
            let prose = format!("{} {}", failure.title(), failure.body("host.example"));
            for raw in [
                "os error",
                "zbus",
                "org.freedesktop",
                "secret-service",
                "\n",
            ] {
                assert!(!prose.contains(raw), "{prose:?} leaks {raw:?}");
            }
        }
    }

    #[test]
    fn keyring_read_failures_offer_a_one_time_password() {
        for raw in [
            "secret-service error: org.freedesktop.DBus.Error.UnknownObject",
            "org.freedesktop.DBus.Error.ServiceUnknown",
            "the collection is locked",
            "org.freedesktop.DBus.Error.AccessDenied: access denied",
        ] {
            let failure = ConnectFailure::from_keyring(KeyringFailure::classify(raw));
            assert!(failure.offers_password(), "{raw}");
            let prose = format!("{} {}", failure.title(), failure.body("host"));
            assert!(!prose.contains("org.freedesktop"), "{prose}");
            assert!(!prose.contains("secret-service"), "{prose}");
        }
        assert_eq!(
            ConnectFailure::from_keyring(KeyringFailure::classify("the collection is locked")),
            ConnectFailure::KeyringLocked
        );
        assert!(!ConnectFailure::ConnectionRefused.offers_password());
    }

    #[test]
    fn every_category_has_localized_prose() {
        use ConnectFailure::*;
        for failure in [
            PasswordNeeded,
            PasswordRejected,
            KeyringLocked,
            KeyringUnavailable,
            KeyringDenied,
            HostNotFound,
            ConnectionRefused,
            Unreachable,
            TimedOut,
            SecureChannel,
            Closed,
            Unsupported,
            Declined,
            Other,
        ] {
            let title = failure.title();
            let body = failure.body("host.example");
            assert!(!title.starts_with("remote-failure-"), "{failure:?} title");
            assert!(!body.starts_with("remote-failure-"), "{failure:?} body");
        }
    }
}
