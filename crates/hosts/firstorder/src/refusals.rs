// SPDX-License-Identifier: Apache-2.0
//! The refusals of the commands that open the database: why it could not be opened, why its stores did not do what they were asked, and the refusal `away`, each with what a caller does about it. Every other refusal is made by the makers of [`Refused`].

use board_application::{Busy, Failure, access_failed};
use board_infrastructure::NotMigrated;
use cli::Refused;
use pg::{Address, DatabaseRoles, Reading};
use serde_json::Value;
use wire::Code;

/// Reads why the database at `address` could not be opened for `command`: not reached, `away`; refused by the server with a code, as for a password that fails or a database that it does not hold, `usage`, since the address is what is wrong; refused by the program, since the server's certificate was not believed, `usage` too, with a fix that speaks of the certificates and the host; a failure of the driver's, for which Postgres gave no code, as where the server asks for a way to sign in that the driver lacks, `usage` too, beside the server's own refusals, saying only what is known; anything else, a `bug`.
pub(crate) fn unopened(failure: &pg::Failure, address: &Address, command: &str) -> Box<Refused> {
    let database = ("database", Value::from(address.to_string()));
    let unopened = match failure {
        pg::Failure::Busy | pg::Failure::Lost => away(address, command),
        pg::Failure::Unbelieved { words: _ } => Refused::usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that `sslrootcert`, in the database's address, names the certificate of the authority that signed the server's; that the address names the server by a host that the server's certificate names; and that the server's certificate is in date.",
        ),
        pg::Failure::Reported {
            code: None,
            words: _,
        } => Refused::usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that the database asks its clients for a password, plain or SCRAM, which is the way to sign in that this program speaks. If it does, report the refusal, with the line that ran it.",
        ),
        pg::Failure::Reported {
            code: Some(code),
            words: _,
        } => {
            let refused = Refused::usage(
                &format!("The database at `{address}` refused the connection. {failure}"),
                &format!(
                    "Name a database that its server lets this user into, in `{}`, and give the password there or in `PGPASSWORD`.",
                    cli::DATABASE_VARIABLE
                ),
            );
            return refused.told([database, ("postgres_code", Value::from(code.clone()))]);
        }
        pg::Failure::Unique { constraint: _ }
        | pg::Failure::OutOfOrder
        | pg::Failure::BoundAgain => Refused::bug(&format!(
            "The database at `{address}` was not opened: {failure}"
        )),
    };
    unopened.told([database])
}

/// Reads why the board's store did not do for `command` what `doing` names, as its migrations, the policy's keeping or the first token's: a lock or a connection not given in time, `busy`, since another program holds the lock and a new start may pass; a policy's number that another writer kept first, `busy` too, since a new start reads what that writer kept; the connection lost, `away`; anything else, a `bug`, with what the store says of it: a history that does not fit the migrations, or a policy kept that does not read; and a card's id that another unit kept first, which none of these meets, since none creates a card.
pub(crate) fn unstored(
    failure: Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Refused> {
    let unstored = match failure {
        Failure::Busy(Busy::NotGiven) => Refused::new(
            Code::Busy,
            &format!(
                "{doing} on the database at `{address}` waited past their bound for a lock, which another program holds, or for a connection."
            ),
            &format!("Run `{command}` again once the other program lets the lock go."),
        ),
        Failure::Busy(Busy::NumberTaken) => Refused::new(
            Code::Busy,
            &format!(
                "{doing} on the database at `{address}` kept nothing: another writer kept a policy first, under the number that this one was to take."
            ),
            &format!("Run `{command}` again: it then reads the policy that the other writer kept."),
        ),
        Failure::Lost => away(address, command),
        Failure::Raced => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: it creates no card, and failed as if another unit had kept a card of the same id first."
        )),
        Failure::Misused(sentence) => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        Failure::Corrupt(sentence) => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
    };
    unstored.told([("database", Value::from(address.to_string()))])
}

/// Reads why the board's migrations did not run on the database at `address`, or would not, for `command`: a log whose lines were kept without a digest, `usage`, since no run of the program brings that database to its tables and another serves in its place, with where to begin; a failure of the store's, as [`unstored`] reads it.
pub(crate) fn unmigrated(failure: NotMigrated, address: &Address, command: &str) -> Box<Refused> {
    let why = match failure {
        NotMigrated::Undigested(why) => why,
        NotMigrated::Failed(failure) => {
            return unstored(failure, address, "The board's migrations", command);
        }
    };
    let refused = Refused::usage(
        &format!("The database at `{address}` was not brought to this program's tables. {why}"),
        &format!(
            "Name a new, empty database, in `--database` or `{}`, and begin the log again there: `{command}` brings it to this program's tables. The release that kept this log still serves it.",
            cli::DATABASE_VARIABLE
        ),
    );
    refused.told([("database", Value::from(address.to_string()))])
}

/// Reads why access's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
pub(crate) fn unkept(
    failure: access_application::Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Refused> {
    unstored(access_failed(failure), address, doing, command)
}

/// Reads why the two database roles `roles` were not made for `command` on the server of the database at `address`: one is missing and the role that the address names may make none, by Postgres's code for a right that is not held, `usage`, with the two, since the server's administrator can make them; and any other failure as [`unstored`] reads the board's store's of the same case.
pub(crate) fn unmade(
    failure: pg::Failure,
    roles: DatabaseRoles<'_>,
    address: &Address,
    command: &str,
) -> Box<Refused> {
    let names = roles.told().map(|(_, name)| name);
    if matches!(&failure, pg::Failure::Reported { code: Some(code), words: _ } if code == "42501") {
        let refused = Refused::usage(
            &format!(
                "The server of the database at `{address}` lacks one of the program's two database roles, and the role that the address names may make none."
            ),
            &format!(
                "Have the server's administrator make whichever of the two roles that the details name is missing, then run `{command}` again."
            ),
        );
        return refused.told([
            ("database", Value::from(address.to_string())),
            ("roles", Value::from(names.to_vec())),
        ]);
    }
    let read = match Reading::from(failure) {
        Reading::Busy => Failure::Busy(Busy::NotGiven),
        Reading::Lost => Failure::Lost,
        Reading::Misused(sentence) => Failure::Misused(sentence),
        Reading::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, "The two roles' making", command)
}

/// Reads why the flow's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
pub(crate) fn unflowed(
    failure: flow_ports::Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Refused> {
    let read = match failure {
        flow_ports::Failure::Busy => Failure::Busy(Busy::NotGiven),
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
pub(crate) fn away(address: &Address, command: &str) -> Box<Refused> {
    Refused::new(
        Code::Away,
        &format!("The database at `{address}` cannot be reached."),
        &format!(
            "Start the database, or name one that this machine reaches, and run `{command}` again."
        ),
    )
}
