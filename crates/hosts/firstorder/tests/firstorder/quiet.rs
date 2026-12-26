// SPDX-License-Identifier: Apache-2.0
//! What `serve` prints while its endpoints answer: no header's value and no body, on either stream, at any level.

use std::net::SocketAddr;

use serde_json::json;

use crate::calls::{
    CARD, First, Served, by, create, ended_token, http, pairs, read, read_in, served,
};
use crate::policy::folder;
use crate::serve::fresh;

/// The server prints no token and no words of a request, at its most talkative level, whether it answers the request or refuses it.
///
/// Scenario: the program serves on an empty test database with `RUST_LOG=trace`, and a token of the reporter's that has ended is kept; the card 1 is created by the first token with a title of marked words, read, and sent a comment of marked words; then are refused: a comment whose body is no JSON, and one whose body is JSON of another shape, each of marked words; a command whose name is a marked word; a read whose `{card}` is a marked word, and a comment to a `{card}` that is another; a read by a made-up token, and one by the ended token; reads, and comments, whose `{card}` is the made-up token, and the ended one; and reads whose `{org}` is the made-up token, the ended one, and a marked word; the program is stopped.
///
/// Expected behavior:
/// - neither stream holds the first token, the made-up one, the ended one, or any marked word;
/// - standard output holds the program's two lines, where it listens and its answer, and standard error nothing.
#[tokio::test]
async fn the_server_prints_no_token_and_no_words() {
    let test = fresh().await;
    let policy = folder("endpoints quiet", "OPS", "grace@example.com");
    let server = served(
        &test,
        &policy,
        "quiet",
        First::Token,
        &[("RUST_LOG", "trace")],
    );
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    let made_up = "fo_laptop_madeupmadeupmadeupmadeupmadeupmadeupmad";
    let ended = ended_token(&test).await;

    create(
        listen,
        &token,
        "create-1",
        CARD,
        "fo",
        "Tapirwords in the title",
    );
    read(listen, &token, CARD);
    http(
        listen,
        "POST",
        &format!("/v1/orgs/local/cards/{CARD}/comment"),
        &pairs(&by(&token, Some("comment-1"))),
        &json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Okapiwords in the comment." }).to_string(),
    );
    refused(listen, &token, &[made_up, ended.as_str()]);
    let output = {
        let Served { running, .. } = server;
        let sent = std::process::Command::new("kill")
            .args(["-TERM".to_owned(), running.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        running.output()
    };
    test.remove().await.unwrap();

    let printed = [
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    ]
    .concat();
    for secret in [
        token.as_str(),
        made_up,
        ended.as_str(),
        "Tapirwords",
        "Okapiwords",
        "Zebuwords",
        "Zorillawords",
        "Quokkawords",
        "Quaggawords",
        "Numbatwords",
        "Gerenukwords",
        "Dikdikwords",
    ] {
        assert!(!printed.contains(secret), "{printed}");
    }
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        2,
        "{printed}"
    );
    assert!(output.stderr.is_empty(), "{printed}");
}

/// Sends by `token` the requests that each endpoint refuses, each of marked words: a comment whose body is no JSON, and one whose body is JSON of another shape; a command whose name is a marked word; a read whose `{card}` is a marked word, and one whose `{org}` is; and, for each of `shown`, a read by it, one whose `{card}` it is, and one whose `{org}` it is.
fn refused(listen: SocketAddr, token: &str, shown: &[&str]) {
    let comment = format!("/v1/orgs/local/cards/{CARD}/comment");
    let keyed = |key: &str| by(token, Some(key));
    http(
        listen,
        "POST",
        &comment,
        &pairs(&keyed("comment-2")),
        "Zebuwords, and no JSON",
    );
    http(
        listen,
        "POST",
        &comment,
        &pairs(&keyed("comment-3")),
        &json!({ "Zorillawords": "Quokkawords" }).to_string(),
    );
    http(
        listen,
        "POST",
        &format!("/v1/orgs/local/cards/{CARD}/Quaggawords"),
        &pairs(&keyed("command-1")),
        "{}",
    );
    read(listen, token, "Numbatwords");
    read_in("Dikdikwords", listen, token, CARD);
    let words =
        json!({ "comment": "00000000-0000-4000-8000-0000000000c9", "body": "Words." }).to_string();
    let to = |card: &str| format!("/v1/orgs/local/cards/{card}/comment");
    http(
        listen,
        "POST",
        &to("Gerenukwords"),
        &pairs(&keyed("comment-4")),
        &words,
    );
    for (n, shown) in shown.iter().enumerate() {
        read(listen, shown, CARD);
        read(listen, token, shown);
        read_in(shown, listen, token, CARD);
        let key = format!("comment-{}", n + 5);
        http(listen, "POST", &to(shown), &pairs(&keyed(&key)), &words);
    }
}
