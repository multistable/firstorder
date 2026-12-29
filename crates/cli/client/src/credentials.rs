// SPDX-License-Identifier: Apache-2.0
//! Where the server is and the token that calls it: both from the program's environment, or both from the credentials file, and never one of each, so that a token goes only to the address that it came with; and the organisation whose endpoints are called, read from the token's own text, so that neither goes with another's. A caller that has both already, as a pool's runner, gives them as values.

use std::ffi::OsString;
use std::fmt::{self, Debug, Formatter};

use ureq::http::Uri;
use ureq::http::uri::Scheme;
use wire::access::OrganisationId;
use wire::{Code, Credentials, CredentialsFile, organisation_of};

use crate::call::Stop;
use crate::shell::quoted;

/// The variable of the program's environment that holds the server's address, as `http://<host>:<port>`.
pub const URL_VARIABLE: &str = "FIRSTORDER_URL";

/// The variable of the program's environment that holds the token, which goes only with the address of [`URL_VARIABLE`].
pub const TOKEN_VARIABLE: &str = "FIRSTORDER_TOKEN";

/// The line that writes the credentials file, as a fix quotes it, and where it is run.
const WRITES: &str = "`firstorder up` in a git repository";

/// Where the server's address and the token were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// In [`URL_VARIABLE`] and [`TOKEN_VARIABLE`].
    Variables,
    /// In the credentials file at this path.
    File(String),
    /// In neither: the caller gave both, and names here the place that it had them from, as a refusal says it after "that" or "Give".
    Given(String),
}

/// The server that is called, the token that it is called with and the organisation that the token names, with where they were found.
#[derive(Clone, PartialEq, Eq)]
pub struct Server {
    /// The server's address, as `http://<host>:<port>`, with no `/` after it.
    url: String,
    /// The token.
    token: String,
    /// The organisation that the token's text names.
    organisation: OrganisationId,
    /// Where both were found.
    source: Source,
}

impl Server {
    /// Returns the server at `url`, called with `token`, both given as values by a caller that had them from `place`, as `the pool's file`, which each refusal names.
    ///
    /// # Errors
    ///
    /// `usage` where the address or the token is not one, as [`found`] says of those that it finds.
    pub fn given(url: &str, token: String, place: &str) -> Result<Self, Box<Stop>> {
        let held = judged(
            Held {
                value: url,
                whence: place,
                fix: &format!(
                    "Give {place} the server's address, as `http://127.0.0.1:7171`, which `up` says once it serves."
                ),
            },
            Held {
                value: Ok(token),
                whence: place,
                fix: &format!("Give {place} a token of the server's, whole and on one line."),
            },
            Source::Given(place.to_owned()),
        );
        held.map_err(Box::new)
    }

    /// Returns the server's address, as `http://<host>:<port>`.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Returns the token.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Returns the organisation that the token's text names, whose endpoints each call asks.
    #[must_use]
    pub const fn organisation(&self) -> &OrganisationId {
        &self.organisation
    }

    /// Returns where the address and the token were found.
    #[must_use]
    pub const fn source(&self) -> &Source {
        &self.source
    }
}

impl Debug for Server {
    /// Writes the address and where it was found, and never the token, nor the organisation that its text names.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Server")
            .field("url", &self.url)
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}

/// The path of a credentials file that is not read, by whether anything can be reached there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Something stands at this path, which its user may move away.
    Reached(String),
    /// Nothing can be reached at this path, nor moved from it, since its folder cannot be entered or is no folder.
    Barred(String),
}

/// The credentials file, as the host found it where it looks for it.
#[derive(Clone, PartialEq, Eq)]
pub enum Filed {
    /// No file where the host looks, at this path; or no path, where the environment names no folder of the user's to look in.
    Missing(Option<String>),
    /// A file at this path that someone besides its owner may read or write, which is not read.
    Open(String),
    /// A file that could not be read, or that is no credentials file: its path, and why, in a sentence that holds nothing of the file.
    Unread {
        /// Its path, and whether anything can be reached there.
        path: Reach,
        /// Why it was not read.
        why: String,
    },
    /// The file at this path, read whole.
    Read {
        /// Its path.
        path: String,
        /// What it holds.
        credentials: CredentialsFile,
    },
    /// The file at this path, whose first credentials alone read: one of its `others` is no `url` and `token`.
    FirstAlone {
        /// Its path.
        path: String,
        /// Its first credentials.
        first: Credentials,
    },
}

impl Debug for Filed {
    /// Writes where the file is and how it was found, and never its token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(path) => formatter.debug_tuple("Missing").field(path).finish(),
            Self::Open(path) => formatter.debug_tuple("Open").field(path).finish(),
            Self::Unread { path, why } => formatter
                .debug_struct("Unread")
                .field("path", path)
                .field("why", why)
                .finish(),
            Self::Read {
                path,
                credentials: _,
            } => formatter
                .debug_struct("Read")
                .field("path", path)
                .finish_non_exhaustive(),
            Self::FirstAlone { path, first: _ } => formatter
                .debug_struct("FirstAlone")
                .field("path", path)
                .finish_non_exhaustive(),
        }
    }
}

/// Returns the server that the command line calls, and the token that it calls with: from `url`, the value of [`URL_VARIABLE`], and `token`, that of [`TOKEN_VARIABLE`], where `url` is set; else from the first credentials of the credentials file, which `file` reads only then. Never one of each: where `url` is set the file is not read, and a token that only the file holds is not sent.
///
/// # Errors
///
/// `not_signed_in` where neither names a server, the file is not read, or `url` is set and `token` is not; `usage` where an address or a token is not one, a token that no header can carry, or one whose text names no organisation, naming its variable or its file.
pub fn found(
    url: Option<OsString>,
    token: Option<OsString>,
    file: impl FnOnce() -> Filed,
) -> Result<Server, Box<Stop>> {
    match url.filter(|url| !url.is_empty()) {
        Some(url) => variables(url, token).map_err(Box::new),
        None => filed(file()).map_err(Box::new),
    }
}

/// Returns the server of `url`, the value of [`URL_VARIABLE`], called with `token`, that of [`TOKEN_VARIABLE`]; a token that only the credentials file holds never goes with that address, and no call goes with none, so a `url` with no `token` is refused.
fn variables(url: OsString, token: Option<OsString>) -> Result<Server, Stop> {
    let set = format!(
        "Set `{TOKEN_VARIABLE}` to a token of the server's, on one line, as the one that `up` writes to the credentials file of whoever runs it, or the one that was written to a file for an organisation's first admin as the organisation was made"
    );
    let fix = format!("{set}.");
    let token = match token.filter(|token| !token.is_empty()) {
        Some(token) => token.into_string().map_err(|_| {
            Stop::new(
                Code::Usage,
                &format!("`{TOKEN_VARIABLE}` is no UTF-8 text, and a token is."),
                &fix,
            )
        }),
        None => Err(Stop::new(
            Code::NotSignedIn,
            &format!(
                "`{URL_VARIABLE}` is set and `{TOKEN_VARIABLE}` is not, and no call goes without a token."
            ),
            &format!(
                "{set}; or unset `{URL_VARIABLE}`, and both are read from the credentials file."
            ),
        )),
    };
    // An address that is no UTF-8 text is no address, as an empty one is none.
    let url = url.into_string().unwrap_or_default();
    judged(
        Held {
            value: &url,
            whence: &format!("`{URL_VARIABLE}`"),
            fix: &format!(
                "Give `{URL_VARIABLE}` the server's address, as `http://127.0.0.1:7171`, which `up` says once it serves."
            ),
        },
        Held {
            value: token,
            whence: &format!("`{TOKEN_VARIABLE}`"),
            fix: &fix,
        },
        Source::Variables,
    )
}

/// Returns the server that the credentials file, as `filed` says the host found it, names, called with its token.
fn filed(filed: Filed) -> Result<Server, Stop> {
    let write = |path: &str| {
        format!(
            "Set `{URL_VARIABLE}` and `{TOKEN_VARIABLE}`, or run {WRITES}, which writes the credentials file `{path}`."
        )
    };
    match filed {
        Filed::Missing(None) => Err(Stop::new(
            Code::NotSignedIn,
            &format!(
                "No server is named: `{URL_VARIABLE}` is not set, and the environment names no folder to look for a credentials file in."
            ),
            &format!(
                "Set `{URL_VARIABLE}` and `{TOKEN_VARIABLE}`, or set `HOME` and run {WRITES}, which writes the credentials file."
            ),
        )),
        Filed::Missing(Some(path)) => Err(Stop::new(
            Code::NotSignedIn,
            &format!(
                "No server is named: `{URL_VARIABLE}` is not set, and no credentials file is at `{path}`."
            ),
            &write(&path),
        )),
        Filed::Open(path) => Err(Stop::new(
            Code::NotSignedIn,
            &format!(
                "The credentials file at `{path}` may be read or written by others than its owner, so it is not read."
            ),
            &format!(
                "Let its owner alone read and write it, as `chmod 600 {}`; or, where others may have read it, move it away and run {WRITES}, which writes another, with another token.",
                quoted(&path)
            ),
        )),
        Filed::Unread { path, why } => {
            let (path, mend) = match path {
                Reach::Reached(path) => (
                    path,
                    format!("move the file away and run {WRITES}, which writes another."),
                ),
                Reach::Barred(path) => (
                    path,
                    "make the file's folder one that this user may read and write in, and run the command again.".to_owned(),
                ),
            };
            Err(Stop::new(
                Code::NotSignedIn,
                &format!("The credentials file at `{path}` is not read: {why}"),
                &format!("Set `{URL_VARIABLE}` and `{TOKEN_VARIABLE}`, or {mend}"),
            ))
        }
        Filed::Read {
            path,
            credentials: CredentialsFile { first, others: _ },
        }
        | Filed::FirstAlone { path, first } => {
            let whence = format!("the credentials file at `{path}`");
            let fix = write(&path);
            judged(
                Held {
                    value: &first.url,
                    whence: &whence,
                    fix: &fix,
                },
                Held {
                    value: Ok(first.token),
                    whence: &whence,
                    fix: &fix,
                },
                Source::File(path),
            )
        }
    }
}

/// A value that a place holds, with what a refusal of it says of that place.
#[derive(Clone, Copy)]
struct Held<'a, T> {
    /// The value.
    value: T,
    /// The place, as a refusal names it: a variable, or the credentials file at its path.
    whence: &'a str,
    /// What to do in that place about a value that is refused.
    fix: &'a str,
}

/// Returns the server at `address`, called with `token`, both found in `source`: the one judgement of an address and a token, whichever place holds them. The address is judged first, since a token goes only to the address that it came with, and so a token that its place could not give is told only once the address is one.
///
/// # Errors
///
/// `usage` for an address of TLS, then for one that is no `http://<host>:<port>`; then what `token` holds in a token's place; then `usage` for a token that no header can carry, and for one whose text names no organisation. Each names its own place.
fn judged(
    address: Held<'_, &str>,
    token: Held<'_, Result<String, Stop>>,
    source: Source,
) -> Result<Server, Stop> {
    let Held { value, whence, fix } = address;
    if secure(value) {
        return Err(unspoken(whence));
    }
    let url = self::address(value).ok_or_else(|| {
        Stop::new(
            Code::Usage,
            &format!("The address that {whence} holds is no `http://<host>:<port>`."),
            fix,
        )
    })?;
    let Held { value, whence, fix } = token;
    let token = value?;
    if !carried(&token) {
        return Err(Stop::new(
            Code::Usage,
            &format!(
                "The token that {whence} holds cannot be carried in a header: it holds a line break, or another character that no header may."
            ),
            fix,
        ));
    }
    let organisation = organisation_of(&token).ok_or_else(|| unnamed(whence, fix))?;
    Ok(Server {
        url,
        token,
        organisation,
        source,
    })
}

/// Returns `text` as a server's address, `http://` and a host with its port, with no `/` after it, as the library of HTTP reads an address; none where it is not one: an address of another scheme, as one of TLS, which the command line does not speak yet; with no host; with no port, or one that is no port from 1 to 65535; with a user; or with a path but `/`, or a query.
#[must_use]
pub fn address(text: &str) -> Option<String> {
    let read: Uri = text.parse().ok()?;
    let authority = read.authority()?;
    let plain = read.scheme() == Some(&Scheme::HTTP)
        && !authority.host().is_empty()
        && !authority.as_str().contains('@')
        && authority.port_u16().is_some_and(|port| port != 0)
        && ["", "/"].contains(&read.path())
        && read.query().is_none();
    plain.then(|| format!("http://{authority}"))
}

/// Returns whether `text` is an address of TLS, `https://`, as the library of HTTP reads an address.
fn secure(text: &str) -> bool {
    text.parse::<Uri>()
        .is_ok_and(|read| read.scheme() == Some(&Scheme::HTTPS))
}

/// Returns the refusal of an address of TLS that `whence` holds: the command line speaks no TLS yet, and the fix offers no other scheme, since the same server over plain HTTP would carry the token in the clear.
fn unspoken(whence: &str) -> Stop {
    Stop::new(
        Code::Usage,
        &format!(
            "The address that {whence} holds is one of TLS, `https://`, and the command line speaks no TLS yet: it calls a server over plain HTTP alone, as the one that `up` runs."
        ),
        "Call a server of TLS from a client that speaks it; the card commands call only a server on plain HTTP, as the one that `up` runs on this machine.",
    )
}

/// Returns the refusal of a token that `whence` holds and whose text names no organisation, with `fix`, its place's own: there is no organisation whose endpoints it could call. It holds nothing of the token.
fn unnamed(whence: &str, fix: &str) -> Stop {
    Stop::new(
        Code::Usage,
        &format!(
            "The token that {whence} holds is no token of ours: its text names no organisation."
        ),
        fix,
    )
}

/// Returns whether `token` can be carried in the header that each call sends it in, as the library of HTTP reads a header's value.
fn carried(token: &str) -> bool {
    ureq::http::HeaderValue::try_from(format!("Bearer {token}")).is_ok()
}
