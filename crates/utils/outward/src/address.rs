// SPDX-License-Identifier: Apache-2.0
//! Which address a question may go to, and which one an answer may lead it on to.

use std::net::IpAddr;

use http::Uri;
use http::uri::Scheme;

/// Returns whether a question may go to `address`: one of `https`, or one of plain `http` at a loopback address that is written as an address, since whoever is on the way to any other could read what is sent there, or change it. A name is no loopback address, `localhost` among them, since a resolver may answer it with another machine's. An address that names a user before its host is none that may be asked, since nothing would send what it holds, and a library may write it.
///
/// # Examples
///
/// ```
/// use firstorder_outward::may_be_asked;
///
/// assert!(may_be_asked(&"https://forge.example/api".parse()?));
/// assert!(may_be_asked(&"http://127.0.0.1:8080/api".parse()?));
/// assert!(!may_be_asked(&"http://localhost:8080/api".parse()?));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn may_be_asked(address: &Uri) -> bool {
    let (Some(scheme), Some(authority)) = (address.scheme(), address.authority()) else {
        return false;
    };
    let names_a_user = authority.as_str().contains('@');
    let loopback = || {
        bare(authority.host())
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
    };
    !names_a_user && (*scheme == Scheme::HTTPS || (*scheme == Scheme::HTTP && loopback()))
}

/// Returns `host` without the brackets that enclose it, as those of an address of IPv6 do, and as it is where none do: what the library that connects reads of it, so that a host which that library looks up as a name is judged as one.
fn bare(host: &str) -> &str {
    host.strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host)
}

/// Returns the port that `address` names, or its scheme's where it names none.
pub(crate) fn port(address: &Uri) -> u16 {
    let schemes = if address.scheme() == Some(&Scheme::HTTP) {
        80
    } else {
        443
    };
    address.port_u16().unwrap_or(schemes)
}

/// Returns the address that `location`, a redirect's, leads to from `address`, where it is on the server of `address` and may be asked; and none where it is on another, or is written in a form that is neither a whole address nor a path from the server's root, so that nobody guesses at one.
pub(crate) fn led(address: &Uri, location: &str) -> Option<Uri> {
    // Two slashes open the name of a server, and no path.
    let to = if location.starts_with('/') && !location.starts_with("//") {
        let mut parts = address.clone().into_parts();
        parts.path_and_query = Some(location.parse().ok()?);
        Uri::from_parts(parts).ok()?
    } else {
        location.parse().ok()?
    };
    (on_one_server(address, &to) && may_be_asked(&to)).then_some(to)
}

/// Returns whether `one` and `other` are addresses of one server: of one scheme, one name, in whatever case, and one port.
fn on_one_server(one: &Uri, other: &Uri) -> bool {
    let named = match (one.host(), other.host()) {
        (Some(one), Some(other)) => one.eq_ignore_ascii_case(other),
        (None, _) | (_, None) => false,
    };
    named && one.scheme() == other.scheme() && port(one) == port(other)
}
