// SPDX-License-Identifier: Apache-2.0
//! What opens an endpoint, as the contract of the API says it: one security scheme for each credential that a row of the table takes, and, of each endpoint, the schemes of its own credentials with the permissions that it asks.

use serde_json::{Map, Value, json};

use crate::endpoints::{Credential, Endpoint, SIGN_IN_COOKIE, SIGN_IN_COOKIE_HERE, declared};

/// Returns each scheme under its name: one for each credential that opens an endpoint of the table, in the order in which the table first says it, so that none is published that no endpoint takes.
pub(super) fn schemes() -> Map<String, Value> {
    declared()
        .flat_map(|endpoint| endpoint.opened_by)
        .map(|credential| (named(*credential).to_owned(), scheme(*credential)))
        .collect()
}

/// Returns what opens `endpoint`: a choice for each credential that its row takes, by its scheme, with the permissions that the endpoint asks, in the order in which they are asked; and no choice where no credential opens it.
pub(super) fn security(endpoint: &Endpoint) -> Value {
    let asked = endpoint.asks.permissions();
    let choices = endpoint.opened_by.iter();
    choices
        .map(|credential| json!({ (named(*credential)): asked }))
        .collect()
}

/// Returns the name of the scheme of `credential`.
const fn named(credential: Credential) -> &'static str {
    match credential {
        Credential::Laptop => "laptop",
        Credential::Automation => "automation",
        Credential::SignIn => "sign-in",
        Credential::Pool => "pool",
        Credential::Attempt => "attempt",
    }
}

/// Returns the scheme of `credential`: how a request shows it, and whose it is.
fn scheme(credential: Credential) -> Value {
    let says = match credential {
        Credential::Laptop => {
            "The token of a person's laptop, which acts as that person. It holds no permission that `permissions.json` says is `personal`, and none that it says is of the `configuration`, but for the making of the organisation's first pool."
        }
        Credential::Automation => {
            "The token of an automation, a program of the organisation's own, such as its CI, which acts as itself, and for no person."
        }
        Credential::Pool => {
            "The token of the pool that the endpoint's path names, which the pool's runner shows; or, of a pool that is kept with an issuer, a token that this one signs for the runner. It holds no permission."
        }
        Credential::Attempt => {
            "The token of an attempt of the turn that the endpoint's path names, which the attempt's claim handed, and which the turn host that runs the attempt shows. It holds no permission: a command that the attempt's turn sends is judged by what the same command to a card asks, which the kind of the turn declares or does not."
        }
        Credential::SignIn => {
            return json!({
                "type": "apiKey",
                "in": "cookie",
                "name": SIGN_IN_COOKIE,
                "description": format!("The sign-in of a person's browser, where people sign in to the program from one. It is a cookie that the program's own pages send: no script reads it, and a request that shows it is refused unless the browser says that it comes from one of those pages. A request that shows a token beside it is refused too. Under `serve` its name is `{SIGN_IN_COOKIE}`; and under `up`, which its own machine alone reaches, `{SIGN_IN_COOKIE_HERE}` and the number of the port at which `up` listens."),
            });
        }
    };
    json!({ "type": "http", "scheme": "bearer", "description": says })
}
