// SPDX-License-Identifier: Apache-2.0
//! `serve`'s start on a database whose log holds a line that an earlier release kept without a digest.

use board_infrastructure::DIGESTS;
use board_infrastructure::testing::Empty;
use pg::TestDatabase;
use serde_json::json;
use wire::Code;

use super::{LOOPBACK, QUICK, nowhere, parts, served, serving};

/// A database whose log holds a line kept without a digest is refused as the wrong database, with why and what to do, before any context's migrations run on it.
///
/// Scenario: on an empty database, the board's migrations before the one that keeps each line with its digest are run, as an earlier release ran them, and a line about the organisation `local` is kept by hand, as such a release keeps one; the names of its tables and its history are listed. The server starts on it, and both are listed again.
///
/// Expected behavior:
/// - the server does not serve: it says nothing, and the refusal is `usage`;
/// - its message says that the log holds lines kept without a digest, and why they are given none;
/// - its fix says to name a new, empty database, where, and to begin the log again there, and that the release that kept this log still serves it;
/// - its details give the database by its host and its name;
/// - the database holds the tables that it held, none of access's or the flow's among them, and its history the migrations that it held.
#[tokio::test]
async fn a_log_kept_without_digests_is_refused_with_what_to_do_and_nothing_is_made() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(DIGESTS).await.unwrap();
    empty
        .kept(
            "INSERT INTO events (org, seq, at, actor, via, kind, v, body, policy)
            VALUES ('local', 1, now(), '00000000-0000-0000-0000-000000000009', 'engine', 'org.unknown', 1, '{}', 1)",
        )
        .await
        .unwrap();
    let before = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );

    let mut said = Vec::new();
    let ended = served(
        serving(&empty, LOOPBACK.parse().unwrap()),
        QUICK,
        nowhere(),
        || Ok(std::future::pending::<()>()),
        &mut |saying| {
            said.push(saying.clone());
            true
        },
    )
    .await;
    let after = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    empty.remove().await.unwrap();

    assert_eq!(said, []);
    let (code, message, fix, details) = parts(&ended.err().unwrap());
    assert_eq!(code, Code::Usage, "{message} {fix}");
    let database = details["database"].as_str().unwrap();
    assert_eq!(
        message,
        format!(
            "The database at `{database}` was not brought to this program's tables. Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing."
        )
    );
    assert_eq!(
        fix,
        "Name a new, empty database, in `--database` or `FIRSTORDER_DATABASE`, and begin the log again there: `serve` brings it to this program's tables as it starts. The release that kept this log still serves it."
    );
    assert_eq!(details, json!({ "database": database }));
    assert_eq!(after, before);
}
