// SPDX-License-Identifier: Apache-2.0
//! What the endpoint of the forge's deliveries runs on in the program that serves it: the secret that the app at GitHub signs them with, read from the file that `--delivery-secret` names; the routes, which say whose an installation (of the forge's app) is; and the inbox of the organisation that a route gives. It is the one place that says that the app is GitHub's. The forge's own client is none of it: what takes a delivery in asks the forge nothing, and holds no credential there.
//!
//! A refusal of the secret's file says nothing of what the file holds.

use std::path::Path;

use access_infrastructure::PostgresRoutes;
use board_infrastructure::PostgresStore;
use cli::Refused;
use client::quoted;
use landing_application::{App, Receiving, ReceivingParts};
use landing_infrastructure::deliveries::Secret;
use pg::Database;
use wire::access::OrganisationId;

use crate::machine::private::{Others, Unfit, Unread, refused, unread};

/// The flag that names the file of the secret, as a refusal of that file says it.
const FLAG: &str = "--delivery-secret";

/// Returns what takes the deliveries in of the app at GitHub whose secret is `secret`, on the routes and the inboxes of `database`; and nothing where the line named no secret, or, for `up`, takes none: that the program then takes no app's deliveries is said on a log line at `info`. It asks the database nothing.
pub(super) fn receiving(
    secret: Option<Secret>,
    database: &Database,
) -> Option<impl Receiving + 'static> {
    let Some(secret) = secret else {
        tracing::info!(event = "serve.delivery_secret", outcome = "none");
        return None;
    };
    let kept = database.clone();
    let inbox = move |organisation: &OrganisationId| {
        PostgresStore::new(access_infrastructure::bound(kept.clone(), organisation))
    };
    Some(ReceivingParts {
        app: App::GitHub,
        deliveries: secret,
        routes: PostgresRoutes::new(database.clone()),
        inbox,
    })
}

/// Reads the secret from its file, `path`: what it holds, but for the end of its last line, which an editor or a shell writes and nobody sees.
///
/// # Errors
///
/// `usage` where the file is not read, as [`Others::read`] says of one that holds a secret, or where what it holds is none that [`Secret::new`] takes.
pub(super) fn secret(path: &Path) -> Result<Secret, Box<Refused>> {
    let held = Others::Nothing.read(path).map_err(|why| match why {
        Unread::Closed(error) => unread(FLAG, "the secret", &error),
        Unread::Unfit(why) => barred(path, why),
    })?;
    String::from_utf8(held)
        .ok()
        .and_then(|text| Secret::new(line(&text).to_owned()).ok())
        .ok_or_else(|| secretless(path))
}

/// Returns `text` without the end of its last line, where it has one: one line feed, with the carriage return before it where there is one, and no more.
fn line(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text)
}

/// Refuses the file `path`, which was opened and is not read for `why`. Followed as it is written, no fix leads to the same refusal again.
fn barred(path: &Path, why: Unfit) -> Box<Refused> {
    let shown = quoted(&path.display().to_string());
    let another = "then, where others may have read it, give the app another secret, and write that one to the file.";
    let fix = match why {
        Unfit::NoFile => format!("Give `{FLAG}` the path of the secret's own file."),
        Unfit::Anothers => "The user who runs this program has to own the file, or root, since whoever owns it has its secret. Give the app another secret, and write that one to a new file as the user who runs this program; or, where the file is mounted, have it mounted as root's.".to_owned(),
        Unfit::Shared => {
            format!("Let its owner alone read it, as `chmod 600 {shown}`; {another}")
        }
        Unfit::SharedByRoot => format!(
            "As root, let one group alone read it, as `chmod 440 {shown}`, with the user who runs this program in that group, or have it mounted so; {another}"
        ),
    };
    refused(FLAG, path, Others::Nothing.says(why), &fix)
}

/// Refuses the file `path`, which was read and holds no secret that the app could sign with.
fn secretless(path: &Path) -> Box<Refused> {
    refused(
        FLAG,
        path,
        "holds no secret: it is empty or white space alone, holds a NUL character, or is no text of UTF-8",
        "Write to the file the secret that the forge's app signs its deliveries with, and nothing else: it is taken as it stands there, but for one end of a line after it.",
    )
}

#[cfg(test)]
mod tests;
