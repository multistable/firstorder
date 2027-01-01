// SPDX-License-Identifier: Apache-2.0
//! `dev replay`, as the built program replays the database that `FIRSTORDER_DATABASE` names and exits with the status that a caller branches on.

use std::process::Command;

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{Empty, keep_main};
use board_ports::suite::{ByHand, board, card, created_on};
use pg::TestDatabase;
use serde_json::json;
use wire::access::OrganisationId;
use wire::board::NoteAdded;
use wire::log::Event;

use crate::running::{ended, program};
use crate::schema::admitted;
use crate::serve::VARIABLE;

/// The schema of `dev replay`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/dev-replay.json");

/// The id of the one card of each organisation of [`of_two`], as an answer writes it.
const CARD: &str = "00000000-0000-0000-0000-000000000001";

/// Returns `dev replay` of the built program on the database of `empty`, named by `FIRSTORDER_DATABASE`, its output and its errors kept.
fn replay(empty: &Empty) -> Command {
    let mut command = program(&["dev", "replay"]);
    empty.hand_to(&mut command, VARIABLE);
    command
}

/// Returns the ids of the two organisations of [`of_two`].
fn acme_and_beta() -> [OrganisationId; 2] {
    ["acme", "beta"].map(|id| id.parse().unwrap())
}

/// Makes a database of the tables that a replay reads, which keeps the organisations `acme` and `beta`, each with the board `main` and the card 1 on it, of one line.
async fn of_two() -> Empty {
    let empty = Empty::create().await.unwrap();
    access_infrastructure::migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
        .kept("INSERT INTO organisations (id, made) VALUES ('acme', now()), ('beta', now())")
        .await
        .unwrap();
    for organisation in &acme_and_beta() {
        let bound = access_infrastructure::bound(empty.database().clone(), organisation);
        let store = PostgresStore::new(bound);
        keep_main(&store).await.unwrap();
        created_on(&store, &board("main"), card(1), 1, &[]).await;
    }
    empty
}

/// The program exits 0 where every card folds as kept, and 6 once one does not, so that a caller branches on the status alone; each line is one that the contract admits.
///
/// Scenario: two organisations hold one card each, of one line, and the program replays their database; then the revision that the store keeps of the first one's card is set by hand to 5, and the program replays it again.
///
/// Expected behavior:
/// - the first run exits 0, answering 2 organisations, 2 cards, 2 lines and none newer;
/// - the second exits 6, refused `drifted`, which names the card by its organisation and its id beside the same counts;
/// - each prints one line, with nothing on standard error, which the committed schema admits.
#[tokio::test]
async fn the_program_exits_0_where_every_card_folds_as_kept_and_6_where_one_drifted() {
    let empty = of_two().await;
    let [acme, _] = acme_and_beta();

    let (clean_exit, clean) = ended(&mut replay(&empty));
    let moved = ByHand::Revision(card(1), 5);
    empty.write_in(&acme, moved).await.unwrap();
    let (drifted_exit, drifted) = ended(&mut replay(&empty));
    empty.remove().await.unwrap();

    assert_eq!(clean_exit, Some(0), "{clean}");
    assert_eq!(
        clean["result"],
        json!({"organisations": 2, "cards": 2, "lines": 2, "newer": 0})
    );
    assert_eq!(drifted_exit, Some(6), "{drifted}");
    assert_eq!(drifted["error"]["code"], json!("drifted"));
    assert_eq!(
        drifted["error"]["details"],
        json!({
            "organisations": 2,
            "cards": 2,
            "lines": 2,
            "newer": 0,
            "drifted": [{"organisation": "acme", "card": CARD}],
        })
    );
    for answer in [&clean, &drifted] {
        assert!(admitted(SCHEMA, answer), "{answer}");
    }
}

/// The program exits 1 where a line does not read, and names it, and each card that drifted beside it, in one refusal that holds none of the line's words.
///
/// Scenario: two organisations hold one card each, of one line; the first one's line is spoilt by hand, to a word; the revision that the store keeps of the second one's card is set by hand to 5; and the program replays their database.
///
/// Expected behavior:
/// - it exits 1, refused `bug`, whose details name the line by its organisation, its number, its card and its kind, its log as broken there by the line's digest, and the second one's card as drifted, beside the counts, which count that card alone as folded;
/// - its one line does not hold the word, and the committed schema admits it.
#[tokio::test]
async fn the_program_exits_1_where_a_line_does_not_read_and_says_none_of_its_words() {
    let empty = of_two().await;
    let [acme, beta] = acme_and_beta();
    let spoilt = ByHand::Payload(1, "swordfish".to_owned());
    empty.write_in(&acme, spoilt).await.unwrap();
    let moved = ByHand::Revision(card(1), 5);
    empty.write_in(&beta, moved).await.unwrap();

    let (exit, answer) = ended(&mut replay(&empty));
    empty.remove().await.unwrap();

    assert_eq!(exit, Some(1), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bug"));
    assert_eq!(
        answer["error"]["details"],
        json!({
            "organisations": 2,
            "cards": 1,
            "lines": 2,
            "newer": 0,
            "drifted": [{"organisation": "beta", "card": CARD}],
            "broken": [{"organisation": "acme", "seq": 1, "how": "digest"}],
            "unread": [{"organisation": "acme", "seq": 1, "card": CARD, "kind": "card.created"}],
        })
    );
    assert!(!answer.to_string().contains("swordfish"), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
}

/// The program exits 6 where the chain of a log is broken, though every card folds as kept and every line reads, and names the log, the line and how, and none of the line's words.
///
/// Scenario: two organisations hold one card each, of one line; a card with a note is created in the second one, its lines 2 and 3, and the note's words are changed by hand to other words; and the program replays their database.
///
/// Expected behavior:
/// - its one line holds neither the words that were written nor the words that stand there now;
/// - it exits 6, refused `drifted`, whose details name the second one's log at the line 3, by its digest, beside the counts, and no card and no line;
/// - the committed schema admits it.
#[tokio::test]
async fn the_program_exits_6_where_a_chain_is_broken_and_says_none_of_the_lines_words() {
    let empty = of_two().await;
    let [_, beta] = acme_and_beta();
    let bound = access_infrastructure::bound(empty.database().clone(), &beta);
    let noted = Event::NoteAdded(NoteAdded {
        text: "swordfish".to_owned(),
        private: false,
    });
    let store = PostgresStore::new(bound);
    created_on(&store, &board("main"), card(2), 2, &[noted]).await;
    let changed = ByHand::Payload(3, json!({ "text": "haddock" }).to_string());
    empty.write_in(&beta, changed).await.unwrap();

    let (exit, answer) = ended(&mut replay(&empty));
    empty.remove().await.unwrap();

    let said = answer.to_string();
    assert!(!said.contains("swordfish"), "{said}");
    assert!(!said.contains("haddock"), "{said}");
    assert_eq!(exit, Some(6), "{answer}");
    assert_eq!(answer["error"]["code"], json!("drifted"));
    assert_eq!(
        answer["error"]["details"],
        json!({
            "organisations": 2,
            "cards": 3,
            "lines": 4,
            "newer": 0,
            "broken": [{"organisation": "beta", "seq": 3, "how": "digest"}],
        })
    );
    assert!(admitted(SCHEMA, &answer), "{answer}");
}
