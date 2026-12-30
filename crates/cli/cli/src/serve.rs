// SPDX-License-Identifier: Apache-2.0
//! `serve`: one of the program's two parts, the front, which serves the API, or the engine, run on a database until a signal stops it. A line names one address, which logs in as one database role, and each part runs as its own, so a line names one part; `up` runs both.
//!
//! This crate reads which part to run, the address to listen on, that of the front's metrics and the database's address, from what the command's form read, and refuses what they get wrong before anything connects, an argument that holds a password among them. It knows no server and no database: the [`Addresses`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::net::SocketAddr;

use serde_json::Value;
use wire::{Envelope, Saying, Served};

use crate::answers::misread;
use crate::commands::SERVE;
use crate::database::{Addresses, database};
use crate::refused::Refused;
use crate::words::{Choice, Flag, Given, Written};

/// Where `serve` listens where `--listen` does not say: the loopback address, so that no other machine reaches it.
pub(crate) const LISTEN: &str = "127.0.0.1:7171";

/// An address to listen on, `--listen`'s, as a word of a line. A value that does not read as one is never said back, since it may be a database's address with its password, given to the wrong flag.
pub(crate) const ADDRESS: Written = Written {
    how: "<IP address>:<port>",
    reads: |word| word.parse::<SocketAddr>().is_ok(),
    found: None,
};

/// The address of the front's metrics, `--metrics`'s, as a word of a line: an [`ADDRESS`] whose port is not 0, since the system would choose one in its place, and nothing that the program says would tell which.
pub(crate) const METRICS: Written = Written {
    how: "<IP address>:<port from 1>",
    reads: |word| {
        word.parse::<SocketAddr>()
            .is_ok_and(|address| address.port() != 0)
    },
    found: None,
};

/// The front, as `--part` names it.
const FRONT: &str = "front";

/// The engine as a part, as `--part` names it.
pub(crate) const ENGINE: &str = "engine";

/// The one part that `serve` runs, as `--part` gives it.
const PARTS: Choice = Choice {
    valid: || [FRONT, ENGINE].map(str::to_owned).to_vec(),
};

/// The flag that names the part, which every line of `serve` gives: both parts on one machine are `up`'s.
pub(crate) const PART: Flag =
    Flag::one_of("--part", PARTS).required_or("run `up`, which runs both parts on one machine");

/// Which of the program's two parts `serve` runs, each with what it alone needs: only a part that listens holds an address, or two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The front, which answers requests.
    Front {
        /// The address to listen on.
        listen: SocketAddr,
        /// The address at which its metrics are answered, apart from the API, or none where the line gives none: it has no default, so a front that is not told serves no metrics.
        metrics: Option<SocketAddr>,
    },
    /// The engine, which listens nowhere.
    Engine,
}

/// What `serve` is asked to serve, as one value.
pub struct Serving {
    /// The text of the database's address, from `--database` or from `FIRSTORDER_DATABASE`, which the program's reader read as an address, and which no line writes.
    pub database: String,
    /// Which part it runs.
    pub part: Part,
}

/// The part that the program hands `serve`, which the host fills: how the program serves. The host hands it to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on, or none where it ran the engine. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out. The first, once it can serve, says that it listens, and where, or, of the engine, that it beats; where that line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why. After it, each time its engine begins to stand by, a line says so; where that line did not go out, it goes on serving.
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

/// Answers `serve` with what its form read of the words after its own: once a signal stops it, the address that it listened on, or none of the engine; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that the server says before, it hands to `saying`. A line whose address is wrong, or that gives the front one address for two, as [`apart`] says, is refused before anything connects. It prints the address to listen on where the line gives none too, since that is where it listens, and that of the metrics only where the line gives one; and none of the engine.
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
    let Ok(metrics) = given.value("--metrics").map(str::parse).transpose() else {
        return misread(&SERVE, &METRICS.unread("--metrics"));
    };
    let part = match given.value(PART.name) {
        None => return misread(&SERVE, &PART.left_out()),
        Some(FRONT) => Part::Front { listen, metrics },
        Some(ENGINE) => Part::Engine,
        Some(_) => return misread(&SERVE, &PARTS.unread(PART.name)),
    };
    let mut args = SERVE.args(given);
    let apart = match part {
        Part::Front { listen, metrics } => {
            args.insert("listen".to_owned(), Value::from(listening));
            apart(listen, metrics)
        }
        Part::Engine => Ok(()),
    };
    let database = match apart.and_then(|()| database(given.value("--database"), named)) {
        Ok(database) => database,
        Err(refused) => return refused.envelope(&SERVE, args, None),
    };
    match serve.serve(Serving { database, part }, saying) {
        Ok(served) => Envelope::answered(&SERVE.line(), served, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&SERVE, args, Some(SERVE.again(given))),
    }
}

/// Holds the front's two addresses, `listen`, where it answers requests, and `metrics`, where it answers its metrics if the line gives one, to a port of its own each. Two spellings that the system may take for one, as `0.0.0.0` and `127.0.0.1` at one port, are not judged: where the system refuses the second of them, the front answers that it is held.
///
/// # Errors
///
/// `usage` where the two are one address and port.
fn apart(listen: SocketAddr, metrics: Option<SocketAddr>) -> Result<(), Box<Refused>> {
    if metrics != Some(listen) {
        return Ok(());
    }
    let refused = Refused::usage(
        &format!(
            "The front would answer requests and its metrics at one address, `{listen}`, and each needs a port of its own."
        ),
        &format!(
            "Give `--metrics` another port than that of `--listen`, which is `{LISTEN}` where the line leaves it out."
        ),
    );
    Err(refused.told([("argument", Value::from("--metrics"))]))
}
