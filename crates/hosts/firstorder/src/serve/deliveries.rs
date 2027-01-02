// SPDX-License-Identifier: Apache-2.0
//! What the endpoint of the forge's deliveries runs on in the program that serves it: the secret that the app at GitHub signs them with, read from the file that `--delivery-secret` names; the routes, which say whose an installation (of the forge's app) is; and the inbox of the organisation that a route gives. It is the one place that says that the app is GitHub's. The forge's own client is none of it: what takes a delivery in asks the forge nothing, and holds no credential there.
//!
//! A refusal of the secret's file says nothing of what the file holds.

use std::path::Path;

use access_infrastructure::PostgresRoutes;
use board_infrastructure::PostgresStore;
use cli::{Part, Refused};
use landing_application::{App, Receiving, ReceivingParts};
use landing_infrastructure::deliveries::Secret;
use wire::access::OrganisationId;

use crate::machine::secret::AppSecret;

/// The secret, as a refusal of its file says it.
const SECRET: AppSecret = AppSecret {
    flag: Part::DELIVERY_SECRET,
    name: "secret",
    whole: "the secret that the forge's app signs its deliveries with",
    none: "it is empty or white space alone, holds a NUL character, or is no text of UTF-8",
};

/// Returns what takes the deliveries in of the app at GitHub whose secret is `secret`, by `routes` and into the inbox of the board's store that `board` makes of an organisation; and nothing where the line named no secret, or, for `up`, takes none: that the program then takes no app's deliveries is said on a log line at `info`. It asks the database nothing.
pub(super) fn receiving(
    secret: Option<Secret>,
    routes: PostgresRoutes,
    board: impl Fn(&OrganisationId) -> PostgresStore + Send + Sync + 'static,
) -> Option<impl Receiving + 'static> {
    let Some(secret) = secret else {
        tracing::info!(event = "serve.delivery_secret", outcome = "none");
        return None;
    };
    Some(ReceivingParts {
        app: App::GitHub,
        deliveries: secret,
        routes,
        inbox: board,
    })
}

/// Reads the secret from its file, `path`, as [`AppSecret::read`] does.
///
/// # Errors
///
/// What [`AppSecret::read`] says, where what the file holds is none that [`Secret::new`] takes too.
pub(super) fn secret(path: &Path) -> Result<Secret, Box<Refused>> {
    SECRET.read(path, |text| Secret::new(text.to_owned()).ok())
}

#[cfg(test)]
mod tests;
