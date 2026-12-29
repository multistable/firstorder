// SPDX-License-Identifier: Apache-2.0
//! `serve`: the API served on a database, and the engine run beside, or one of these two parts alone, until a signal stops it.
//!
//! This crate reads which parts to run, the address to listen on and the database's address, from what the command's form read, and refuses what they get wrong before anything connects, an argument that holds a password among them. It knows no server and no database: the [`Addresses`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::net::SocketAddr;

use serde_json::Value;
use wire::{Envelope, Saying, Served};

use crate::answers::misread;
use crate::commands::SERVE;
use crate::database::{Addresses, database};
use crate::refused::Refused;
use crate::words::{Choice, Given, Unread, Written};

/// Where `serve` listens where `--listen` does not say: the loopback address, so that no other machine reaches it.
pub(crate) const LISTEN: &str = "127.0.0.1:7171";

/// An address to listen on, as a word of a line. A value that does not read as one is never said back, since it may be a database's address with its password, given to the wrong flag.
pub(crate) const ADDRESS: Written = Written {
    how: "<IP address>:<port>",
    reads: |word| word.parse::<SocketAddr>().is_ok(),
    found: None,
};

/// The front, as `--part` names it.
const FRONT: &str = "front";

/// The engine as a part, as `--part` names it.
pub(crate) const ENGINE: &str = "engine";

/// The one part that `serve` runs, as `--part` gives it: with none, it runs both.
pub(crate) const PART: Choice = Choice {
    valid: || [FRONT, ENGINE].map(str::to_owned).to_vec(),
};

/// Which of its two parts `serve` runs, each with what it alone needs: only a part that listens holds an address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parts {
    /// The front, and the engine beside it, in one program.
    Both {
        /// The address to listen on.
        listen: SocketAddr,
    },
    /// The front alone, which answers requests.
    Front {
        /// The address to listen on.
        listen: SocketAddr,
    },
    /// The engine alone, which listens nowhere.
    Engine,
}

/// What `serve` is asked to serve, as one value.
pub struct Serving {
    /// The text of the database's address, from `--database` or from `FIRSTORDER_DATABASE`, which the program's reader read as an address, and which no line writes.
    pub database: String,
    /// Which of its parts it runs.
    pub parts: Parts,
}

/// The part that the program hands `serve`, which the host fills: how the program serves. The host hands it to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on, or none where it ran the engine alone. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out. The first, once it can serve, says that it listens, and where, or, of the engine alone, that it beats; where that line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why. After it, each time its engine begins to stand by, a line says so; where that line did not go out, it goes on serving.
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

/// Answers `serve` with what its form read of the words after its own: once a signal stops it, the address that it listened on, or none of an engine that ran alone; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that the server says before, it hands to `saying`. A line whose address is wrong is refused before anything connects. It prints the address to listen on where the line gives none too, since that is where it listens, and none of an engine that runs alone.
pub(crate) fn answer(
    named: &dyn Addresses,
    serve: &dyn Serve,
    given: &Given<'_>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Served> {
    let listening = given.value("--listen").unwrap_or(LISTEN);
    let Ok(listen) = listening.parse() else {
        return misread(&SERVE, &ADDRESS.unread("--listen"));
    };
    let parts = match given.value("--part") {
        None => Parts::Both { listen },
        Some(FRONT) => Parts::Front { listen },
        Some(ENGINE) => Parts::Engine,
        Some(_) => {
            let unread = Unread::NotOneOf {
                what: "--part",
                valid: (PART.valid)(),
            };
            return misread(&SERVE, &unread);
        }
    };
    let mut args = SERVE.args(given);
    match parts {
        Parts::Both { listen: _ } | Parts::Front { listen: _ } => {
            args.insert("listen".to_owned(), Value::from(listening));
        }
        Parts::Engine => {}
    }
    let database = match database(given.value("--database"), named) {
        Ok(database) => database,
        Err(refused) => return refused.envelope(&SERVE, args, None),
    };
    match serve.serve(Serving { database, parts }, saying) {
        Ok(served) => Envelope::answered(&SERVE.line(), served, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&SERVE, args, Some(SERVE.again(given))),
    }
}
