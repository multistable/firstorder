// SPDX-License-Identifier: Apache-2.0
//! A person's browser, as the program meets it over HTTP: the one address at which it reaches the program, the two cookies that the program gives it, and whether what it sends comes from the program's own pages. This is the one place that reads a cookie and that writes one, and that of a request to sign in is named nowhere else; that of a sign-in has its name from `wire::endpoints`, since the contract of the API says it; and the judgement of where a request comes from stands beside it, since a browser sends a cookie with what a page of another host of the same site asks of it too.

use std::borrow::Cow;
use std::net::{Ipv6Addr, SocketAddr};

use axum::http::header::{COOKIE, ORIGIN};
use axum::http::uri::Scheme;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Uri};
use wire::Code;
use wire::endpoints::{SIGN_IN_COOKIE, SIGN_IN_COOKIE_HERE};

use crate::answer::{Stop, bug};

/// The address at which people's browsers reach the program: a scheme and a host, with its port where that is not the scheme's own, and no path, as a browser writes the address that a page is from. It is no address that the program listens on, since what ends TLS for it, or passes a request on to it, stands before it; but for a program that one machine alone reaches, whose address [`of_this_machine`](Self::of_this_machine) gives.
///
/// The cookie by which a browser is known as signed in goes with it, since what a browser keeps depends on the address that it was given it at: whoever is told of the address is told of that cookie, and nothing else names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicAddress {
    /// The address, as a browser writes it.
    written: String,
    /// The cookie of a sign-in there.
    sign_in: Cookie,
}

impl PublicAddress {
    /// Reads the public address from `address`, of `https`, or of `http` for a machine that tries the program alone: its host as a browser writes it, a name in lower case and an address of IPv6 in its shortest form; none where it names a user, a path, a query or a port that is no port, since a browser sends back none of the first three, and what stands at each of the program's own paths would be asked elsewhere; and none where what its brackets hold is no address of IPv6, which no browser opens. A fragment is its reader's to refuse, since `address` no longer holds one.
    #[must_use]
    pub fn read(address: &Uri) -> Option<Self> {
        let authority = address.authority()?;
        if address.path() != "/" || address.query().is_some() {
            return None;
        }
        let scheme = address.scheme()?;
        let own = if *scheme == Scheme::HTTPS {
            443
        } else if *scheme == Scheme::HTTP {
            80
        } else {
            return None;
        };
        // What stands before the host is a user, and what stands after it is a port.
        let host = authority.host();
        let port = match authority.as_str().strip_prefix(host)? {
            "" => own,
            port => port.strip_prefix(':')?.parse::<u16>().ok()?,
        };
        let host = match host.strip_prefix('[') {
            Some(rest) => shortest(rest.strip_suffix(']')?.parse().ok()?),
            None => host.to_ascii_lowercase(),
        };
        Some(Self {
            written: if port == own {
                format!("{scheme}://{host}")
            } else {
                format!("{scheme}://{host}:{port}")
            },
            sign_in: Cookie::SIGN_IN,
        })
    }

    /// Returns the public address of a program that listens at `listened`, over plain HTTP, for the browsers of its own machine; none where that is no loopback address, since another machine might then reach it, and what it gives a browser would cross a network in the clear.
    ///
    /// Its sign-in's cookie is named by the port, since a browser keeps cookies by their host and not by their port: so two programs on one machine sign nobody out of the other. And it is not `Secure`, since not every browser keeps such a cookie that came over plain HTTP, from a loopback address too.
    #[must_use]
    pub fn of_this_machine(listened: SocketAddr) -> Option<Self> {
        if !listened.ip().is_loopback() {
            return None;
        }
        let address = Self::read(&format!("http://{listened}").parse().ok()?)?;
        Some(Self {
            sign_in: Cookie {
                name: format!("{SIGN_IN_COOKIE_HERE}{}", listened.port()).into(),
                kept: "HttpOnly; SameSite=Lax; Path=/",
            },
            ..address
        })
    }

    /// Returns the address of `path`, one of the program's own paths, which opens with `/`, as a browser reaches it.
    #[must_use]
    pub fn of(&self, path: &str) -> String {
        format!("{}{path}", self.written)
    }

    /// Returns the cookie by which a browser that reaches the program there is known as signed in. An endpoint reads it by [`shown`](crate::shown) alone.
    #[must_use]
    pub const fn sign_in(&self) -> &Cookie {
        &self.sign_in
    }
}

/// Returns `address` in the brackets of a host, in the one form in which a browser writes it, as <https://url.spec.whatwg.org/#concept-ipv6-serializer> states it: the longest run of zeros left out, and every part in hexadecimal. The standard library writes the two last parts of an address that maps one of IPv4 as that one, with dots, which a browser never does.
fn shortest(address: Ipv6Addr) -> String {
    if address.to_ipv4_mapped().is_some() {
        let [.., high, low] = address.segments();
        return format!("[::ffff:{high:x}:{low:x}]");
    }
    format!("[{address}]")
}

/// The header by which a browser says how the site of the page that made a request stands to the one that it is sent to, as <https://www.w3.org/TR/fetch-metadata/#sec-fetch-site-header> states it. No page can set it.
const SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

/// A cookie that the program gives a person's browser: that of a sign-in, which [`PublicAddress::sign_in`] gives alone, or that of a request to sign in, [`Cookie::REQUEST`]. No page's script can read either, and a page of another site sends neither, but for an address of ours that it has the browser go to.
///
/// Its name opens with `__Host-`, by which a browser keeps it only where it is `Secure`, is of the whole site and names no domain, and sends it to the host that gave it alone; but for that of a sign-in at one machine's own address, which [`PublicAddress::of_this_machine`] says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cookie {
    /// Its name.
    name: Cow<'static, str>,
    /// How the browser is to keep it, but for how long, as the header that gives it says.
    kept: &'static str,
}

impl Cookie {
    /// The one by which a return is known to come from the browser that asked to sign in.
    pub const REQUEST: Self = Self::of_its_host("__Host-firstorder-request");

    /// The one by which a browser is known as signed in, at every public address but one machine's own.
    const SIGN_IN: Self = Self::of_its_host(SIGN_IN_COOKIE);

    /// Returns the cookie `name`, which opens with `__Host-`, as a browser is to keep one.
    const fn of_its_host(name: &'static str) -> Self {
        Self {
            name: Cow::Borrowed(name),
            kept: "Secure; HttpOnly; SameSite=Lax; Path=/",
        }
    }

    /// Returns its value as `headers` show it; none where they show none, or more than one, since no browser of ours holds two. A browser sends every cookie that it keeps for the host on one line, and what another program of the same site gave it may hold any byte, so the line is read as bytes, and the value of this one alone as text.
    #[must_use]
    pub fn shown<'a>(&self, headers: &'a HeaderMap) -> Option<&'a str> {
        let lines = headers.get_all(COOKIE).iter();
        // The only white space of ASCII that a header's value holds is a space and a tab. No other
        // is trimmed, since a name that opens with one of Unicode's is another program's cookie.
        let mut values = lines
            .flat_map(|line| line.as_bytes().split(|byte| *byte == b';'))
            .map(|pair| pair.trim_ascii().splitn(2, |byte| *byte == b'='))
            .filter_map(|mut pair| Some((pair.next()?, pair.next()?)))
            .filter_map(|(name, value)| (name == self.name.as_bytes()).then_some(value));
        match (values.next(), values.next()) {
            (Some(value), None) => str::from_utf8(value).ok(),
            (Some(_), Some(_)) | (None, _) => None,
        }
    }

    /// Returns what the header `Set-Cookie` gives it by, with `value`, for the browser to keep `seconds` at most. The header is marked as one that nothing prints.
    ///
    /// # Errors
    ///
    /// `bug` where `value` holds what no header does.
    pub fn given(&self, value: &str, seconds: u32) -> Result<HeaderValue, Stop> {
        let Self { name, kept } = self;
        let text = format!("{name}={value}; {kept}; Max-Age={seconds}");
        let mut given = HeaderValue::from_str(&text).map_err(|_| bug("cookie_unwritten"))?;
        given.set_sensitive(true);
        Ok(given)
    }

    /// Returns what the header `Set-Cookie` takes it back by, so that the browser keeps it no more.
    ///
    /// # Errors
    ///
    /// `bug`, as [`given`](Self::given) says.
    pub fn taken_back(&self) -> Result<HeaderValue, Stop> {
        self.given("", 0)
    }
}

/// Refuses a request, by its `headers`, that does not come from a page of the program's own, at `public`, as its browser says: by `Sec-Fetch-Site`, which each browser that people use today sends, and otherwise by `Origin`. It is asked of what a page calls that a cookie answers for, or that gives one, before any store is, since a browser sends the cookie with what a page of another host of the same site asks for too: of each request to an endpoint by a browser's sign-in, a read as well as a write, by [`Browser::held`](crate::Browser::held), among them. An address of signing in that a browser goes to itself is not asked it, though it may give a cookie and a cookie may answer for it: a link of anybody's sends a browser to one, and the issuer's page to the other. A call that shows a token owes it nothing: no page can have a browser send one.
///
/// # Errors
///
/// `bad_request` where neither says so.
pub fn from_our_page(headers: &HeaderMap, public: &PublicAddress) -> Result<(), Stop> {
    let only = |name: HeaderName| {
        let mut values = headers.get_all(name).iter();
        (values.next(), values.next())
    };
    let ours = match only(SITE) {
        (Some(site), None) => site == "same-origin",
        (Some(_), Some(_)) => false,
        (None, _) => {
            matches!(only(ORIGIN), (Some(origin), None) if origin == public.written.as_str())
        }
    };
    if ours {
        return Ok(());
    }
    Err(Stop::new(
        Code::BadRequest,
        "The request does not say that it comes from a page of the program's own, and a browser may send its person's cookie with what another page asks for.",
        "Make the request from a page that the program serves, opened at its public address, so that the browser says `Sec-Fetch-Site: same-origin`, or names that address as the `Origin`.",
    ))
}
