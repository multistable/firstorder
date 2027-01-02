// SPDX-License-Identifier: Apache-2.0
//! Whether a turn was ever begun, as the store on Postgres says it: held to its port's clause as the callers' database role and as the migrations', and read by the index of the starts alone.

use board_ports::suite;
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};

/// A turn was begun where the organisation's own log holds the start of one, by the row rule and by the store's own statement alike.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, which a row rule binds; and on another, run as the migrations', which none does.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, as either role.
#[tokio::test]
async fn a_turn_was_begun_where_its_organisations_log_holds_a_start() {
    for role in [DatabaseRole::Callers, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_turn_was_begun_where_its_organisations_log_holds_a_start(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// Ten thousand lines in each of two organisations' logs, `test`, which the store is bound to, and `beta`: every one about the organisation, and one in ten of `beta`'s the start of a turn.
const LINES: &str =
    "INSERT INTO events (org, seq, at, actor, via, kind, v, body, policy, prev, digest,
    salt)
SELECT org, n, timestamptz '2027-01-01', '00000000-0000-0000-0000-000000000001', 'engine',
    CASE WHEN org = 'beta' AND n % 10 = 0 THEN 'turn.started' ELSE 'policy.changed' END, 1, '{}',
    1, CASE n WHEN 1 THEN NULL ELSE sha256('') END, sha256(''), decode(md5(''), 'hex')
FROM unnest(ARRAY['test', 'beta']) org, generate_series(1, 10000) n;
ANALYZE events;";

/// Whether a turn was begun is read by the index of the starts, and no line of the log is read for it, in an organisation that began none beside one that began many.
///
/// Scenario: two organisations each keep a log of ten thousand lines, of which only the other's hold the start of a turn. The callers' database role, bound to the one with none, is asked for the plan of the store's statement, whose text is read from its description.
///
/// Expected behavior:
/// - the plan scans the index of the starts, and nothing else.
#[tokio::test]
async fn whether_a_turn_was_begun_is_read_by_the_index_of_the_starts_alone() {
    let empty = Empty::create().await.unwrap();
    empty.kept(LINES).await.unwrap();
    let mut unit = empty.bound().begin().await.unwrap();
    let plan: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "EXPLAIN (COSTS OFF) {}",
        statement()
    )))
    .bind("test")
    .fetch_all(unit.connection())
    .await
    .unwrap();
    drop(unit);
    empty.remove().await.unwrap();

    let scans: Vec<&str> = plan
        .iter()
        .filter(|line| line.contains("Scan"))
        .map(|line| line.trim_start_matches([' ', '-', '>']))
        .collect();
    assert_eq!(
        scans,
        ["Index Only Scan using events_turns_started on events"],
        "{plan:#?}"
    );
}

/// Returns the store's statement that asks whether a turn was begun, as its description holds it.
fn statement() -> String {
    let mut found = Vec::new();
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.sqlx")).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let description: serde_json::Value = serde_json::from_str(&text).unwrap();
        let statement = description["query"].as_str().unwrap().to_owned();
        if statement.contains("'turn.started'") {
            found.push(statement);
        }
    }
    assert_eq!(found.len(), 1, "{found:#?}");
    found.remove(0)
}
