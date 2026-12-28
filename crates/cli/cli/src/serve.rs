// SPDX-License-Identifier: Apache-2.0
//! `serve`: the API served on a database, under a policy, until a signal stops it.
//!
//! This crate reads the database's address and the policy's folder, from what the command's form read, and refuses what they get wrong before anything connects, an argument that holds a password among them. It knows no server and no database: the [`Addresses`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;

use serde_json::Value;
use wire::policy::People;
use wire::{Envelope, Saying, Served};

use crate::answers::misread;
use crate::commands::SERVE;
use crate::database::{Addresses, database};
use crate::policy::{self, Judgements};
use crate::refused::Refused;
use crate::words::{Given, Unread};

/// Where `serve` listens where `--listen` does not say: the loopback address, so that no other machine reaches it.
pub(crate) const LISTEN: &str = "127.0.0.1:7171";

/// What `serve` is asked to serve, as one value.
pub struct Serving {
    /// The text of the database's address, from `--database` or from `FIRSTORDER_DATABASE`, which the program's reader read as an address, and which no line writes.
    pub database: String,
    /// The policy to serve under: the text of each of its files, under the file's name, as `policy check` passes them.
    pub policy: BTreeMap<String, String>,
    /// The people of that policy, as it was read and judged before anything connects: whom the first token is for.
    pub people: People,
    /// The address to listen on.
    pub listen: SocketAddr,
    /// The new file that the first token goes to, from `--first-token`, where it is given: the server writes the token there, readable by the user that it belongs to alone, where no owner of the policy holds a live one.
    pub first_token: Option<PathBuf>,
}

/// The part that the program hands `serve`, which the host fills: how the program serves. The host hands it to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on and the number of the policy that it took. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out. The first, once it can serve, says that it listens, and where; where that line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why. After it, each time its engine begins to stand by, a line says so; where that line did not go out, it goes on serving.
    ///
    /// # Errors
    ///
    /// Why it did not start, or why it stopped before a signal, with what to do about it.
    fn serve(
        &self,
        serving: Serving,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>>;
}

/// Answers `serve` with what its form read of the words after its own: once a signal stops it, the address that it listened on and the number of the policy that it took; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that the server says before, it hands to `saying`. A line whose address or folder is wrong is refused before anything connects. It prints the address to listen on where the line gives none too, since that is where it listens.
pub(crate) fn answer(
    named: &dyn Addresses,
    serve: &dyn Serve,
    judgements: &dyn Judgements,
    given: &Given<'_>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Served> {
    let command = SERVE.line();
    let Some(policy) = given.value("--policy") else {
        return misread(&SERVE, &Unread::Missing("--policy"));
    };
    let listening = given.value("--listen").unwrap_or(LISTEN);
    let mut args = SERVE.args(given);
    args.insert("listen".to_owned(), Value::from(listening));
    let read = listen(listening).and_then(|listen| {
        let database = database(given.value("--database"), named)?;
        Ok((listen, database))
    });
    let (listen, database) = match read {
        Ok(read) => read,
        Err(refused) => return refused.envelope(&SERVE, args, None),
    };
    let (policy, read) = match policy::held(judgements, policy) {
        Ok(held) => held,
        Err(refused) => return policy::refused(&command, *refused, policy, args),
    };
    let serving = Serving {
        database,
        policy,
        people: read.people,
        listen,
        first_token: given.value("--first-token").map(PathBuf::from),
    };
    match serve.serve(serving, saying) {
        Ok(served) => Envelope::answered(&command, served, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&SERVE, args, Some(SERVE.again(given))),
    }
}

/// Returns the address to listen on that `listening`, the value of `--listen` or [`LISTEN`], names.
fn listen(listening: &str) -> Result<SocketAddr, Box<Refused>> {
    listening.parse().map_err(|_| {
        Refused::usage(
            &format!("`--listen` takes an address of a host and a port, as `{LISTEN}`, and this one is none."),
            &format!("Give `--listen` an address and a port of this machine, or leave it out to listen on `{LISTEN}`."),
        )
    })
}
