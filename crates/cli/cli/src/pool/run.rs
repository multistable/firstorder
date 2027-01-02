// SPDX-License-Identifier: Apache-2.0
//! `pool run`: the runner of one pool, run in the cluster that the process is in, until a signal stops it or another runner takes its place.
//!
//! This crate reads whose pool it is, the sessions' namespace, and the files of the pool's token, of the key that work orders are checked with and of the sessions' values, and refuses what a line gets wrong of them. It opens none of those files, and knows no server and no cluster: the [`RunPool`] that it is handed reads them, judges them and runs.

use std::path::PathBuf;

use serde_json::Value;
use wire::access::OrganisationId;
use wire::object::Id;
use wire::{Effect, Envelope, Level, PoolRan, Saying};

use crate::answers::{Answer, misread};
use crate::commands::Command;
use crate::org::operate::ID;
use crate::refused::Refused;
use crate::serving::smoke::POOL;
use crate::words::{Flag, Form, Given, Places, Unread, Written};

/// The runner of one pool, run in the cluster that the process is in. It is published so that the host, which refuses on its behalf, can name it by its words.
pub const POOL_RUN: Command = Command {
    words: "pool run",
    says: "Run the runner of a pool in the cluster that this process is in, until a signal stops it: register it as the pool's active one with the server that `FIRSTORDER_URL` names, by the pool's own token, and then, call after call, take each attempt of a turn that the server offers the pool, start it as a Job in the namespace that `--namespace` names, tell the server what became of it, and remove what the server says to remove. Each Job is made of the values in the file that `--sessions` names; of what the server says it takes the attempt, its kind of session and its minutes alone, from the order that was signed. No attempt is started whose work order the key does not hold whose public half is in the file that `--order-key` names. The pool's token is read again from the file that `--pool-token` names before each call, so that one written over the other takes its place; neither `FIRSTORDER_TOKEN` nor the credentials file is read. It runs inside a cluster alone, as the service account of its pod, which is to make, list and remove Jobs in that namespace, as the chart `firstorder-pool` has it. It says on a line of its own, once the server took it, that it registered, and by which id, and what goes wrong after that as log lines, and it goes on, five seconds after a round that failed. A pool has one active runner: one that registers for the same pool takes this one's place, which then ends, refused `replaced`. Once a signal asks it to stop, it finishes the round that it is in, in which it may still make that round's one call for attempts and start what it is handed, takes no more after that, and tells the server that it retires, which may take some minutes; what its pool runs goes on, for the next runner to find.",
    effect: Effect::Writes,
    reversible: false,
    external: true,
    level: Level::Three,
    examples: &[
        "pool run --organisation example --pool default --namespace firstorder-sessions --pool-token pool-token --order-key order-key.pem --sessions sessions.json",
    ],
    given: "and `--organisation` with the organisation's id, `--pool` with the pool's, `--namespace` with the namespace of the cluster that its sessions run in, `--pool-token` with the file of the pool's token, `--order-key` with that of the public half of the key that its work orders are signed with, and `--sessions` with that of the values of its sessions",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::written(ORGANISATION, ID).required(),
            Flag::written(OF_POOL, POOL).required(),
            Flag::written(NAMESPACE, A_NAMESPACE).required(),
            Flag::valued(POOL_TOKEN).withheld(),
            Flag::valued(IDENTITY_TOKEN).withheld(),
            Flag::valued(ORDER_KEY).withheld().required(),
            Flag::valued(SESSIONS).required(),
        ],
        either: None,
    },
    run: |program, given, _, say| Answer::of(&answer(program.pool, given, say)),
};

/// The flag that names the organisation whose pool it is.
const ORGANISATION: &str = "--organisation";

/// The flag that names the pool.
const OF_POOL: &str = "--pool";

/// The flag that names the sessions' namespace.
const NAMESPACE: &str = "--namespace";

/// The flag that names the file of the pool's token. Its value is never said back, since it may be the token itself, given in its file's place.
const POOL_TOKEN: &str = "--pool-token";

/// The flag that names the file of a token that the cluster issues to the runner's service account, which the chart passes where its values say so. The form takes it so that the refusal says what to do, and the command takes none yet.
const IDENTITY_TOKEN: &str = "--identity-token";

/// The flag that names the file of the public half of the key that the engine signs work orders with. Its value is never said back, since a private half may be given to it.
const ORDER_KEY: &str = "--order-key";

/// The flag that names the file of the sessions' values, which hold no secret.
const SESSIONS: &str = "--sessions";

/// The name of a namespace, as a cluster writes one.
const A_NAMESPACE: Written = Written {
    how: "[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?",
    reads: is_namespace,
    found: None,
};

/// Returns whether `word` is written as a cluster writes the name of a namespace.
fn is_namespace(word: &str) -> bool {
    let inner = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    let hyphen_ends = word.starts_with('-') || word.ends_with('-');
    (1..=63).contains(&word.len()) && word.bytes().all(inner) && !hyphen_ends
}

/// What `pool run` is asked to run, as one value: whose pool, where its sessions run, and the files that say the rest, none of which is opened here.
pub struct Running {
    /// The organisation whose pool it is.
    pub organisation: OrganisationId,
    /// The pool, by its id.
    pub pool: Id,
    /// The namespace of the cluster that each attempt is started in.
    pub namespace: String,
    /// The file of the pool's token.
    pub pool_token: PathBuf,
    /// The file of the public half of the key that work orders are signed with.
    pub order_key: PathBuf,
    /// The file of the sessions' values.
    pub sessions: PathBuf,
}

/// The part that the program hands `pool run`, which the host fills: how a pool's runner is made of a line, and run.
pub trait RunPool {
    /// Runs the runner that `running` says until a signal stops it, and answers how it ended. It hands `saying` the one line that it says, that it registered, once the server took it; where that line did not go out, it retires at once, and ends with a refusal that nobody reads.
    ///
    /// # Errors
    ///
    /// Why it did not start, or why it ended before a signal stopped it, with what to do about it.
    fn run(
        &self,
        running: Running,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<PoolRan, Box<Refused>>;
}

/// Answers `pool run` with what its form read of the words after its own: how the runner ended once a signal stopped it, or why it did not run, or ended before.
fn answer(
    pool: &dyn RunPool,
    given: &Given<'_>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<PoolRan> {
    let args = POOL_RUN.args(given);
    if given.value(IDENTITY_TOKEN).is_some() {
        return no_identity().envelope(&POOL_RUN, args, None);
    }
    let running = match running(given) {
        Ok(running) => running,
        Err(unread) => return misread(&POOL_RUN, &unread),
    };
    match pool.run(running, saying) {
        Ok(ran) => Envelope::answered(&POOL_RUN.line(), ran, Vec::new()).with_args(args),
        Err(refused) => refused.envelope(&POOL_RUN, args, Some(POOL_RUN.again(given))),
    }
}

/// Returns what `given` asks to run.
///
/// # Errors
///
/// A line that gives no `--pool-token`, which the form lets by, since a line with `--identity-token` in its place is refused for that; and one that lacks another flag, or whose id or namespace is not written as one, which the reader of words refused already.
fn running(given: &Given<'_>) -> Result<Running, Unread> {
    let value = |flag| given.value(flag).ok_or(Unread::Missing(flag));
    let organisation = value(ORGANISATION)?.parse();
    let pool = value(OF_POOL)?.parse();
    Ok(Running {
        organisation: organisation.map_err(|_| ID.unread(ORGANISATION))?,
        pool: pool.map_err(|_| POOL.unread(OF_POOL))?,
        namespace: value(NAMESPACE)?.to_owned(),
        pool_token: value(POOL_TOKEN)?.into(),
        order_key: value(ORDER_KEY)?.into(),
        sessions: value(SESSIONS)?.into(),
    })
}

/// Refuses a line that proves the pool by a token that its cluster issues.
fn no_identity() -> Box<Refused> {
    let refused = Refused::usage(
        "This program takes no token that a cluster issues yet.",
        "Give `--pool-token` and the file of the pool's own token in its place: in the values of the chart `firstorder-pool`, set `identity.token` to the Secret that holds it, and `identity.workload` to null.",
    );
    refused.told([("argument", Value::from(IDENTITY_TOKEN))])
}
