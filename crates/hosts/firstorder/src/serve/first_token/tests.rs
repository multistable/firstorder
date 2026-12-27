// SPDX-License-Identifier: Apache-2.0
//! The first token's file where its unit ends otherwise than kept, held here since no caller can show it: the program cannot be handed a store whose unit's end the test chooses.

mod lossy;

use std::fs;
use std::net::SocketAddr;
use std::slice;
use std::str::FromStr;
use std::time::Duration;

use access_application::{Store as _, Token, TokenType};
use access_domain::Email;
use access_ports::Found;
use board_infrastructure::PostgresStore;
use cli::Refused;
use pg::{Address, DatabaseRoles, TestDatabase, Timeouts};
use wire::access::Role;
use wire::policy::{self, People};
use wire::{Code, Credentials, Sample};

use self::lossy::{Ends, Lossy};
use super::given;
use crate::database::local;
use crate::refused::parts;
use crate::serve::COMMAND;
use crate::tables;

/// What a test found once the first token was asked for.
struct Asked {
    /// The step's answer.
    answer: Result<(), Box<Refused>>,
    /// The file's credentials, where it is left.
    file: Option<Credentials>,
    /// Whether the owner, `grace@example.com`, holds a live token.
    live: bool,
    /// What the store finds of the file's token, where the file is left.
    found: Option<Found>,
}

/// Asks for the first token for `people` on an empty database, migrated as `serve` migrates it, whose stores are bound to the organisation that `serve` makes as it starts, as it binds them, where the board's store ends the unit as `ends` says, and returns what it found.
async fn asked(people: &People, ends: Ends) -> Asked {
    let wait = Duration::from_secs(1);
    let test = TestDatabase::create(Timeouts {
        lock: wait,
        idle: wait,
    })
    .await
    .unwrap();
    let address = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
    let role = test.database().role();
    let roles = DatabaseRoles {
        callers: &role,
        platform: &role,
    };
    tables::migrated(test.database(), roles, &address, COMMAND)
        .await
        .ok()
        .unwrap();
    let place = std::env::temp_dir().join(format!("firstorder-first-token-{}", test.name()));
    fs::create_dir_all(&place).unwrap();
    let path = place.join("credentials.toml");
    let bound = local(test.database()).ok().unwrap();
    let board = Lossy {
        store: PostgresStore::new(bound.clone()),
        ends,
    };
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let listened = SocketAddr::from(([127, 0, 0, 1], 8080));

    let answer = given(&board, &access, people, listened, &path, &address).await;
    let file = fs::read_to_string(&path)
        .ok()
        .map(|text| toml::from_str::<Credentials>(&text).unwrap());
    let found = match &file {
        Some(credentials) => {
            let token = Token::read(&credentials.token).unwrap();
            Some(access.token(&token.hash()).await.unwrap())
        }
        None => None,
    };
    let grace = Email::read(&policy::Email::from_str("grace@example.com").unwrap());
    let unit = bound.begin().await.unwrap();
    let (_, live) = access.live(unit, slice::from_ref(&grace)).await.unwrap();
    fs::remove_dir_all(&place).unwrap();
    test.remove().await.unwrap();
    Asked {
        answer,
        file,
        live,
        found,
    }
}

/// Returns the made-up people, whose one owner is `grace@example.com`.
fn people() -> People {
    People::samples().remove(0)
}

/// A token whose unit was kept and whose answer was lost stays in its file, which signs its owner in, and the refusal says so and what to do.
///
/// Scenario: the first token is asked for on an empty database, where the board's store keeps the unit and then answers that the connection went.
///
/// Expected behavior:
/// - the refusal is `away`, says that it is not known whether the token was kept and names the file as left, and its fix says to use the token and, where it is refused, to remove the file and run `serve --first-token` again, `serve` named as the command line lists it;
/// - the file holds the server's address and the token, which the store finds live, of the type `laptop`.
#[tokio::test]
async fn a_token_kept_whose_answer_was_lost_stays_in_its_file() {
    let asked = asked(&people(), Ends::KeptThenLost).await;

    let (code, message, fix, _) = parts(&asked.answer.err().unwrap());
    assert_eq!(code, Code::Away);
    assert!(
        message.contains("not known whether it was kept"),
        "{message}"
    );
    assert!(
        message.contains("credentials.toml` that holds it is left"),
        "{message}"
    );
    let again = format!(
        "where it is refused, remove the file and run `{} --first-token` again.",
        cli::SERVE.words
    );
    assert!(fix.ends_with(&again), "{fix}");
    assert_eq!(asked.file.unwrap().url, "http://127.0.0.1:8080");
    assert!(matches!(
        asked.found,
        Some(Found::Live {
            actor: _,
            r#type: TokenType::Laptop
        })
    ));
    assert!(asked.live);
}

/// A token whose unit was dropped and whose answer was lost stays in its file too, since the program cannot tell it from one kept, and the store keeps no token.
///
/// Scenario: the first token is asked for on an empty database, where the board's store drops the unit and then answers that the connection went.
///
/// Expected behavior:
/// - the refusal is `away`, and says that it is not known whether the token was kept;
/// - the file holds the token, which the store does not keep, and the owner holds no live token.
#[tokio::test]
async fn a_token_dropped_whose_answer_was_lost_stays_in_its_file() {
    let asked = asked(&people(), Ends::DroppedThenLost).await;

    let (code, message, _, _) = parts(&asked.answer.err().unwrap());
    assert_eq!(code, Code::Away);
    assert!(
        message.contains("not known whether it was kept"),
        "{message}"
    );
    assert!(asked.file.is_some());
    assert_eq!(asked.found, Some(Found::NotKept));
    assert!(!asked.live);
}

/// A token that the database refused to keep leaves no file, since it is known that nothing was kept.
///
/// Scenario: the first token is asked for on an empty database, where the board's store drops the unit and answers that the database refused to keep it.
///
/// Expected behavior:
/// - the refusal is `bug`, and names the first token's keeping;
/// - no file is left, and the owner holds no live token.
#[tokio::test]
async fn a_token_that_the_store_refused_to_keep_leaves_no_file() {
    let asked = asked(&people(), Ends::Refused).await;

    let (code, message, _, _) = parts(&asked.answer.err().unwrap());
    assert_eq!(code, Code::Bug);
    assert!(message.contains("The first token's keeping"), "{message}");
    assert!(asked.file.is_none());
    assert!(!asked.live);
}

/// A policy that names no owner leaves no file, and is refused `usage`.
///
/// Scenario: the first token is asked for on an empty database, for the made-up people with their owner made an engineer.
///
/// Expected behavior:
/// - the refusal is `usage`, and says that the policy names no owner; its fix says to name one, or to run `serve`, named as the command line lists it, without `--first-token`;
/// - no file is left, and the made-up owner holds no live token.
#[tokio::test]
async fn a_policy_that_names_no_owner_leaves_no_file() {
    let mut people = people();
    for person in &mut people.person {
        if person.role == Role::Owner {
            person.role = Role::Engineer;
        }
    }
    let asked = asked(&people, Ends::KeptThenLost).await;

    let (code, message, fix, _) = parts(&asked.answer.err().unwrap());
    assert_eq!(code, Code::Usage);
    assert!(message.contains("names no owner"), "{message}");
    assert_eq!(
        fix,
        format!(
            "Name an owner in the policy's `people.toml`, or run `{}` without `--first-token`.",
            cli::SERVE.words
        )
    );
    assert!(asked.file.is_none());
    assert!(!asked.live);
}

/// Two first tokens drawn differ, since each is drawn from the system's randomness: a token of the same text for every program would sign in whoever read the code.
///
/// Scenario: the first token is asked for twice, each on an empty database of its own, where the board's store keeps the unit and then answers that the connection went, so that each file is left.
///
/// Expected behavior:
/// - both files are left, each with a token of the type `laptop` and of the organisation `local`;
/// - the two tokens differ.
#[tokio::test]
async fn two_first_tokens_drawn_differ() {
    let people = people();
    let (first, second) = tokio::join!(
        asked(&people, Ends::KeptThenLost),
        asked(&people, Ends::KeptThenLost)
    );

    let tokens = [first, second].map(|asked| asked.file.unwrap().token);
    for token in &tokens {
        assert!(
            token.starts_with("fo_laptop_local_"),
            "a laptop's token of the organisation that `serve` makes"
        );
    }
    let [first, second] = tokens;
    assert_ne!(first, second, "two tokens drawn are the same");
}
