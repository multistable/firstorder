// SPDX-License-Identifier: Apache-2.0
//! `serve`: the API served on a database, under a policy, until a signal stops it.
//!
//! This crate reads the command's words and the policy's folder, and refuses what they get wrong before anything connects, an argument that holds a password among them. It knows no server and no database: the [`Serve`] that it is handed reads the database's address, the one reader that decides what an address is, and serves.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::PathBuf;

use serde_json::{Map, Value};
use wire::{Code, Envelope, NextAction, Param, Refusal, Saying, Served};

use crate::commands::{DESCRIBE, POLICY_CHECK, SERVE};
use crate::policy::{self, Judgements, MEND};
use crate::shell::quoted;

/// The variable of the program's environment that names the database to serve on, where `--database` does not.
pub const DATABASE_VARIABLE: &str = "FIRSTORDER_DATABASE";

/// Where `serve` listens where `--listen` does not say: the loopback address, so that no other machine reaches it.
pub(crate) const LISTEN: &str = "127.0.0.1:7171";

/// What `serve` is asked to serve, as one value.
pub struct Serving {
    /// The text of the database's address, from `--database` or from `FIRSTORDER_DATABASE`, which no line writes.
    pub database: String,
    /// The policy to serve under: the text of each of its files, under the file's name, as `policy check` passes them.
    pub policy: BTreeMap<String, String>,
    /// The address to listen on.
    pub listen: SocketAddr,
    /// The new file that the first token goes to, from `--first-token`, where it is given: the server writes the token there, readable by the user that it belongs to alone, where no owner of the policy holds a live one.
    pub first_token: Option<PathBuf>,
}

/// Why `serve` did not start, or stopped serving before a signal: its refusal, and what to do about it.
pub struct Unserved {
    /// The refusal.
    pub refusal: Refusal,
    /// What to do about it, as instructions.
    pub fix: String,
}

/// What the program's reader of a database's address finds in a text, as [`Serve::read`] answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// An address that holds no password.
    Address,
    /// An address that holds a password, as the driver reads one.
    Password,
    /// No address of the forms that the reader takes, which holds nothing of the text.
    Unread {
        /// Why, in the reader's sentence.
        why: String,
        /// What to do about it, where the reader knows better than `serve`'s fix for an address that does not read, as where TLS is asked for.
        fix: Option<String>,
    },
}

/// How the program serves, which the host fills and hands to [`run`](crate::run), as it hands its judgements.
pub trait Serve {
    /// Returns the value of `FIRSTORDER_DATABASE` in the program's environment; none where it is not set.
    fn variable(&self) -> Option<OsString>;

    /// Reads `text` as a database's address, as the program reads the one that it serves on, and answers what it finds.
    fn read(&self, text: &str) -> Reading;

    /// Serves as `serving` says until a signal stops it, and answers the address that it listened on and the number of the policy that it took. Before it answers, it hands each line that it says to `saying`, which writes it on a line of its own and answers whether it went out: once it serves, that it listens, and where. Where a line did not go out, it ends at once, before it serves, with a refusal that nobody reads, since the one that handed it `saying` knows why.
    ///
    /// # Errors
    ///
    /// Why it did not start, or why it stopped before a signal, with what to do about it.
    fn serve(
        &self,
        serving: Serving,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Unserved>>;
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
    let mut given: BTreeMap<&str, &str> = BTreeMap::new();
    for pair in words.chunks(2) {
        let [name, value] = pair else {
            return None;
        };
        let name = name.to_str()?;
        if !["--policy", "--database", "--listen", "--first-token"].contains(&name) {
            return None;
        }
        if given.insert(name, value.to_str()?).is_some() {
            return None;
        }
    }
    Some(Words {
        policy: given.get("--policy").copied()?,
        database: given.get("--database").copied(),
        listen: given.get("--listen").copied(),
        first_token: given.get("--first-token").copied(),
    })
}

/// Answers `serve` with `words` after its own: once a signal stops it, the address that it listened on and the number of the policy that it took; or the refusal that says why it did not serve. Each line that the server says before, it hands to `saying`. A line whose words, address or folder are wrong is refused before anything connects.
pub(crate) fn answer(
    serve: &impl Serve,
    judgements: &impl Judgements,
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
        let database = database(given.database, serve)?;
        Ok((listen, database))
    });
    let (listen, database) = match read {
        Ok(read) => read,
        Err(unserved) => {
            return Envelope::refused(&command, unserved.refusal, &unserved.fix, describe)
                .with_args(args);
        }
    };
    let policy = match policy::held(judgements, given.policy) {
        Ok(policy) => policy,
        Err(refused) => {
            let check = format!("firstorder {} {}", POLICY_CHECK.words, quoted(given.policy));
            let next = vec![NextAction::literal(&check, POLICY_CHECK.says)];
            return Envelope::refused(&command, *refused, MEND, next).with_args(args);
        }
    };
    let serving = Serving {
        database,
        policy,
        listen,
        first_token: given.first_token.map(PathBuf::from),
    };
    match serve.serve(serving, saying) {
        Ok(served) => Envelope::answered(&command, served, Vec::new()).with_args(args),
        Err(unserved) => {
            let next = if unserved.refusal.retryable() {
                [vec![again(&given)], describe].concat()
            } else {
                describe
            };
            Envelope::refused(&command, unserved.refusal, &unserved.fix, next).with_args(args)
        }
    }
}

/// Returns `serve` as `given` ran it, `--first-token` among it, to be run again: the address of `--database`, where it was given, as a placeholder that the caller fills, since no line that the program writes holds it, and it may name a user.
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
    if given.database.is_none() {
        return NextAction::literal(&line, SERVE.says);
    }
    let database = Param {
        value: None,
        default: None,
        choices: None,
        description: Some(
            "The database's address that `--database` was given, which no line of the program holds."
                .to_owned(),
        ),
    };
    NextAction {
        params: Some(BTreeMap::from([("database".to_owned(), database)])),
        ..NextAction::literal(&format!("{line} --database <database>"), SERVE.says)
    }
}

/// Returns the address to listen on that `--listen` gives, or [`LISTEN`] where it gives none.
fn listen(given: Option<&str>) -> Result<SocketAddr, Box<Unserved>> {
    given.unwrap_or(LISTEN).parse().map_err(|_| {
        Box::new(Unserved {
            refusal: Refusal::new(
                Code::Usage,
                "`--listen` takes an address of a host and a port, as `127.0.0.1:7171`, and this one is none.",
            ),
            fix: "Give `--listen` an address and a port of this machine, or leave it out to listen on `127.0.0.1:7171`.".to_owned(),
        })
    })
}

/// Returns the text of the database's address that `--database` gives, else the one that `FIRSTORDER_DATABASE` holds, as `serve` gives it, each once the program's reader, which `serve` asks, reads it as an address; an argument that holds a password is refused too, since every user of the machine sees a program's arguments.
fn database(given: Option<&str>, serve: &impl Serve) -> Result<String, Box<Unserved>> {
    let usage = |message: &str, fix: &str| {
        Box::new(Unserved {
            refusal: Refusal::new(Code::Usage, message),
            fix: fix.to_owned(),
        })
    };
    let named = format!(
        "Name the database in `{DATABASE_VARIABLE}`, as `postgresql://<user>:<password>@<host>:<port>/<database>`, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
    );
    if let Some(given) = given {
        return match serve.read(given) {
            Reading::Address => Ok(given.to_owned()),
            Reading::Password => Err(usage(
                "The address that `--database` gives holds a password, which an argument shows to every user of the machine.",
                &format!(
                    "Name the database in `{DATABASE_VARIABLE}` in its place, or give `--database` its address with no password, which `PGPASSWORD` or a `.pgpass` file then gives."
                ),
            )),
            Reading::Unread { why, fix } => Err(usage(
                &format!("The address that `--database` gives does not read. {why}"),
                fix.as_deref().unwrap_or(
                    "Give `--database` the database's address, as `postgresql://<user>@<host>:<port>/<database>`.",
                ),
            )),
        };
    }
    let Some(variable) = serve.variable().filter(|variable| !variable.is_empty()) else {
        return Err(usage(
            &format!(
                "No database is named: `--database` gives none, and `{DATABASE_VARIABLE}` is not set."
            ),
            &named,
        ));
    };
    let text = variable.into_string().map_err(|_| {
        usage(
            &format!("`{DATABASE_VARIABLE}` is no UTF-8 text, and an address of a database is."),
            &named,
        )
    })?;
    match serve.read(&text) {
        Reading::Address | Reading::Password => Ok(text),
        Reading::Unread { why, fix } => Err(usage(
            &format!("The address that `{DATABASE_VARIABLE}` holds does not read. {why}"),
            fix.as_deref().unwrap_or(&named),
        )),
    }
}
