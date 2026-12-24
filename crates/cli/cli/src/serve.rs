// SPDX-License-Identifier: Apache-2.0
//! `serve`: the API served on a database, under a policy, until a signal stops it.
//!
//! This crate reads the command's words and the policy's folder, and refuses what they get wrong before anything connects, an argument that holds a password among them. It knows no server and no database: the [`Database`] that it is handed reads the database's address, the one reader that decides what an address is, and the [`Serve`] serves.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::PathBuf;

use serde_json::{Map, Value};
use wire::policy::People;
use wire::{Code, Envelope, NextAction, Refusal, Saying, Served};

use crate::commands::{DESCRIBE, POLICY_CHECK, SERVE};
use crate::database::{self, Database, database};
use crate::policy::{self, Judgements, MEND};
use crate::refused::Refused;
use crate::shell::quoted;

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

/// How the program serves, which the host fills and hands to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on and the number of the policy that it took. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out: once it serves, that it listens, and where. Where a line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why.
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

/// The words of `serve` after its own: its policy's folder, and the database, the address to listen on and the first token's file where they are given.
pub(crate) struct Words<'a> {
    /// The folder of `--policy`.
    policy: &'a str,
    /// The address of `--database`, where it is given.
    database: Option<&'a str>,
    /// The address of `--listen`, where it is given.
    listen: Option<&'a str>,
    /// The file of `--first-token`, where it is given.
    first_token: Option<&'a str>,
}

/// Returns the words of `serve` that `words`, those after its own, give: `--policy` and its folder, and `--database`, `--listen` and `--first-token` where they are given, each once and with its value, in any order, each value of UTF-8 text; none where they give anything else.
pub(crate) fn words(words: &[OsString]) -> Option<Words<'_>> {
    let given = crate::words::read(&SERVE.form, words)?.named;
    Some(Words {
        policy: given.get("--policy").copied()?,
        database: given.get("--database").copied(),
        listen: given.get("--listen").copied(),
        first_token: given.get("--first-token").copied(),
    })
}

/// Answers `serve` with `words` after its own: once a signal stops it, the address that it listened on and the number of the policy that it took; or the refusal that says why it did not serve. Each line that the server says before, it hands to `saying`. A line whose words, address or folder are wrong is refused before anything connects.
pub(crate) fn answer(
    named: &dyn Database,
    serve: &dyn Serve,
    judgements: &dyn Judgements,
    words: &[OsString],
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Served> {
    let command = format!("firstorder {}", SERVE.words);
    let describe = vec![NextAction::literal(
        &format!("firstorder {}", DESCRIBE.words),
        DESCRIBE.says,
    )];
    let Some(given) = self::words(words) else {
        return Envelope::refused(
            &command,
            Refusal::new(
                Code::Usage,
                "`serve` takes `--policy` and its folder, and `--database`, `--listen` and `--first-token` each at most once with its value, and this line gives it something else.",
            ),
            "Give `serve` `--policy <folder>`, and `--database <address>`, `--listen <host>:<port>` or `--first-token <file>` where they are wanted.",
            describe,
        );
    };
    let mut args = Map::from_iter([
        ("policy".to_owned(), Value::from(given.policy)),
        (
            "listen".to_owned(),
            Value::from(given.listen.unwrap_or(LISTEN)),
        ),
    ]);
    if let Some(file) = given.first_token {
        args.insert("first_token".to_owned(), Value::from(file));
    }
    let read = listen(given.listen).and_then(|listen| {
        let database = database(given.database, named)?;
        Ok((listen, database))
    });
    let (listen, database) = match read {
        Ok(read) => read,
        Err(refused) => {
            return Envelope::refused(&command, refused.refusal, &refused.fix, describe)
                .with_args(args);
        }
    };
    let (policy, read) = match policy::held(judgements, given.policy) {
        Ok(held) => held,
        Err(refused) => {
            let check = format!("firstorder {} {}", POLICY_CHECK.words, quoted(given.policy));
            let next = vec![NextAction::literal(&check, POLICY_CHECK.says)];
            return Envelope::refused(&command, *refused, MEND, next).with_args(args);
        }
    };
    let serving = Serving {
        database,
        policy,
        people: read.people,
        listen,
        first_token: given.first_token.map(PathBuf::from),
    };
    match serve.serve(serving, saying) {
        Ok(served) => Envelope::answered(&command, served, Vec::new()).with_args(args),
        Err(refused) => {
            let next = if refused.refusal.retryable() {
                [vec![again(&given)], describe].concat()
            } else {
                describe
            };
            Envelope::refused(&command, refused.refusal, &refused.fix, next).with_args(args)
        }
    }
}

/// Returns `serve` as `given` ran it, `--first-token` among it, to be run again, its database as [`database::again`] gives it.
fn again(given: &Words<'_>) -> NextAction {
    let mut line = format!(
        "firstorder {} --policy {}",
        SERVE.words,
        quoted(given.policy)
    );
    if let Some(listen) = given.listen {
        line = format!("{line} --listen {}", quoted(listen));
    }
    if let Some(file) = given.first_token {
        line = format!("{line} --first-token {}", quoted(file));
    }
    database::again(&line, SERVE.says, given.database)
}

/// Returns the address to listen on that `--listen` gives, or [`LISTEN`] where it gives none.
fn listen(given: Option<&str>) -> Result<SocketAddr, Box<Refused>> {
    given.unwrap_or(LISTEN).parse().map_err(|_| {
        Refused::usage(
            "`--listen` takes an address of a host and a port, as `127.0.0.1:7171`, and this one is none.",
            "Give `--listen` an address and a port of this machine, or leave it out to listen on `127.0.0.1:7171`.",
        )
    })
}
