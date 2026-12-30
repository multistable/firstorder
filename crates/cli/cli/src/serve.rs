// SPDX-License-Identifier: Apache-2.0
//! `serve`: one of the program's two parts, the front, which serves the API, or the engine, run on a database until a signal stops it. A line names one address, which logs in as one database role, and each part runs as its own, so a line names one part; `up` runs both.
//!
//! This crate reads which part to run, the address to listen on, the files of each part's keys and the database's address, from what the command's form read, and refuses what they get wrong before anything connects, an argument that holds a password among them. It opens no key's file and says no name of one back, and knows no server and no database: the [`Addresses`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::net::SocketAddr;
use std::path::PathBuf;

use serde_json::Value;
use wire::{Envelope, Saying, Served};

use crate::answers::misread;
use crate::commands::SERVE;
use crate::database::{Addresses, database};
use crate::refused::Refused;
use crate::words::{Choice, Flag, Given, Written};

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

/// The one part that `serve` runs, as `--part` gives it.
const PARTS: Choice = Choice {
    valid: || [FRONT, ENGINE].map(str::to_owned).to_vec(),
};

/// The flag that names the part, which every line of `serve` gives: both parts on one machine are `up`'s.
pub(crate) const PART: Flag =
    Flag::one_of("--part", PARTS).required_or("run `up`, which runs both parts on one machine");

/// The flag that names the file of the key that the front signs its tokens with, which every line that runs the front gives. Its value is never said back, since it may be the key's own text, given in its file's place.
pub(crate) const SIGNING_KEY: Flag = Flag::valued("--signing-key")
    .withheld()
    .not_with("--part", ENGINE);

/// The flag that names the file of the public half of one more key, whose signatures the front takes and which signs nothing. Its value is never said back either, since the private half may be given to it.
pub(crate) const CHECKING_KEY: Flag = Flag::valued("--checking-key")
    .withheld()
    .not_with("--part", ENGINE);

/// The flag that names the file of the key that the engine signs its work orders with, which every line that runs the engine gives: a key of its own, and never the front's, so that whoever holds the front cannot write an order that a runner (of a pool) takes for the engine's. Its value is never said back, as the front's key's is not.
pub(crate) const ORDER_SIGNING_KEY: Flag = Flag::valued("--order-signing-key")
    .withheld()
    .not_with("--part", FRONT);

/// Writes the command that makes a private key in the new file `$file`: the one text of [`MAKES_SIGNING_KEY`] and [`MAKES_ORDER_SIGNING_KEY`], which each name a file of their own.
macro_rules! makes {
    ($file:literal) => {
        concat!(
            "(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > ",
            $file,
            ")"
        )
    };
}

/// The command that makes a key for the front to sign with, whole, as each fix that asks for a key gives it: it writes the key to a new file that its maker alone may read, and prints nothing of it. The shell opens that file, and where one of its name stands already it refuses and runs nothing, so that no key is lost; what it sets for that is set in a shell of its own, and not in its reader's. It asks for the curve by its name, since the `openssl` of macOS writes the curve's numbers where it is not asked, and a key written so is not read.
pub const MAKES_SIGNING_KEY: &str = makes!("signing-key.pem");

/// The command that makes a key for the engine to sign work orders with, as [`MAKES_SIGNING_KEY`] makes the front's, in a file of another name, so that one folder holds the two and neither is given for the other.
pub const MAKES_ORDER_SIGNING_KEY: &str = makes!("order-signing-key.pem");

/// Which of the program's two parts `serve` runs, each with what it alone needs: only a part that listens holds an address, and each signs by a key of its own. It is never printed, since what names the file of a key may be the key's own text.
#[derive(Clone)]
pub enum Part {
    /// The front, which answers requests.
    Front {
        /// The address to listen on.
        listen: SocketAddr,
        /// The file of the private key that it signs its tokens with, which is not opened here.
        signing_key: PathBuf,
        /// The file of the public half of one more key, whose signatures it takes, where the line names one.
        checking_key: Option<PathBuf>,
    },
    /// The engine, which listens nowhere.
    Engine {
        /// The file of the private key that it signs its work orders with, which is not opened here.
        order_signing_key: PathBuf,
    },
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

/// Answers `serve` with what its form read of the words after its own: once a signal stops it, the address that it listened on, or none of the engine; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that the server says before, it hands to `saying`. A line whose address is wrong, or that names no key for its part to sign with, is refused before anything connects. It prints the address to listen on where the line gives none too, since that is where it listens, and none of the engine.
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
    let mut args = SERVE.args(given);
    let part = match given.value(PART.name) {
        None => return misread(&SERVE, &PART.left_out()),
        Some(FRONT) => {
            args.insert("listen".to_owned(), Value::from(listening));
            let Some(signing) = given.value(SIGNING_KEY.name) else {
                return keyless(FRONT, &SIGNING_KEY, MAKES_SIGNING_KEY)
                    .envelope(&SERVE, args, None);
            };
            Part::Front {
                listen,
                signing_key: signing.into(),
                checking_key: given.value(CHECKING_KEY.name).map(PathBuf::from),
            }
        }
        Some(ENGINE) => {
            let Some(signing) = given.value(ORDER_SIGNING_KEY.name) else {
                let refused = keyless(ENGINE, &ORDER_SIGNING_KEY, MAKES_ORDER_SIGNING_KEY);
                return refused.envelope(&SERVE, args, None);
            };
            Part::Engine {
                order_signing_key: signing.into(),
            }
        }
        Some(_) => return misread(&SERVE, &PARTS.unread(PART.name)),
    };
    let database = match database(given.value("--database"), named) {
        Ok(database) => database,
        Err(refused) => return refused.envelope(&SERVE, args, None),
    };
    match serve.serve(Serving { database, part }, saying) {
        Ok(served) => Envelope::answered(&SERVE.line(), served, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&SERVE, args, Some(SERVE.again(given))),
    }
}

/// Refuses a line that runs the part `part` and gives no `flag`, which names the key that it signs with, and which `makes` makes. No part draws a key of its own: what one front signed, no other would take, nor would the same one once it started again; and a runner (of a pool) checks an engine's work orders by a key that it was given before.
fn keyless(part: &str, flag: &Flag, makes: &str) -> Box<Refused> {
    let flag = flag.name;
    let fix = format!(
        "Give `serve` `{flag}` and the file of a private key of P-256 in PEM, as `{makes}` makes one, or run `up`, which draws one and runs both parts on one machine."
    );
    let message = format!(
        "This line gives `serve` `--part {part}` and no `{flag}`, which the {part} always takes."
    );
    Refused::usage(&message, &fix).told([("argument", Value::from(flag))])
}
