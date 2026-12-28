//! The address a user types to reach a computer, and the short list of
//! computers recently reached.
//!
//! A recent connection is an endpoint the user dialled; a saved connection is
//! a profile with an id, a folder and a keyring entry. Picking a recent fills
//! the connection form, so the user confirms (and can supply a password)
//! before a session opens.

use chrono::{DateTime, Duration, Utc};

use crate::model::Protocol;

/// How many recent entries the dialog keeps.
///
/// The cap is the model's job, not the view's, so a sixth
/// entry cannot be one scroll away from a list that claims to hold five.
pub const RECENT_CAP: usize = 5;

// ---------------------------------------------------------------------------
// A recent connection
// ---------------------------------------------------------------------------

/// One host the user has dialled.
///
/// Not a `ConnectionProfile`: no id, folder, keyring flag or notes, only the
/// endpoint, protocol, username offered and time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentConnection {
    pub host: String,
    pub port: u16,
    pub protocol: Protocol,
    /// The username offered, or empty. Never a password — a recent entry is
    /// display data and Connect re-presents the form with the password blank.
    pub username: String,
    pub connected_at: DateTime<Utc>,
}

impl RecentConnection {
    /// A recent for one endpoint, stored in canonical form.
    ///
    /// The host and port are normalized *here*, not only when the identity is
    /// computed, so the value that is displayed, dialled and written to the
    /// store is the same one that was matched. A list holding both `BOX` and
    /// `box` would dedup correctly and still show two rows.
    pub fn new(
        host: impl Into<String>,
        port: u16,
        protocol: Protocol,
        username: impl Into<String>,
        connected_at: DateTime<Utc>,
    ) -> Self {
        Self {
            host: canonical_host(&host.into()),
            port: effective_port(port, protocol),
            protocol,
            username: username.into(),
            connected_at,
        }
    }

    /// This endpoint's identity: normalized protocol, canonical host and
    /// effective port, and nothing else.
    ///
    /// Shared by the in-memory dedup in [`record`], the `recents` table's primary key,
    /// and row actions, which name a key because every connect re-sorts the list.
    ///
    /// The username is excluded so one machine takes one slot; it remains display
    /// data. No password, token, key path or URI query reaches this value.
    ///
    /// Recomputed and normalized here as well as in [`Self::new`], because the fields
    /// are public and a struct literal must still match its stored row.
    pub fn key(&self) -> String {
        format!(
            "{}:{}:{}",
            self.protocol.key(),
            canonical_host(&self.host),
            effective_port(self.port, self.protocol),
        )
    }

    /// A bounded, single-line endpoint for recent-row text and action
    /// semantics.
    ///
    /// Display only: the bounding is what keeps a hostile imported host from
    /// reaching a label or an action name. The host in this value's fields and
    /// key is the canonical one, which is what selecting or saving the recent
    /// dials.
    pub fn endpoint(&self) -> String {
        crate::display::bound_host_display(&self.host, self.port, self.protocol.default_port())
    }

    /// This endpoint as the address field spells it.
    pub fn typed_address(&self) -> String {
        if self.port == self.protocol.default_port() {
            self.host.clone()
        } else if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// The row's detail line: `VNC · alice · 5 minutes ago`, omitting the username
    /// segment when there is none. `now` is injected for testability.
    pub fn detail(&self, now: DateTime<Utc>) -> String {
        let mut out = self.protocol.label().to_string();
        if !self.username.is_empty() {
            out.push_str(" · ");
            out.push_str(&self.username);
        }
        out.push_str(" · ");
        out.push_str(&relative_time(self.connected_at, now));
        out
    }
}

/// One endpoint's canonical host, so two spellings of one machine share a
/// history row.
///
/// 1. Trim, then strip one surrounding `[...]` pair (IPv6 in a URI).
/// 2. Strip a single trailing `.` (the DNS root label).
/// 3. If the rest parses as an IP address, re-render it from the parsed value,
///    collapsing forms like `::0001`.
/// 4. Otherwise ASCII-lowercase it; Unicode case folding is wrong for DNS labels.
///
/// The stored host may differ from what was typed but addresses the same machine,
/// and it only seeds a form the user confirms.
pub fn canonical_host(raw: &str) -> String {
    let trimmed = raw.trim();
    let unbracketed = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(trimmed);
    let rootless = unbracketed.strip_suffix('.').unwrap_or(unbracketed);
    if let Ok(ip) = rootless.parse::<std::net::IpAddr>() {
        return ip.to_string();
    }
    rootless.to_ascii_lowercase()
}

/// The port this endpoint is actually reached on.
///
/// A profile may carry `0`, which the form accepts and every dial path reads
/// as the protocol default. Identity has to read it the same way, or
/// `vnc://box` recorded from a defaulted profile and `vnc://box:5900` typed
/// explicitly would be two rows for one socket.
pub fn effective_port(port: u16, protocol: Protocol) -> u16 {
    if port == 0 {
        protocol.default_port()
    } else {
        port
    }
}

/// A coarse "how long ago" recency hint.
///
/// A future time (a clock that stepped backwards) reads as `just now`.
pub fn relative_time(then: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let delta = now.signed_duration_since(then);
    let (key, count) = if delta < Duration::minutes(1) {
        return crate::l10n::text("remote-just-now");
    } else if delta < Duration::hours(1) {
        ("remote-minutes-ago", delta.num_minutes())
    } else if delta < Duration::days(1) {
        ("remote-hours-ago", delta.num_hours())
    } else {
        ("remote-days-ago", delta.num_days())
    };
    crate::l10n::with(key, "count", count)
}

// ---------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------

/// Record `entry` as the newest recent connection.
///
/// 1. Newest first.
/// 2. Deduplicated by [`RecentConnection::key`]: a repeat replaces the old entry,
///    advancing its timestamp and username. The `recents` table keys on the same
///    identity.
/// 3. Capped at [`RECENT_CAP`] in the model.
pub fn record(list: &mut Vec<RecentConnection>, entry: RecentConnection) {
    let key = entry.key();
    list.retain(|e| e.key() != key);
    list.insert(0, entry);
    list.truncate(RECENT_CAP);
}

/// Find the recent entry with this key.
pub fn find<'a>(list: &'a [RecentConnection], key: &str) -> Option<&'a RecentConnection> {
    list.iter().find(|e| e.key() == key)
}

// ---------------------------------------------------------------------------
// Address entry
// ---------------------------------------------------------------------------

/// What a typed address says.
///
/// Accepted, with an optional `user@` in front of the host:
///
/// * `<scheme>://host[:port][/rest]`, where the scheme is a [`Protocol::key`]
///   (or `sunshine` / `gamestream`). `/rest` is ignored.
/// * `host`, `host:port`, an IPv6 literal, or `[IPv6]:port`. These name no
///   protocol, so [`Self::protocol`] is `None`.
/// * A RustDesk ID, which is digits only.
///
/// A scheme that names no protocol is refused, so a pasted web address never
/// becomes a remote desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedAddress {
    pub protocol: Option<Protocol>,
    pub host: String,
    pub port: Option<u16>,
    pub username: String,
}

/// Typed reasons an address cannot be admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressParseError {
    /// Nothing was typed, or a port or user name stands without a host.
    EmptyHost,
    BadHost,
    UnsupportedScheme(String),
    BadPort(String),
}

impl AddressParseError {
    pub fn inline_error(&self) -> String {
        match self {
            Self::EmptyHost => crate::l10n::text("remote-address-empty"),
            Self::BadHost => crate::l10n::text("remote-address-invalid"),
            Self::UnsupportedScheme(s) => {
                crate::l10n::with("remote-address-scheme-error", "scheme", s)
            }
            Self::BadPort(p) => crate::l10n::with("remote-address-port-error", "port", p),
        }
    }
}

/// The shortest run of digits read as a RustDesk ID.
const RUSTDESK_ID_DIGITS: usize = 6;

pub fn parse_address(input: &str) -> Result<ParsedAddress, AddressParseError> {
    let raw = input.trim();
    let (mut protocol, rest) = match raw.split_once("://") {
        Some((scheme, rest)) => (
            Some(
                Protocol::from_key_exact(scheme)
                    .ok_or_else(|| AddressParseError::UnsupportedScheme(scheme.to_owned()))?,
            ),
            rest,
        ),
        None => (None, raw),
    };
    let authority = rest.split('/').next().unwrap_or_default();
    let (username, endpoint) = authority.rsplit_once('@').unwrap_or(("", authority));
    let (host, port) = split_host_port(endpoint)?;
    if host.is_empty() {
        return Err(AddressParseError::EmptyHost);
    }
    let rustdesk_id = host.len() >= RUSTDESK_ID_DIGITS && host.bytes().all(|b| b.is_ascii_digit());
    if rustdesk_id {
        protocol = protocol.or(Some(Protocol::RustDesk));
    } else if host.contains(':') {
        if host.parse::<std::net::Ipv6Addr>().is_err()
            && !host.split_once('%').is_some_and(|(address, scope)| {
                address.parse::<std::net::Ipv6Addr>().is_ok()
                    && !scope.is_empty()
                    && scope
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            })
        {
            return Err(AddressParseError::BadHost);
        }
    } else if !matches!(
        url::Host::parse(host),
        Ok(url::Host::Domain(_) | url::Host::Ipv4(_))
    ) || host
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '%' | '@'))
    {
        return Err(AddressParseError::BadHost);
    }
    Ok(ParsedAddress {
        protocol,
        host: host.to_owned(),
        port,
        username: username.to_owned(),
    })
}

fn split_host_port(text: &str) -> Result<(&str, Option<u16>), AddressParseError> {
    let text = text.trim();
    if text.parse::<std::net::Ipv6Addr>().is_ok()
        || text
            .split_once('%')
            .is_some_and(|(address, _)| address.parse::<std::net::Ipv6Addr>().is_ok())
    {
        return Ok((text, None));
    }
    let (host, port) = if let Some(rest) = text.strip_prefix('[') {
        let (host, tail) = rest.split_once(']').ok_or(AddressParseError::BadHost)?;
        if !host.contains(':') {
            return Err(AddressParseError::BadHost);
        }
        if tail.is_empty() {
            return Ok((host, None));
        }
        let port = tail
            .strip_prefix(':')
            .ok_or_else(|| AddressParseError::BadPort(tail.to_owned()))?;
        (host, port)
    } else {
        match text.split_once(':') {
            Some(parts) => parts,
            None => return Ok((text, None)),
        }
    };
    match port.parse() {
        Ok(port) => Ok((host, Some(port))),
        Err(_) => Err(AddressParseError::BadPort(port.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_accept_names_and_ip_literals_but_refuse_malformed_hosts() {
        for (typed, host, port) in [
            ("office-pc", "office-pc", None),
            ("office-pc.local:3389", "office-pc.local", Some(3389)),
            ("192.168.1.20", "192.168.1.20", None),
            ("2001:db8::1", "2001:db8::1", None),
            ("[2001:db8::1]", "2001:db8::1", None),
            ("[2001:db8::1]:5900", "2001:db8::1", Some(5900)),
            ("fe80::1%eth0", "fe80::1%eth0", None),
            ("42949672960", "42949672960", None),
        ] {
            let parsed = parse_address(typed).unwrap();
            assert_eq!((parsed.host.as_str(), parsed.port), (host, port));
        }
        for typed in [
            "invalid host name",
            "bad[host",
            "[office-pc]",
            "[2001:db8::1",
        ] {
            assert_eq!(parse_address(typed), Err(AddressParseError::BadHost));
        }
    }
}
