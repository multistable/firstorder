// SPDX-License-Identifier: Apache-2.0
//! How people sign in from a browser to the program that serves them: by an issuer, as a line of `serve` says of it by its three flags, read before the program listens or connects; by the opening of `up`, which is told of none; or not at all, where `serve` is told of none. With it is the refusal of any flag that names an issuer, of people or of pools. And the addresses of signing in, each so, over the two stores of the organisation that a request names. And beside them access's endpoints, that at which a caller asks who they are and those of the organisation's tokens, over the same two stores, however people sign in.

use access_api::{BACK, CallersOwn, SignsIn};
use access_application::{Client, Expected, IssuerName};
use access_infrastructure::{OpenIdIssuer, Unbuilt, safe_address};
use axum::Router;
use board_api::Stores;
use board_application::{BrowserParts, PolicyNames, TokenParts};
use board_infrastructure::PostgresStore;
use cli::{IssuerGiven, Refused};
use firstorder_http::PublicAddress;
use pg::Bound;
use serde_json::Value;
use wire::Code;
use wire::access::OrganisationId;

use crate::machine::random;
use crate::up::Opened;

/// The issuer that a line of `serve` names, as it is asked over HTTPS, with what is expected of it and where it sends a browser back.
type People = SignsIn<OpenIdIssuer>;

/// How people sign in from a browser to a program that serves them.
pub(crate) enum SigningIn {
    /// By the issuer that a line of `serve` names.
    Issuer(Box<People>),
    /// Not at all, since a line of `serve` names no issuer.
    Nobody,
    /// By the opening that `up` made, and so as the person who runs it. No line of `serve` gives one.
    Opening(Opened),
}

impl SigningIn {
    /// Reads what a line of `serve` says of how people sign in: by the issuer that `given` says, or, where it names none, not at all.
    ///
    /// # Errors
    ///
    /// What [`read`] says.
    pub(super) fn read(given: Option<&IssuerGiven>) -> Result<Self, Box<Refused>> {
        given.map_or(Ok(Self::Nobody), |given| {
            let people = read(given)?;
            Ok(Self::Issuer(Box::new(people)))
        })
    }

    /// Returns the address at which people's browsers reach the program; none where nobody signs in to it from one.
    pub(super) const fn public(&self) -> Option<&PublicAddress> {
        match self {
            Self::Issuer(people) => Some(&people.public),
            Self::Nobody => None,
            Self::Opening(opened) => Some(opened.public()),
        }
    }
}

/// Reads what `given`, the three flags of a line, says of the issuer: the issuer's name, the client that it knows this program as, and the address at which browsers reach this program, to which it sends them back. It asks the issuer nothing.
///
/// # Errors
///
/// `usage` where one of the three is not what its flag takes, by that flag, and with nothing of what it was given; and `bug` where the machine has no roots of trust to ask an issuer by.
fn read(given: &IssuerGiven) -> Result<People, Box<Refused>> {
    let public = safe_address(&given.public_address)
        .and_then(|address| PublicAddress::read(&address))
        .ok_or_else(|| {
            misgiven(
                IssuerGiven::PUBLIC_ADDRESS,
                "an address of `https`, or of `http` at a loopback address, with no user, no path, no query and no fragment",
                "Give `--public-address` the address at which people open the program's pages, written `https://<host>[:<port>]`, or `http://<loopback address>:<port>` to try it on one machine, in a browser that keeps a `Secure` cookie there, which not every one does.",
            )
        })?;
    let client = Client::read(&given.client).map_err(|_| {
        misgiven(
            IssuerGiven::CLIENT,
            "a client's id, which has one character at least",
            "Give `--client` the id by which the issuer knows this program, as a client with no secret.",
        )
    })?;
    let expected = Expected {
        issuer: IssuerName::read(&given.name).map_err(|_| no_issuer(IssuerGiven::NAME))?,
        client,
        required: Vec::new(),
    };
    let issuer = OpenIdIssuer::new(&expected, public.of(BACK))
        .map_err(|why| unbuilt(IssuerGiven::NAME, &why))?;
    Ok(SignsIn {
        issuer,
        expected,
        public,
    })
}

/// Refuses what `flag` gives, which names no issuer that could be asked.
pub(super) fn no_issuer(flag: &'static str) -> Box<Refused> {
    misgiven(
        flag,
        "an issuer's name, which is an address of `https`, or of `http` at a loopback address, with no query and no fragment",
        &format!(
            "Give `{flag}` the name that the issuer gives itself, character by character, as the document at its `/.well-known/openid-configuration` says it under `issuer`, written `https://<host>[:<port>][/<path>]`."
        ),
    )
}

/// Refuses what `flag` gives, which names an issuer that nothing was made to ask, as `why` says: `usage`, by the flag, where its name is no address to ask, and `bug` where the machine has no roots of trust to ask one by.
pub(super) fn unbuilt(flag: &'static str, why: &Unbuilt) -> Box<Refused> {
    match why {
        Unbuilt::Address => no_issuer(flag),
        Unbuilt::Roots(_) => Refused::new(
            Code::Bug,
            &format!("{why}."),
            "Give the machine the roots of trust that its system keeps, and run it again.",
        ),
    }
}

/// Refuses what `flag` gives, which is not `what`, with `fix`. It never says what was given back, since that may be a database's address with its password, given to the wrong flag.
fn misgiven(flag: &'static str, what: &str, fix: &str) -> Box<Refused> {
    Refused::usage(&format!("What `{flag}` gives is not {what}."), fix)
        .told([("argument", Value::from(flag))])
}

/// Returns the addresses of signing in as `signing_in` says, each request on both stores of the organisation that it names, on the database that `bind` binds to it; and, where nobody signs in, addresses that each say so and by which flags `serve` is told of an issuer.
pub(super) fn addresses(
    signing_in: SigningIn,
    bind: impl Fn(&OrganisationId) -> Bound + Send + Sync + 'static,
) -> Router {
    let browsers = move |organisation: &OrganisationId| {
        let bound = bind(organisation);
        BrowserParts {
            board: PostgresStore::new(bound.clone()),
            access: access_infrastructure::PostgresStore::new(bound),
        }
    };
    let draw = || random().ok();
    match signing_in {
        SigningIn::Issuer(people) => access_api::addresses(*people, browsers, draw),
        SigningIn::Nobody => access_api::no_issuer(&format!(
            "Run `serve --part front` with `{}`, `{}` and `{}`, for people to sign in to it from a browser.",
            IssuerGiven::NAME,
            IssuerGiven::CLIENT,
            IssuerGiven::PUBLIC_ADDRESS,
        )),
        SigningIn::Opening(opened) => access_api::by_opening(opened.into_opens(), browsers, draw),
    }
}

/// Returns access's endpoints, on the two stores that `stores` makes of the organisation that the caller's own credential names: access's, which knows whose it is and keeps the tokens, and the board's, whose policy in force names the organisation and the person and judges who reads or ends a token of another's, and whose log says each end. A browser's sign-in opens each where `public` is the address at which browsers reach the program.
pub(super) fn endpoints(
    stores: impl Fn(&OrganisationId) -> Stores<PostgresStore, access_infrastructure::PostgresStore>
    + Clone
    + Send
    + Sync
    + 'static,
    public: Option<PublicAddress>,
) -> Router {
    let of_tokens = stores.clone();
    let tokens = move |organisation: &OrganisationId| {
        let Stores { board, access } = of_tokens(organisation);
        TokenParts {
            organisation: organisation.clone(),
            board,
            access,
        }
    };
    let own = move |organisation: &OrganisationId| {
        let Stores { board, access } = stores(organisation);
        CallersOwn {
            access,
            names: PolicyNames { board },
        }
    };
    access_api::caller(own, public.clone()).merge(access_api::tokens(tokens, public))
}
