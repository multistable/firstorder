// SPDX-License-Identifier: Apache-2.0
//! `doctor --replay`, as the built program replays the database that `FIRSTORDER_DATABASE` names and exits with the status that a caller branches on.

use std::process::{Command, Stdio};

use board_infrastructure::testing::Empty;
use board_ports::Store;
use board_ports::suite::{board, card, created};
use serde_json::{Value, json};

use crate::serve::{VARIABLE, ended};

/// The schema of `doctor --replay`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/doctor-replay.json");

/// Returns `doctor --replay` of the built program on the database of `empty`, named by `FIRSTORDER_DATABASE`, its output and its errors kept.
fn doctor(empty: &Empty) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(["doctor", "--replay"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    empty.hand_to(&mut command, VARIABLE);
    command
}

/// Returns whether the committed schema of `doctor --replay` admits `answer`, or none where the schema is not one.
fn admitted(answer: &Value) -> Option<bool> {
    let schema: Value = serde_json::from_str(SCHEMA).ok()?;
    Some(jsonschema::validator_for(&schema).ok()?.is_valid(answer))
}

/// The program exits 0 where every card folds as kept, and 6 once one does not, so that a caller branches on the status alone; each line is one that the contract admits.
///
/// Scenario: one card is created on a database of the board's shape, and the program replays it; then the revision that the store keeps of the card is set by hand to 5, and the program replays it again.
///
/// Expected behavior:
/// - the first run exits 0, answering 1 card, 1 line and none newer;
/// - the second exits 6, refused `drifted`, which names the card by its id beside the same counts;
/// - each prints one line, with nothing on standard error, which the committed schema admits.
#[tokio::test]
async fn the_program_exits_0_where_every_card_folds_as_kept_and_6_where_one_drifted() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("INSERT INTO boards (id, next_number) VALUES ('main', 1)")
        .await
        .unwrap();
    let store = empty.store();
    let main = board("main");
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock_board(unit, &main).await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store
        .append(unit, &[created(card(1), &main, 1)])
        .await
        .unwrap();
    store.finish(unit).await.unwrap();

    let (clean_exit, clean) = ended(&mut doctor(&empty));
    empty
        .kept("UPDATE cards SET revision = 5 WHERE id = '00000000-0000-0000-0000-000000000001'")
        .await
        .unwrap();
    let (drifted_exit, drifted) = ended(&mut doctor(&empty));
    empty.remove().await.unwrap();

    assert_eq!(clean_exit, Some(0), "{clean}");
    assert_eq!(clean["result"], json!({"cards": 1, "lines": 1, "newer": 0}));
    assert_eq!(drifted_exit, Some(6), "{drifted}");
    assert_eq!(drifted["error"]["code"], json!("drifted"));
    assert_eq!(
        drifted["error"]["details"],
        json!({"cards": 1, "lines": 1, "newer": 0, "drifted": ["00000000-0000-0000-0000-000000000001"]})
    );
    for answer in [&clean, &drifted] {
        assert_eq!(admitted(answer), Some(true), "{answer}");
    }
}
