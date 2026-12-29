// SPDX-License-Identifier: Apache-2.0
//! What a part's start check refuses: which of its clauses failed, for which part, and what a person does about it. How each clause is read of a database is held by the crate that reads it.

use cli::{Part, Refused, Serving};
use pg::{Address, Flaw, TestDatabase, Unready};
use serde_json::json;
use wire::{Code, Served};

use super::{QUICK, engine, fresh, front, nowhere, parts, served};
use crate::handed::{address, address_as};
use crate::refusals::unserved;

/// The role that the refusals of these tests name, and that a made-up address does not.
const ROLE: &str = "front_role";

/// Returns the flaw of a role that owns `table`.
fn owns(table: &str) -> Flaw {
    Flaw::Owns {
        role: ROLE.to_owned(),
        table: table.to_owned(),
    }
}

/// Each reason that a part's database is not ready is said in the refusal's message, with a fix of its own.
///
/// Scenario: the front, whose role is `front_role`, is refused for each reason alone.
///
/// Expected behavior:
/// - each is `usage`, and its details give the database by its host and its name, the part, the role and each reason, as the message says it;
/// - each fix says what a person does about that reason, and then to run `serve` again.
#[test]
fn each_reason_is_said_with_what_a_person_does() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let role = || ROLE.to_owned();
    let passes =
        "Name as the address's user the role that `migrate` granted the front's rights to,";
    let cases = [
        (
            Unready::Switched {
                login: "keeper".to_owned(),
                role: role(),
            },
            "its connections log in as `keeper` and are switched to `front_role`, and one statement switches them back",
            "Name the front's own role as the user of the address,",
        ),
        (
            Unready::Passes(Flaw::Superuser { role: role() }),
            "`front_role` is a superuser, whom no row rule binds",
            passes,
        ),
        (
            Unready::Passes(Flaw::Bypasses { role: role() }),
            "`front_role` may pass every row rule by",
            passes,
        ),
        (
            Unready::Passes(owns("cards")),
            "`front_role` owns tables of the database, whose row rules do not bind it",
            passes,
        ),
        (
            Unready::Passes(Flaw::Member {
                role: "member".to_owned(),
                of: Box::new(owns("cards")),
            }),
            "`member` is a member of a role that a row rule does not bind: `front_role` owns tables of the database, whose row rules do not bind it",
            passes,
        ),
        (
            Unready::KeySet,
            "`firstorder.key`, by which the row rule tells one organisation from another, is set on a connection as it opens",
            "Take `firstorder.key` out of the address,",
        ),
        (
            Unready::Unlimited {
                setting: "lock_timeout",
            },
            "`lock_timeout` is off, so that nothing ends such a wait",
            "Give the role a limit, as `ALTER ROLE front_role SET lock_timeout = '10s'` does.",
        ),
    ];

    for (reason, why, fix) in cases {
        let refused = unserved(&[reason], "front", ROLE, &address, "serve");

        let (code, message, said, details) = parts(&refused);
        assert_eq!(code, Code::Usage, "{message}");
        assert!(message.starts_with("The front does not run "), "{message}");
        assert!(message.ends_with(&format!(": {why}.")), "{message}");
        assert!(said.starts_with(fix), "{said}");
        assert!(said.ends_with(" Then run `serve` again."), "{said}");
        assert_eq!(
            details,
            json!({
                "database": "db.example/served",
                "part": "front",
                "role": ROLE,
                "reasons": [why],
            })
        );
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
    let (_, message, fix, details) = parts(&unserved(&reasons, "engine", ROLE, &address, "serve"));
    assert!(message.starts_with("The engine does not run "), "{message}");
    assert_eq!(details["reasons"].as_array().map(Vec::len), Some(3));
    assert_eq!(
        fix.matches("Name as the address's user").count(),
        1,
        "{fix}"
    );
    assert_eq!(fix.matches("Give the role a limit").count(), 2, "{fix}");
}

/// Neither part starts on a database that is not ready for it, however its address is wrong: it says no line, and is refused with its own name, its role and why.
///
/// Scenario: on a test database of the program's tables, `serve` is asked for the front, and then for the engine, by the address of the migrations' database role, which owns every table; then for each as its own role, by an address whose options set the organisation's key as a connection opens, then turn the wait for a lock off, and then the idle transaction's.
///
/// Expected behavior:
/// - each is refused `usage` before it says a line, and its details give the part and the role that the address names;
/// - the first of each says that the role owns tables, and each of the others the one setting that its address set, and nothing else.
#[tokio::test]
async fn neither_part_starts_on_a_database_that_is_not_ready_for_it() {
    let test = fresh().await;
    let owner = test.database().role();
    let mut runs = Vec::new();

    for (part, own) in [("front", front(&test)), ("engine", engine(&test))] {
        let role = match own.part {
            Part::Front { listen: _ } => TestDatabase::ROLES.callers,
            Part::Engine => TestDatabase::ROLES.platform,
        };
        let on = |database: String| Serving {
            database,
            part: own.part,
        };
        runs.push((
            part,
            owner.as_str(),
            "owns tables",
            started(on(address(&test))).await,
        ));
        for setting in [
            "firstorder.key=acme",
            "lock_timeout=0",
            "idle_in_transaction_session_timeout=0",
        ] {
            let (name, value) = setting.split_once('=').unwrap();
            let address = address_as(&test, role);
            let joined = if address.contains('?') { '&' } else { '?' };
            let set = format!("{address}{joined}options[{name}]={value}");
            runs.push((part, role, name, started(on(set)).await));
        }
    }
    test.remove().await.unwrap();

    for (part, role, why, (said, ended)) in runs {
        assert_eq!(said, 0, "{part}: {why}");
        let (code, message, _, details) = parts(&ended.err().unwrap());
        assert_eq!(code, Code::Usage, "{message}");
        assert_eq!(
            (&details["part"], &details["role"]),
            (&json!(part), &json!(role))
        );
        let [reason] = details["reasons"].as_array().unwrap().as_slice() else {
            panic!("one reason: {details}");
        };
        assert!(reason.as_str().unwrap().contains(why), "{reason}");
        assert!(!message.contains("acme"), "{message}");
    }
}

/// Runs what `serving` asks for, under a stop that comes at once, and returns how many lines it said and how it ended.
async fn started(serving: Serving) -> (u32, Result<Served, Box<Refused>>) {
    let mut said = 0;
    let ended = served(
        serving,
        QUICK,
        || Ok(nowhere()),
        || Ok(async {}),
        &mut |_| {
            said += 1;
            true
        },
    )
    .await;
    (said, ended)
}
