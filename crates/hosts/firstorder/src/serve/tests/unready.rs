// SPDX-License-Identifier: Apache-2.0
//! What a part's start check refuses: which of its clauses failed, for which part, and what a person does about it. How each clause is read of a database is held by the crate that reads it.

use cli::{Part, Refused, Serving};
use landing_application::Landing;
use landing_application::testing::Scripted;
use pg::{Address, Flaw, TestDatabase, Unready};
use serde_json::json;
use wire::{Code, Served};

use super::{Folder, QUICK, engine, fresh, front, parts, served};
use crate::database::tests::{by_password, opener};
use crate::handed::{address, address_as};
use crate::refusals::{OpenedBy, unserved};

/// The role that the refusals of these tests name, and that a made-up address does not.
const ROLE: &str = "front_role";

/// Returns the flaw of a role that owns `table`.
fn owns(table: &str) -> Flaw {
    Flaw::Owns {
        role: ROLE.to_owned(),
        table: table.to_owned(),
    }
}

/// Returns each reason that a part's database is not ready, for the role `front_role`, with why, as the refusal says it, and what a person does about it: what `serve`'s fix opens with, and the whole of `up`'s but its last sentence.
fn reasons() -> [(Unready, &'static str, &'static str, &'static str); 8] {
    let role = || ROLE.to_owned();
    let named =
        "Name as the address's user the role that `migrate` granted the front's rights to, which ";
    let key = "Take `firstorder.key` out of the address, and out of the settings of the role and of the database.";
    let lock = "Take `lock_timeout` out of the address, and out of the role's settings in this database, and give the role a limit, as `ALTER ROLE front_role SET lock_timeout = '5s'` does.";
    let idle = "Take `idle_in_transaction_session_timeout` out of the address, and out of the role's settings in this database, and give the role a limit, as `ALTER ROLE front_role SET idle_in_transaction_session_timeout = '10s'` does.";
    [
        (
            Unready::Switched {
                login: "keeper".to_owned(),
                role: role(),
            },
            "its connections log in as `keeper` and are switched to `front_role`, and one statement switches them back",
            "Name the front's own role as the user of the address,",
            "Take the setting `role`, which switches the connections to another role, out of the address, and out of the settings of the role `keeper` and of the database.",
        ),
        (
            Unready::Passes(Flaw::Superuser { role: role() }),
            "`front_role` is a superuser, whom no row rule binds",
            named,
            "Have the server's administrator make `front_role` no superuser, as `ALTER ROLE front_role NOSUPERUSER` does.",
        ),
        (
            Unready::Passes(Flaw::Bypasses { role: role() }),
            "`front_role` may pass every row rule by",
            named,
            "Have the server's administrator take from `front_role` the right to pass row rules by, as `ALTER ROLE front_role NOBYPASSRLS` does.",
        ),
        (
            Unready::Passes(owns("cards")),
            "`front_role` owns tables of the database, whose row rules do not bind it",
            named,
            "Give `up` an address that names a new, empty database, and as its user a role that is neither of the program's two, which then makes the tables and owns them.",
        ),
        (
            Unready::Passes(Flaw::Member {
                role: "member".to_owned(),
                of: Box::new(owns("cards")),
            }),
            "`member` is a member of a role that a row rule does not bind: `front_role` owns tables of the database, whose row rules do not bind it",
            named,
            "Have the server's administrator end the membership of `member` in `front_role`, as `REVOKE front_role FROM member` does, or, where it is a member through another role, its membership in that one.",
        ),
        (
            Unready::KeySet,
            "`firstorder.key`, by which the row rule tells one organisation from another, is set on a connection as it opens",
            key,
            key,
        ),
        (
            Unready::Unlimited {
                setting: "lock_timeout",
            },
            "`lock_timeout` is off, so that nothing ends such a wait",
            lock,
            lock,
        ),
        (
            Unready::Unlimited {
                setting: "idle_in_transaction_session_timeout",
            },
            "`idle_in_transaction_session_timeout` is off, so that nothing ends such a wait",
            idle,
            idle,
        ),
    ]
}

/// Each reason that a part's database is not ready is said in the refusal's message, with a fix of its own, for the command that asks: a person of `serve` names another role in the address, and one of `up`, which names the two roles itself, has the role changed.
///
/// Scenario: the front, whose role is `front_role`, is refused for each reason alone, for `serve` and then for `up`.
///
/// Expected behavior:
/// - each is `usage`, and its details give the database by its host and its name, the part, the role and each reason, as the message says it, the same for both commands;
/// - each fix says what a person of that command does about that reason, and then to run that command again;
/// - the fix of a wait for a lock that is off gives the role 5 s, and that of an idle transaction's 10 s, the limits that `up` gives each.
#[test]
fn each_reason_is_said_with_what_a_person_does() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();

    for (reason, why, named, changed) in reasons() {
        let reason = [reason];
        let [serve, up] = [OpenedBy::Serve, OpenedBy::Up]
            .map(|by| parts(&unserved(&reason, "front", ROLE, &address, by)));

        for (code, message, _, details) in [&serve, &up] {
            assert_eq!(*code, Code::Usage, "{message}");
            assert!(message.starts_with("The front does not run "), "{message}");
            assert!(message.ends_with(&format!(": {why}.")), "{message}");
            assert_eq!(
                *details,
                json!({
                    "database": "db.example/served",
                    "part": "front",
                    "role": ROLE,
                    "reasons": [why],
                })
            );
        }
        let (_, _, fix, _) = serve;
        assert!(fix.starts_with(named), "{fix}");
        assert!(fix.ends_with(" Then run `serve` again."), "{fix}");
        let (_, _, fix, _) = up;
        assert_eq!(fix, format!("{changed} Then run `up` again."));
    }
}

/// Reasons that read alike are said once, and so are fixes: a role that owns every table of a database is told of it in one clause.
///
/// Scenario: the engine is refused for a role that owns two tables and whose two timeouts are both off.
///
/// Expected behavior:
/// - the refusal names the engine, and gives three reasons: that the role owns tables, and each timeout;
/// - its fix says once to name another role, and once of each timeout to give it a limit.
#[test]
fn reasons_that_read_alike_are_said_once() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let [lock, idle] = ["lock_timeout", "idle_in_transaction_session_timeout"]
        .map(|setting| Unready::Unlimited { setting });
    let reasons = [
        Unready::Passes(owns("cards")),
        Unready::Passes(owns("events")),
        lock,
        idle,
    ];
    let refused = unserved(&reasons, "engine", ROLE, &address, OpenedBy::Serve);
    let (_, message, fix, details) = parts(&refused);
    assert!(message.starts_with("The engine does not run "), "{message}");
    assert_eq!(details["reasons"].as_array().map(Vec::len), Some(3));
    assert_eq!(
        fix.matches("Name as the address's user").count(),
        1,
        "{fix}"
    );
    assert_eq!(fix.matches("give the role a limit").count(), 2, "{fix}");
}

/// Where a part's connections are switched to a role that a row rule does not bind, a person is told to end the switch, and not to change that role, since the part then runs as the role that it logs in as.
///
/// Scenario: the front, which logs in as `front_role`, is refused for being switched to the role `stronger`, which is a superuser and owns a table, and for its wait for a lock, which is off; for `serve` and then for `up`.
///
/// Expected behavior:
/// - each refusal says all four reasons;
/// - each fix says, whole, what ends the switch, then to give `front_role` its limit, since the wait is its own setting, and then to run that command again: nothing of `stronger`.
#[test]
fn a_switch_to_a_role_that_passes_a_row_rule_by_is_mended_by_its_end_alone() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let stronger = || "stronger".to_owned();
    let reasons = [
        Unready::Switched {
            login: ROLE.to_owned(),
            role: stronger(),
        },
        Unready::Passes(Flaw::Superuser { role: stronger() }),
        Unready::Passes(Flaw::Owns {
            role: stronger(),
            table: "cards".to_owned(),
        }),
        Unready::Unlimited {
            setting: "lock_timeout",
        },
    ];

    let [serve, up] = [OpenedBy::Serve, OpenedBy::Up]
        .map(|by| parts(&unserved(&reasons, "front", ROLE, &address, by)));

    for (_, message, _, details) in [&serve, &up] {
        assert_eq!(
            details["reasons"],
            json!([
                "its connections log in as `front_role` and are switched to `stronger`, and one statement switches them back",
                "`stronger` is a superuser, whom no row rule binds",
                "`stronger` owns tables of the database, whose row rules do not bind it",
                "`lock_timeout` is off, so that nothing ends such a wait",
            ]),
            "{message}"
        );
    }
    let limit = "Take `lock_timeout` out of the address, and out of the role's settings in this database, and give the role a limit, as `ALTER ROLE front_role SET lock_timeout = '5s'` does.";
    let (_, _, fix, _) = serve;
    assert_eq!(
        fix,
        format!(
            "Name the front's own role as the user of the address, and have neither the address nor a setting switch to another. {limit} Then run `serve` again."
        )
    );
    let (_, _, fix, _) = up;
    assert_eq!(
        fix,
        format!(
            "Take the setting `role`, which switches the connections to another role, out of the address, and out of the settings of the role `front_role` and of the database. {limit} Then run `up` again."
        )
    );
}

/// The front does not start on a database that is not ready for it, however its address is wrong: it says no line, and is refused with its own name, its role and why.
///
/// Scenario: on a test database of the program's tables, `serve` is asked for the front four times at once: by the address of the migrations' database role, which owns every table; and as the front's own role, by an address whose options set the organisation's key as a connection opens, by one that turns the wait for a lock off, and by one that turns the idle transaction's off.
///
/// Expected behavior:
/// - each is refused `usage` before it says a line, and its details give the front and the role that the address names;
/// - the first says that the role owns tables, and each of the others the one setting that its address set, and nothing else;
/// - the fix of each of the others says first to take that setting out of the address, and the role's own settings after, so that a person who does what it says is not refused again for the same.
#[tokio::test]
async fn the_front_does_not_start_on_a_database_that_is_not_ready_for_it() {
    let (test, folder) = (fresh().await, Folder::new("unready"));

    let starts = unready_starts(&test, &front(&test, &folder)).await;
    test.remove().await.unwrap();

    assert_each_refused("front", starts);
}

/// The engine does not start on a database that is not ready for it, however its address is wrong: it says no line, and is refused with its own name, its role and why.
///
/// Scenario: on a test database of the program's tables, `serve` is asked for the engine four times at once: by the address of the migrations' database role, which owns every table; and as the engine's own role, by an address whose options set the organisation's key as a connection opens, by one that turns the wait for a lock off, and by one that turns the idle transaction's off.
///
/// Expected behavior:
/// - each is refused `usage` before it says a line, and its details give the engine and the role that the address names;
/// - the first says that the role owns tables, and each of the others the one setting that its address set, and nothing else;
/// - the fix of each of the others says first to take that setting out of the address, and the role's own settings after, so that a person who does what it says is not refused again for the same.
#[tokio::test]
async fn the_engine_does_not_start_on_a_database_that_is_not_ready_for_it() {
    let (test, folder) = (fresh().await, Folder::new("unready-engine"));

    let starts = unready_starts(&test, &engine(&test, &folder)).await;
    test.remove().await.unwrap();

    assert_each_refused("engine", starts);
}

/// A part's start by an address whose database is not ready for it, and what is expected of its refusal.
struct Start {
    /// The role that the address names.
    role: String,
    /// What the one reason holds.
    why: &'static str,
    /// What the fix opens with.
    mend: String,
    /// How many lines the part said.
    said: u32,
    /// How it ended.
    ended: Result<Served, Box<Refused>>,
}

/// Starts the part that `own` asks for four times, all at once, since each start only reads the database and shares nothing else, and returns the four in this order: by the address of the role that owns every table of `test`, and then as the part's own role, by an address whose options set the organisation's key, turn the wait for a lock off, or turn the idle transaction's off.
async fn unready_starts(test: &TestDatabase, own: &Serving) -> [Start; 4] {
    let role = match own.part {
        Part::Front {
            listen: _,
            metrics: _,
            signing_key: _,
            checking_key: _,
            delivery_secret: _,
            issuer: _,
            pool_issuers: _,
        } => TestDatabase::ROLES.callers,
        Part::Engine {
            order_signing_key: _,
        } => TestDatabase::ROLES.platform,
    };
    let on = |database: String| Serving {
        database: by_password(database),
        part: own.part.clone(),
    };
    let as_owner = async {
        let (said, ended) = started(on(address(test))).await;
        Start {
            role: test.database().role(),
            why: "owns tables",
            mend: "Name as the address's user the role ".to_owned(),
            said,
            ended,
        }
    };
    let with_setting = async |setting: &'static str| {
        let (name, value) = setting.split_once('=').unwrap();
        let address = address_as(test, role);
        let joined = if address.contains('?') { '&' } else { '?' };
        let set = format!("{address}{joined}options[{name}]={value}");
        let (said, ended) = started(on(set)).await;
        Start {
            role: role.to_owned(),
            why: name,
            mend: format!("Take `{name}` out of the address, and out of the "),
            said,
            ended,
        }
    };
    tokio::join!(
        as_owner,
        with_setting("firstorder.key=acme"),
        with_setting("lock_timeout=0"),
        with_setting("idle_in_transaction_session_timeout=0"),
    )
    .into()
}

/// Asserts that each of `starts`, of the part named `part`, said no line and was refused `usage`, with the part, its role and its one reason, and with a fix that opens as is expected.
fn assert_each_refused(part: &str, starts: [Start; 4]) {
    for start in starts {
        let why = start.why;
        assert_eq!(start.said, 0, "{part}: {why}");
        let (code, message, fix, details) = parts(&start.ended.err().unwrap());
        assert_eq!(code, Code::Usage, "{message}");
        assert!(fix.starts_with(&start.mend), "{fix}");
        assert_eq!(
            (&details["part"], &details["role"]),
            (&json!(part), &json!(start.role))
        );
        let [reason] = details["reasons"].as_array().unwrap().as_slice() else {
            panic!("one reason: {details}");
        };
        assert!(reason.as_str().unwrap().contains(why), "{reason}");
        assert!(!message.contains("acme"), "{message}");
    }
}

/// Runs what `serving` asks for, over a stand-in for the forge, since a part that is refused asks it nothing and GitHub's own client reads the machine's roots of trust each time that one is made, and under a stop that comes at once, and returns how many lines it said and how it ended.
async fn started(serving: Serving) -> (u32, Result<Served, Box<Refused>>) {
    let mut said = 0;
    let ended = Box::pin(served(
        serving,
        &opener(),
        QUICK,
        || Ok(Landing::new(Scripted::default())),
        || Ok(async {}),
        &mut |_| {
            said += 1;
            true
        },
    ))
    .await;
    (said, ended)
}
