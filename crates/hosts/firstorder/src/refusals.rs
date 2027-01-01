// SPDX-License-Identifier: Apache-2.0
//! The refusals of the commands that open the database: why it could not be opened, why its address serves no other role, why a part of the server does not run on it as the database role that it logs in as, why its stores did not do what they were asked, and the refusal `away`, each with what a caller does about it. Every other refusal is made by the makers of [`Refused`].

use board_application::{Busy, Failure, access_failed};
use board_infrastructure::NotMigrated;
use cli::Refused;
use pg::{Address, Bound, DatabaseRoles, Flaw, Reading, Timeouts, Unread, Unready};
use serde_json::Value;
use wire::Code;

use crate::up::TIMEOUTS;

/// Postgres's code for a right that the role that asks does not hold.
const LACKS_A_RIGHT: &str = "42501";

/// Which command a part of the server is opened for: it says who chose the role that the part logs in as, and so what a person does where that role may not serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenedBy {
    /// `serve`, whose address names the part's role as its user.
    Serve,
    /// `up`, which logs each part in as a role of its own naming, and whose address names as its user the role that makes the tables.
    Up,
}

impl OpenedBy {
    /// Returns the command, as a refusal's fix names it.
    pub(crate) const fn command(self) -> &'static str {
        match self {
            Self::Serve => cli::SERVE.words,
            Self::Up => cli::UP.words,
        }
    }
}

/// Reads why the database at `address` could not be opened for `command`: not reached, `away`; refused by the server with a code, as for a password that fails or a database that it does not hold, `usage`, since the address is what is wrong; refused by the program, since the server's certificate was not believed, `usage` too, with a fix that speaks of the certificates and the host; refused by the server's TLS, `usage` too, with a fix that speaks of what that server asks for and of what the client gives it; a failure of the driver's, for which Postgres gave no code, as where the server asks for a way to sign in that the driver lacks, or speaks no TLS to an address that asks for it, `usage` too, beside the server's own refusals, saying only what is known; anything else, a `bug`.
pub(crate) fn unopened(failure: &pg::Failure, address: &Address, command: &str) -> Box<Refused> {
    let database = ("database", Value::from(address.to_string()));
    let unopened = match failure {
        pg::Failure::Busy | pg::Failure::Lost => away(address, command),
        pg::Failure::Unbelieved { words: _ } => Refused::usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that `sslrootcert`, in the database's address, names the certificate of the authority that signed the server's; that the address names the server by a host that the server's certificate names; and that the server's certificate is in date.",
        ),
        pg::Failure::Declined { words: _ } => Refused::usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that the database's server speaks TLS 1.2 or 1.3; that it serves the host that the address names; and that it asks its clients for a password, and for no certificate of theirs. Look too at a client's certificate that the address names by `sslcert`, or the environment by `PGSSLCERT`, which the server may refuse, and at a host that the address gives in numbers, whose name the server may ask for.",
        ),
        pg::Failure::Reported {
            code: None,
            words: _,
        } => Refused::usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that the database asks its clients for a password, plain or SCRAM, which is the way to sign in that this program speaks, and that its server speaks TLS where the address asks for it. If it does, report the refusal, with the line that ran it.",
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

/// Refuses for `command`, as `usage`, to log in at `address` as each of the program's two database roles, for `unread`, which [`Address::with_user`] gave: the address names no database, as the details show, which hold it as it is written.
pub(crate) fn unnamed(unread: Unread, address: &Address, command: &str) -> Box<Refused> {
    let fix = unread.fix().unwrap_or(
        "Give the database's address, as `postgresql://<user>@<host>:<port>/<database>`.",
    );
    let refused = Refused::usage(
        &format!(
            "The database at `{address}` was not opened, since the program's two roles are to log in there. {unread}"
        ),
        &format!("{fix} Then run `{command}` again."),
    );
    refused.told([("database", Value::from(address.to_string()))])
}

/// Reads why the database at `address` did not open for a part of `command` that logs in as `role`, one of the program's two database roles `roles`: a login that the server refuses, by Postgres's codes of the class 28, `usage`, with the role and that code, and a fix that has both log in as the address's own role does; a login that lacks a right there, by the code `42501`, as that to connect to the database, which its owner may have taken from every role, `usage` with the same two, and a fix that gives both that right; any other failure as [`unopened`] reads it. That code says no more, and Postgres gives it too for a setting of the address that a role may not make, so the fix says what to do where both may connect. The first fix writes a placeholder for the password, and never the address's.
pub(crate) fn unlet(
    failure: &pg::Failure,
    address: &Address,
    role: &str,
    roles: DatabaseRoles<'_>,
    command: &str,
) -> Box<Refused> {
    let pg::Failure::Reported {
        code: Some(code),
        words: _,
    } = failure
    else {
        return unopened(failure, address, command);
    };
    let (kept_from, fix) = if code.starts_with("28") {
        let statements = roles
            .told()
            .map(|(_, name)| format!("`ALTER ROLE {name} LOGIN PASSWORD '<password>'`"))
            .join(" and ");
        (
            "log in",
            format!(
                "Have the server's administrator let the program's two roles log in as the role that the address names does, with its password in the place of `<password>`: {statements}; then run `{command}` again."
            ),
        )
    } else if code == LACKS_A_RIGHT {
        let both = roles.told().map(|(_, name)| name).join(", ");
        (
            "connect to it",
            format!(
                "Have the server's administrator let the program's two roles connect to the database, as `GRANT CONNECT ON DATABASE <database> TO {both}` does, or, where both may, take out of the address the setting that the server does not let them make; then run `{command}` again."
            ),
        )
    } else {
        return unopened(failure, address, command);
    };
    let refused = Refused::usage(
        &format!(
            "The server of the database at `{address}` did not let the role `{role}` {kept_from}, which a part of the program logs in as. {failure}"
        ),
        &fix,
    );
    refused.told([
        ("database", Value::from(address.to_string())),
        ("role", Value::from(role)),
        ("postgres_code", Value::from(code.clone())),
    ])
}

/// Refuses for the command of `by`, as `usage`, to run the part `part` on the database at `address`, where it logs in as `role`, for `reasons`, each of which it says once, in the message and under `reasons`, with what a person of that command does about each. Where the connections are switched to another role, the flaws are that role's, and the fix says to end the switch and nothing of them, since the part then runs as the role that it logs in as.
pub(crate) fn unserved(
    reasons: &[Unready],
    part: &str,
    role: &str,
    address: &Address,
    by: OpenedBy,
) -> Box<Refused> {
    let (mut whys, mut fixes): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let switched = reasons.iter().any(switches);
    for reason in reasons {
        let (why, fix) = unready(reason, part, role, by);
        // A role that owns every table is said to own some once.
        if !whys.contains(&why) {
            whys.push(why);
        }
        let needs_its_fix = match reason {
            Unready::Passes(_) => !switched,
            Unready::Switched { login: _, role: _ }
            | Unready::KeySet
            | Unready::Unlimited { setting: _ } => true,
        };
        if needs_its_fix && !fixes.contains(&fix) {
            fixes.push(fix);
        }
    }
    let refused = Refused::usage(
        &format!(
            "The {part} does not run on the database at `{address}` as the role that it logs in as: {}.",
            whys.join("; ")
        ),
        &format!("{} Then run `{}` again.", fixes.join(" "), by.command()),
    );
    refused.told([
        ("database", Value::from(address.to_string())),
        ("part", Value::from(part)),
        ("role", Value::from(role)),
        ("reasons", Value::from(whys)),
    ])
}

/// Says whether `reason` is that the connections run as another role than they log in as.
fn switches(reason: &Unready) -> bool {
    match reason {
        Unready::Switched { login: _, role: _ } => true,
        Unready::Passes(_) | Unready::KeySet | Unready::Unlimited { setting: _ } => false,
    }
}

/// Returns why `reason` keeps the part `part`, which logs in as `role`, from running, and what a person does about it, a sentence: for `serve`, whose address names that role, by naming another; for `up`, which names it itself, by an administrator's change to the role.
fn unready(reason: &Unready, part: &str, role: &str, by: OpenedBy) -> (String, String) {
    match reason {
        Unready::Switched { login, role } => (
            format!(
                "its connections log in as `{login}` and are switched to `{role}`, and one statement switches them back"
            ),
            match by {
                OpenedBy::Serve => format!(
                    "Name the {part}'s own role as the user of the address, and have neither the address nor a setting switch to another."
                ),
                OpenedBy::Up => format!(
                    "Take the setting `role`, which switches the connections to another role, out of the address, and out of the settings of the role `{login}` and of the database."
                ),
            },
        ),
        Unready::Passes(flaw) => (
            passes(flaw),
            match by {
                OpenedBy::Serve => format!(
                    "Name as the address's user the role that `{}` granted the {part}'s rights to, which owns no table, is a member of no role that does, is no superuser and may not pass a row rule by.",
                    cli::MIGRATE.words
                ),
                OpenedBy::Up => taken(flaw),
            },
        ),
        Unready::KeySet => (
            format!(
                "`{}`, by which the row rule tells one organisation from another, is set on a connection as it opens",
                Bound::SETTING
            ),
            format!(
                "Take `{}` out of the address, and out of the settings of the role and of the database.",
                Bound::SETTING
            ),
        ),
        Unready::Unlimited { setting } => (
            format!("`{setting}` is off, so that nothing ends such a wait"),
            format!(
                "Take `{setting}` out of the address, and out of the role's settings in this database, and give the role a limit, as {} does.",
                limited(role, setting)
            ),
        ),
    }
}

/// Writes, as a fix quotes it, the statement that gives `role` the limit of `setting`, one of the two of [`Timeouts`]: the one that `up` gives the roles that it makes, [`TIMEOUTS`], in whole seconds.
fn limited(role: &str, setting: &str) -> String {
    let limit = if setting == Timeouts::LOCK {
        TIMEOUTS.lock
    } else {
        TIMEOUTS.idle
    };
    format!("`ALTER ROLE {role} SET {setting} = '{}s'`", limit.as_secs())
}

/// Says how a role passes a row rule by, as `flaw` finds it.
fn passes(flaw: &Flaw) -> String {
    match flaw {
        Flaw::Absent { role } => format!("the server holds no role `{role}`"),
        Flaw::Superuser { role } => format!("`{role}` is a superuser, whom no row rule binds"),
        Flaw::Bypasses { role } => format!("`{role}` may pass every row rule by"),
        Flaw::Owns { role, table: _ } => {
            format!("`{role}` owns tables of the database, whose row rules do not bind it")
        }
        Flaw::Member { role, of } => {
            format!(
                "`{role}` is a member of a role that a row rule does not bind: {}",
                passes(of)
            )
        }
    }
}

/// Says how the server's administrator takes from a role of `up`'s own naming what `flaw` finds: its attribute, or its membership; and for a role that owns a table, which address `up` is given in place of the one that had that role make it.
fn taken(flaw: &Flaw) -> String {
    match flaw {
        Flaw::Absent { role } => format!(
            "Have no other program drop the role `{role}`, which `{}` makes where the server lacks it.",
            cli::UP.words
        ),
        Flaw::Superuser { role } => format!(
            "Have the server's administrator make `{role}` no superuser, as `ALTER ROLE {role} NOSUPERUSER` does."
        ),
        Flaw::Bypasses { role } => format!(
            "Have the server's administrator take from `{role}` the right to pass row rules by, as `ALTER ROLE {role} NOBYPASSRLS` does."
        ),
        Flaw::Owns { role: _, table: _ } => format!(
            "Give `{}` an address that names a new, empty database, and as its user a role that is neither of the program's two, which then makes the tables and owns them.",
            cli::UP.words
        ),
        Flaw::Member { role, of } => {
            let of = holder(of);
            format!(
                "Have the server's administrator end the membership of `{role}` in `{of}`, as `REVOKE {of} FROM {role}` does, or, where it is a member through another role, its membership in that one."
            )
        }
    }
}

/// Returns the role that `flaw` is of.
fn holder(flaw: &Flaw) -> &str {
    match flaw {
        Flaw::Absent { role }
        | Flaw::Superuser { role }
        | Flaw::Bypasses { role }
        | Flaw::Owns { role, table: _ }
        | Flaw::Member { role, of: _ } => role,
    }
}

/// Reads why the board's store did not do for `command` what `doing` names, as its migrations or an organisation's making: a lock or a connection not given in time, `busy`, since another program holds the lock and a new start may pass; a policy's number that another writer kept first, and a policy that was kept once the one in force was read, `busy` too, since a new start reads what was kept; the connection lost, `away`; anything else, a `bug`, with what the store says of it: a history that does not fit the migrations, or a policy kept that does not read; and a card's id that another unit kept first, which none of these meets, since none creates a card.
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
        Failure::Busy(Busy::Overtaken) => Refused::new(
            Code::Busy,
            &format!(
                "{doing} on the database at `{address}` kept nothing: a policy was kept after the one that it was judged by was read."
            ),
            &format!("Run `{command}` again: the policy kept last judges it."),
        ),
        Failure::Lost => away(address, command),
        Failure::Raced => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: it creates no card, and failed as if another unit had kept a card of the same id first."
        )),
        Failure::Misused(sentence) => Refused::bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        Failure::Unread(board_application::Unread { board: _, sentence })
        | Failure::Corrupt(sentence)
        | Failure::AnotherStore { code: _, sentence } => Refused::bug(&format!(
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

/// Reads why the two database roles `roles` were not made for `command` on the server of the database at `address`: one is missing and the role that the address names may make none, by Postgres's code for a right that is not held, `usage`, with the two, since the server's administrator can make them, and what each is made with, as `up` makes one, and with a password; and any other failure as [`unasked`] reads it.
pub(crate) fn unmade(
    failure: pg::Failure,
    roles: DatabaseRoles<'_>,
    address: &Address,
    command: &str,
) -> Box<Refused> {
    let names = roles.told().map(|(_, name)| name);
    if matches!(&failure, pg::Failure::Reported { code: Some(code), words: _ } if code == LACKS_A_RIGHT)
    {
        let [lock, idle] =
            [Timeouts::LOCK, Timeouts::IDLE].map(|setting| limited("<role>", setting));
        let refused = Refused::usage(
            &format!(
                "The server of the database at `{address}` lacks one of the program's two database roles, and the role that the address names may make none."
            ),
            &format!(
                "Have the server's administrator make whichever of the two roles that the details name is missing, so that it logs in as the role that the address names does, with its password in the place of `<password>`, and with a limit to each of its two waits: `CREATE ROLE <role> LOGIN PASSWORD '<password>'`, {lock} and {idle}; then run `{command}` again."
            ),
        );
        return refused.told([
            ("database", Value::from(address.to_string())),
            ("roles", Value::from(names.to_vec())),
        ]);
    }
    unasked(failure, address, "The two roles' making", command)
}

/// Reads why Postgres did not do what `doing` names, which no store asked of it, as [`unstored`] reads the board's store's failure of the same case.
pub(crate) fn unasked(
    failure: pg::Failure,
    address: &Address,
    doing: &str,
    command: &str,
) -> Box<Refused> {
    let read = match Reading::from(failure) {
        Reading::Busy => Failure::Busy(Busy::NotGiven),
        Reading::Lost => Failure::Lost,
        Reading::Misused(sentence) => Failure::Misused(sentence),
        Reading::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, doing, command)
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
