// SPDX-License-Identifier: Apache-2.0
//! The replay whose database cannot be reached, or whose connection goes while it reads an organisation.

use serde_json::json;
use wire::Code;

use super::{cards_of, organisation, replayed, three_organisations};
use crate::handed::address;
use crate::refused::parts;
use crate::unreached::NOWHERE;

/// Puts a view in the place of the table of the cards, by which Postgres ends the session that reads a card of `beta`, and which gives every other organisation's cards as the table holds them.
const ENDS_AT_BETA: &str = "ALTER TABLE cards RENAME TO kept_cards;
    CREATE VIEW cards AS SELECT * FROM kept_cards
    WHERE org <> 'beta' OR NOT pg_terminate_backend(pg_backend_pid())";

/// A connection lost while an organisation is replayed ends the replay there, and is refused `away`, which names the organisation, as each other failure of the database's does.
///
/// Scenario: `acme` and `beta` hold the card 1 each, of one line, and `gamma` holds nothing; Postgres ends the session that reads `beta`'s cards; and the database is replayed.
///
/// Expected behavior:
/// - it is refused `away`, whose message says that the database cannot be reached, and that the replay ended at `beta` and says nothing of the others;
/// - its fix says to run `dev replay` again, and its details name the database alone.
#[tokio::test]
async fn a_connection_lost_in_an_organisations_replay_is_away_and_names_it() {
    let empty = three_organisations().await;
    for id in ["acme", "beta"] {
        cards_of(&empty, &organisation(id), &[(1, 0)]).await;
    }
    empty.kept(ENDS_AT_BETA).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.as_ref().ok(), None);
    let refused = answer.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Away);
    let database = details["database"].as_str().unwrap();
    assert_eq!(details, json!({ "database": database }));
    assert_eq!(
        message,
        format!(
            "The database at `{database}` cannot be reached. The replay ended at the organisation `beta`, and says nothing of the others."
        )
    );
    assert!(fix.contains("run `dev replay` again"), "{fix}");
}

/// A database that cannot be reached is `away`, and its fix says to run `dev replay` again.
///
/// Scenario: a database whose socket's folder does not exist is replayed.
///
/// Expected behavior:
/// - the refusal is `away`, whose fix names `dev replay`, and whose details name the database by its socket's folder and its name.
#[tokio::test]
async fn a_replay_whose_database_cannot_be_reached_is_away_and_offered_again() {
    let refused = replayed(NOWHERE).await.err().unwrap();

    let (code, _, fix, details) = parts(&refused);
    assert_eq!(code, Code::Away);
    assert!(fix.contains("run `dev replay` again"), "{fix}");
    assert_eq!(
        details,
        json!({"database": "/firstorder-no-such-folder/firstorder"})
    );
}
