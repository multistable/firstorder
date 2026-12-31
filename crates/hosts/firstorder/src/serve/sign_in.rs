// SPDX-License-Identifier: Apache-2.0
//! The issuer that people sign in at from a browser, in the program that serves them: what a line of `serve` says of it by its three flags, read before the program listens or connects.

use access_application::{Client, Expected, IssuerName};
use access_infrastructure::{OpenIdIssuer, Unbuilt, safe_address};
use cli::{IssuerGiven, Refused};
use firstorder_http::PublicAddress;
use serde_json::Value;
use wire::Code;

/// The path that the issuer sends a browser back to.
const BACK: &str = "/v1/login/callback";

/// Reads what `given`, the three flags of a line, says of the issuer: the issuer's name, the client that it knows this program as, and the address at which browsers reach this program, to which it sends them back.
///
/// # Errors
///
/// `usage` where one of the three is not what its flag takes, by that flag, and with nothing of what it was given; and `bug` where the machine has no roots of trust to ask an issuer by.
pub(super) fn read(given: &IssuerGiven) -> Result<(), Box<Refused>> {
    let public = safe_address(&given.public_address)
        .and_then(|address| PublicAddress::read(&address))
        .ok_or_else(|| {
            misgiven(
                IssuerGiven::PUBLIC_ADDRESS,
                "an address of `https`, or of `http` at a loopback address, with no user, no path, no query and no fragment",
                "Give `--public-address` the address at which people open the program's pages, written `https://<host>[:<port>]`, or `http://<loopback address>:<port>` to try it on one machine.",
            )
        })?;
    let client = Client::read(&given.client).map_err(|_| {
        misgiven(
            IssuerGiven::CLIENT,
            "a client's id, which has one character at least",
            "Give `--client` the id that the issuer gave this program as one of its clients.",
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
    OpenIdIssuer::new(&expected, public.of(BACK)).map_err(|unbuilt| match unbuilt {
        Unbuilt::Address => no_issuer(),
        Unbuilt::Roots(_) => Refused::new(
            Code::Bug,
            &format!("{unbuilt}."),
            "Give the machine the roots of trust that its system keeps, and run it again.",
        ),
    })?;
    Ok(())
}

/// Refuses what `flag` gives, which is not `what`, with `fix`. It never says what was given back, since that may be a database's address with its password, given to the wrong flag.
fn misgiven(flag: &'static str, what: &str, fix: &str) -> Box<Refused> {
    Refused::usage(&format!("What `{flag}` gives is not {what}."), fix)
        .told([("argument", Value::from(flag))])
}
