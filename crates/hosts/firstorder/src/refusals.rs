// SPDX-License-Identifier: Apache-2.0
//! The refusals of the commands that open the database: why it could not be opened, why its stores did not do what they were asked, and the refusals `away`, `usage` and `bug`, each with what a caller does about it.

use board_application::Failure;
use cli::Unserved;
use pg::Address;
use serde_json::{Map, Value};
use wire::{Code, Refusal};

/// The refusal `usage` of a database's address that the program's reader does not read, as `unread` says why: the address that the command was given is what is wrong.
pub(crate) fn unaddressed(unread: pg::Unread) -> Box<Unserved> {
    usage(
        &format!("The database's address does not read. {unread}"),
        &format!(
            "Name the database in `{}` as `postgresql://<user>:<password>@<host>:<port>/<database>`.",
            cli::DATABASE_VARIABLE
        ),
    )
}

/// Reads why the database at `address` could not be opened for `command`: not reached, `away`; refused by the server with a code, as for a password that fails or a database that it does not hold, `usage`, since the address is what is wrong; a failure of the driver's, for which Postgres gave no code, as where the server asks for a way to sign in that the driver lacks, `usage` too, beside the server's own refusals, saying only what is known; anything else, a `bug`.
pub(crate) fn unopened(failure: &pg::Failure, address: &Address, command: &str) -> Box<Unserved> {
    let database = ("database", address.to_string());
    let unopened = match failure {
        pg::Failure::Busy | pg::Failure::Lost => away(address, command),
        pg::Failure::Reported {
            code: None,
            words: _,
        } => usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that the database asks its clients for a password, plain or SCRAM, which is the way to sign in that this program speaks. If it does, report the refusal, with the line that ran it.",
        ),
        pg::Failure::Reported {
            code: Some(code),
            words: _,
        } => {
            let refused = usage(
                &format!("The database at `{address}` refused the connection. {failure}"),
                &format!(
                    "Name a database that its server lets this user into, in `{}`, and give the password there or in `PGPASSWORD`.",
                    cli::DATABASE_VARIABLE
                ),
            );
            return told(*refused, [database, ("postgres_code", code.clone())]);
        }
        pg::Failure::Unique { constraint: _ } | pg::Failure::OutOfOrder => bug(&format!(
            "The database at `{address}` was not opened: {failure}"
        )),
    };
    told(*unopened, [database])
}

/// Reads why the board's store did not do for `command` what `doing` names, as its migrations, the policy's keeping or the first token's: a lock or a connection not given in time, `busy`, since another program holds the lock and a new start may pass; the connection lost, `away`; anything else, a `bug`, with what the store says of it: a history that does not fit the migrations, a policy kept that does not read, or another program that kept a policy first twice over.
pub(crate) fn unstored(
    failure: Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Unserved> {
    let unstored = match failure {
        Failure::Busy => Box::new(Unserved {
            refusal: Refusal::new(
                Code::Busy,
                &format!(
                    "{doing} on the database at `{address}` waited past their bound for a lock, which another program holds, or for a connection."
                ),
            ),
            fix: format!("Run `{command}` again once the other program lets the lock go."),
        }),
        Failure::Lost => away(address, command),
        Failure::Raced => bug(&format!(
            "{doing} on the database at `{address}` lost to another program's twice."
        )),
        Failure::Misused(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        Failure::Corrupt(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
    };
    told(*unstored, [("database", address.to_string())])
}

/// Returns `unserved` with `facts` as its refusal's details, each under its key, so that a caller reads them there and not out of its message: the database, by its host and its name alone; Postgres's code; the address to listen on.
pub(crate) fn told<const N: usize>(
    unserved: Unserved,
    facts: [(&str, String); N],
) -> Box<Unserved> {
    let Unserved { refusal, fix } = unserved;
    let details: Map<String, Value> = facts
        .into_iter()
        .map(|(key, value)| (key.to_owned(), Value::from(value)))
        .collect();
    Box::new(Unserved {
        refusal: refusal.with_details(details),
        fix,
    })
}

/// Reads why access's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
pub(crate) fn unkept(
    failure: access_application::Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Unserved> {
    let read = match failure {
        access_application::Failure::Busy => Failure::Busy,
        access_application::Failure::Lost => Failure::Lost,
        access_application::Failure::Misused(sentence) => Failure::Misused(sentence),
        access_application::Failure::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, doing, command)
}

/// Reads why the flow's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
pub(crate) fn unflowed(
    failure: flow_ports::Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Unserved> {
    let read = match failure {
        flow_ports::Failure::Busy => Failure::Busy,
        flow_ports::Failure::Lost => Failure::Lost,
        flow_ports::Failure::Superseded => {
            Failure::Misused("A unit of the flow was fenced for a lease that another claimed.")
        }
        flow_ports::Failure::Misused(sentence) => Failure::Misused(sentence),
        flow_ports::Failure::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, doing, command)
}

/// The refusal `away`, of the database at `address`, which it names by its host and its name alone, whose fix says to run `command` again.
pub(crate) fn away(address: &Address, command: &str) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(
            Code::Away,
            &format!("The database at `{address}` cannot be reached."),
        ),
        fix: format!(
            "Start the database, or name one that this machine reaches, and run `{command}` again."
        ),
    })
}

/// The refusal `usage`, with its `message` and its `fix`.
pub(crate) fn usage(message: &str, fix: &str) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(Code::Usage, message),
        fix: fix.to_owned(),
    })
}

/// The refusal `bug`, with its `message`.
pub(crate) fn bug(message: &str) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(Code::Bug, message),
        fix: "Report the refusal, with the line that ran it.".to_owned(),
    })
}
