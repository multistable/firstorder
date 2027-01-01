// SPDX-License-Identifier: Apache-2.0
//! The description (of an issuer): where it is asked, as it says itself at its well-known address, by the rules of `OpenID` Connect Discovery 1.0, sections 3 and 4, <https://openid.net/specs/openid-connect-discovery-1_0.html#ProviderConfig>.

use std::net::IpAddr;

use access_domain::sign_in;
use http::Uri;
use http::uri::Scheme;
use serde::Deserialize;

/// The path at which each issuer describes itself, after its own.
const WELL_KNOWN: &str = "/.well-known/openid-configuration";

/// Where an issuer is asked: the addresses of its description that signing in needs.
#[derive(Clone, Debug)]
pub(super) struct Description {
    /// Where a browser is sent to be signed in.
    pub(super) sign_in: Uri,
    /// Where a code is exchanged.
    pub(super) exchange: Uri,
    /// Where its keys are published.
    pub(super) keys: Uri,
}

/// What each issuer's description says of it, as the issuer writes it. Any other member is let pass.
#[derive(Deserialize)]
struct Described {
    /// Its name.
    issuer: String,
    /// Where its keys are.
    jwks_uri: String,
}

/// What the description of an issuer that signs people in says beside that. One that signs nobody in gives none of it, or, as a cluster does, a text that is no address.
#[derive(Deserialize)]
struct SigningIn {
    /// Where a browser is sent.
    authorization_endpoint: String,
    /// Where a code is exchanged.
    token_endpoint: String,
}

impl Description {
    /// Reads `body`, what the well-known address of `issuer` answered; none where [`keys`] reads none of it, and where it does not say where people sign in, or gives an address for it that is not [`safe_address`].
    pub(super) fn read(body: &[u8], issuer: &sign_in::Issuer) -> Option<Self> {
        let keys = keys(body, issuer)?;
        let signing_in: SigningIn = serde_json::from_slice(body).ok()?;
        Some(Self {
            sign_in: safe_address(&signing_in.authorization_endpoint)?,
            exchange: safe_address(&signing_in.token_endpoint)?,
            keys,
        })
    }
}

/// Reads from `body`, what the well-known address of `issuer` answered, where the issuer's keys are published; none where it is no description, where it is one of an issuer whose name differs by a character, or where the address is not [`safe_address`].
pub(super) fn keys(body: &[u8], issuer: &sign_in::Issuer) -> Option<Uri> {
    let described: Described = serde_json::from_slice(body).ok()?;
    if described.issuer != issuer.as_str() {
        return None;
    }
    safe_address(&described.jwks_uri)
}

/// Returns the well-known address of `issuer`: its name, without the `/` that ends it where one does, and the path that each issuer describes itself at; none where that is not [`safe_address`], and none where the name has a query or a fragment, which an issuer's has not: the path would be a part of either, and what is asked another address.
pub(super) fn well_known(issuer: &sign_in::Issuer) -> Option<Uri> {
    let name = issuer.as_str();
    if name.contains('?') {
        return None;
    }
    safe_address(&format!(
        "{}{WELL_KNOWN}",
        name.strip_suffix('/').unwrap_or(name)
    ))
}

/// Returns the address `address`, where what is sent to it is read by its server alone, and so may be a person's code or cookie: it is of `https`, or of `http` at a loopback address, written as an address, where an issuer that a person tries the program with may stand. None where it is neither, or is no address; and none where it is of `http` at a name, though it be `localhost`, since a resolver may answer a name with another machine's address. An address with a fragment is none either, since a fragment is never sent, and the type that an address is read into would drop it and say nothing.
///
/// It is the one reader of such an address: of those that an issuer's description gives, and of the program's own, which its caller gives an issuer to send a browser back to.
#[must_use]
pub fn safe_address(address: &str) -> Option<Uri> {
    if address.contains('#') {
        return None;
    }
    let address: Uri = address.parse().ok()?;
    let loopback = address
        .host()?
        .trim_matches(['[', ']'])
        .parse::<IpAddr>()
        .is_ok_and(|ip| ip.is_loopback());
    let scheme = address.scheme()?;
    let safe = *scheme == Scheme::HTTPS || (*scheme == Scheme::HTTP && loopback);
    safe.then_some(address)
}
