// SPDX-License-Identifier: Apache-2.0
//! The issuer that people sign in at from a browser, in the program that serves them: what a line of `serve` says of it by its three flags, read before the program listens or connects; and the addresses of signing in, by that issuer, over the two stores of the organisation that a request names, or as those of a program that is told of none. And beside them the endpoint at which a caller asks who they are, over the same two stores, whichever of the two the program is.

use access_api::{BACK, CallersOwn, SignsIn};
use access_application::{Client, Expected, IssuerName};
use access_infrastructure::{OpenIdIssuer, Unbuilt, safe_address};
use axum::Router;
use board_api::Stores;
use board_application::{BrowserParts, PolicyNames};
use board_infrastructure::PostgresStore;
use cli::{IssuerGiven, Refused};
use firstorder_http::PublicAddress;
use pg::Bound;
use serde_json::Value;
use wire::Code;
use wire::access::OrganisationId;

use crate::machine::random;

/// Whom the program signs people in by, where it is told: the issuer, as it is asked over HTTPS, with what is expected of it and where it sends a browser back.
pub(super) type People = SignsIn<OpenIdIssuer>;

/// Reads what `given`, the three flags of a line, says of the issuer: the issuer's name, the client that it knows this program as, and the address at which browsers reach this program, to which it sends them back. It asks the issuer nothing.
///
/// # Errors
///
/// `usage` where one of the three is not what its flag takes, by that flag, and with nothing of what it was given; and `bug` where the machine has no roots of trust to ask an issuer by.
pub(super) fn read(given: &IssuerGiven) -> Result<People, Box<Refused>> {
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
    let no_issuer = || {
        misgiven(
            IssuerGiven::NAME,
            "an issuer's name, which is an address of `https`, or of `http` at a loopback address, with no query and no fragment",
            "Give `--issuer` the name that the issuer gives itself, character by character, as the document at its `/.well-known/openid-configuration` says it under `issuer`, written `https://<host>[:<port>][/<path>]`.",
        )
    };
    let expected = Expected {
        issuer: IssuerName::read(&given.name).map_err(|_| no_issuer())?,
        client,
        required: Vec::new(),
    };
    let issuer =
        OpenIdIssuer::new(&expected, public.of(BACK)).map_err(|unbuilt| match unbuilt {
            Unbuilt::Address => no_issuer(),
            Unbuilt::Roots(_) => Refused::new(
                Code::Bug,
                &format!("{unbuilt}."),
                "Give the machine the roots of trust that its system keeps, and run it again.",
            ),
        })?;
    Ok(SignsIn {
        issuer,
        expected,
        public,
    })
}

/// Refuses what `flag` gives, which is not `what`, with `fix`. It never says what was given back, since that may be a database's address with its password, given to the wrong flag.
fn misgiven(flag: &'static str, what: &str, fix: &str) -> Box<Refused> {
    Refused::usage(&format!("What `{flag}` gives is not {what}."), fix)
        .told([("argument", Value::from(flag))])
}

/// Returns the addresses of signing in, by `people`, where the program is told of an issuer, each request on both stores of the organisation that it names, on the database that `bind` binds to it; and, where the program is told of none, as `up` is not, addresses that each say so and by which flags `serve` is told.
pub(super) fn addresses(
    people: Option<People>,
    bind: impl Fn(&OrganisationId) -> Bound + Send + Sync + 'static,
) -> Router {
    let Some(people) = people else {
        return access_api::no_issuer(&format!(
            "Run `serve --part front` with `{}`, `{}` and `{}`, for people to sign in to it from a browser.",
            IssuerGiven::NAME,
            IssuerGiven::CLIENT,
            IssuerGiven::PUBLIC_ADDRESS,
        ));
    };
    let browsers = move |organisation: &OrganisationId| {
        let bound = bind(organisation);
        BrowserParts {
            board: PostgresStore::new(bound.clone()),
            access: access_infrastructure::PostgresStore::new(bound),
        }
    };
    access_api::addresses(people, browsers, || random().ok())
}

/// Returns the endpoint at which a caller asks who they are, on the two stores that `stores` makes of the organisation that their own credential names: access's, which knows whose it is, and the board's, whose policy in force names the organisation and the person. A browser's sign-in opens it where `public` is the address at which browsers reach the program.
pub(super) fn caller(
    stores: impl Fn(&OrganisationId) -> Stores<PostgresStore, access_infrastructure::PostgresStore>
    + Send
    + Sync
    + 'static,
    public: Option<PublicAddress>,
) -> Router {
    let own = move |organisation: &OrganisationId| {
        let Stores { board, access } = stores(organisation);
        CallersOwn {
            access,
            names: PolicyNames { board },
        }
    };
    access_api::caller(own, public)
}
