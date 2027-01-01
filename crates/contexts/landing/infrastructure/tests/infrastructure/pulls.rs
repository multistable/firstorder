// SPDX-License-Identifier: Apache-2.0
//! GitHub's pull, planted with each value that the adapter reads apart, and with what it cannot read.

use landing_ports::Forge;
use serde_json::{Value, json};
use wire::landing::{Account, ForgeFailure, PullFound, PullState};
use wiremock::ResponseTemplate;

use crate::stand_in::{
    answer, answering, answers, forge_at, in_memory, open_body, path_of, pull, read,
};

/// Returns the recorded open pull with `change` made to it.
fn planted(change: impl FnOnce(&mut Value)) -> Value {
    let mut body = open_body();
    change(&mut body);
    body
}

/// Returns what the forge answers of the pull 1, whose answer is `answer`.
async fn one(answer: ResponseTemplate) -> Result<PullFound, ForgeFailure> {
    let server = answering(vec![(path_of(1), answer)]).await;
    read(&server, &[pull(1)]).await.remove(0)
}

/// A pull is read from the fields that tell its state, whether it is a draft, its branch's repository and its author, each apart.
///
/// Scenario: the recorded open pull is planted: as a draft; closed and not merged; closed and merged, with the commit that its merge made; with its branch in a repository of another id; with its branch's repository deleted, which GitHub writes as null; with a person as its author; and with no text, which GitHub writes as null.
///
/// Expected behavior:
/// - the draft is a draft, the closed pull is closed, and the merged one is merged with its merge's commit;
/// - the branch in another repository and the one whose repository was deleted are each a fork's;
/// - the person's pull is a person's, by their login;
/// - the pull with no text has the empty text.
#[tokio::test]
async fn each_field_that_the_adapter_reads_is_read_apart() {
    let merge = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    let draft = planted(|body| body["draft"] = json!(true));
    let closed = planted(|body| body["state"] = json!("closed"));
    let merged = planted(|body| {
        body["state"] = json!("closed");
        body["merged"] = json!(true);
        body["merge_commit_sha"] = json!(merge);
    });
    let other = planted(|body| body["head"]["repo"]["id"] = json!(7));
    let deleted = planted(|body| body["head"]["repo"] = Value::Null);
    let person = planted(|body| body["user"] = json!({"login": "ada", "type": "User"}));
    let silent = planted(|body| body["body"] = Value::Null);

    assert!(one(answer(200, &draft)).await.unwrap().draft);
    assert_eq!(
        one(answer(200, &closed)).await.unwrap().state,
        PullState::Closed
    );
    assert_eq!(
        one(answer(200, &merged)).await.unwrap().state,
        PullState::Merged {
            commit: merge.parse().unwrap()
        }
    );
    assert!(one(answer(200, &other)).await.unwrap().fork);
    assert!(one(answer(200, &deleted)).await.unwrap().fork);
    assert_eq!(
        one(answer(200, &person)).await.unwrap().author,
        Account::Person("ada".parse().unwrap())
    );
    assert_eq!(one(answer(200, &silent)).await.unwrap().text, "");
}

/// An answer that the adapter cannot read whole is unreadable, never read as a pull that it is not.
///
/// Scenario: one forge asks for a pull at a time, and the stand-in answers each 200 with the recorded open pull planted: with a state that GitHub does not write, `locked`; open and merged at once; merged with no commit of its merge; with an author of the type `Organization`; with no `draft`; with its branch's repository left out, and its text, each of which GitHub writes as null where there is none; with a latest commit that is no commit's id; and then with its text cut off halfway, and with a body that is no JSON.
///
/// Expected behavior:
/// - each is unreadable.
#[tokio::test]
async fn an_answer_that_cannot_be_read_whole_is_unreadable() {
    let whole = open_body().to_string();
    let bodies = [
        planted(|body| body["state"] = json!("locked")).to_string(),
        planted(|body| body["merged"] = json!(true)).to_string(),
        planted(|body| {
            body["state"] = json!("closed");
            body["merged"] = json!(true);
            body["merge_commit_sha"] = Value::Null;
        })
        .to_string(),
        planted(|body| body["user"]["type"] = json!("Organization")).to_string(),
        planted(|body| {
            body.as_object_mut().unwrap().remove("draft");
        })
        .to_string(),
        planted(|body| {
            body["head"].as_object_mut().unwrap().remove("repo");
        })
        .to_string(),
        planted(|body| {
            body.as_object_mut().unwrap().remove("body");
        })
        .to_string(),
        planted(|body| body["head"]["sha"] = json!("fdfb94b")).to_string(),
        whole.get(..whole.len() / 2).unwrap().to_owned(),
        "<html>a page</html>".to_owned(),
    ];

    let answers = (1..).zip(&bodies).map(|(n, body)| {
        let answer = ResponseTemplate::new(200).set_body_raw(body.clone(), "application/json");
        (path_of(n), answer)
    });
    let server = answering(answers.collect()).await;
    let forge = forge_at(&server);
    for (n, body) in (1..).zip(&bodies) {
        let answers = forge.read(&[pull(n)]).await;
        assert_eq!(answers, [Err(ForgeFailure::Unreadable)], "{body}");
    }
}

/// A redirect is followed as part of the one asking, and the pull keeps the repository and the number that it was asked by; a repository that GitHub can hold no pull of is missing, and is not asked.
///
/// Scenario: the stand-in answers the pull 1 with a redirect, 301, to the path that GitHub gives a renamed repository's pull, where it answers the recorded open pull; then the pull 1 of `multistable/first?order` is asked.
///
/// Expected behavior:
/// - the pull is found open, as the pull 1 of `multistable/firstorder`, and the stand-in was asked twice, once at each path;
/// - the pull of `multistable/first?order` is missing, and the stand-in was asked nothing more.
#[tokio::test]
async fn a_redirect_is_part_of_the_one_asking() {
    let moved = "/repositories/1501332720/pulls/1";
    let server = answering(vec![
        (
            path_of(1),
            ResponseTemplate::new(301).insert_header("location", moved),
        ),
        (moved.to_owned(), answer(200, &open_body())),
    ])
    .await;
    let odd = serde_json::from_value(json!({"repository": "multistable/first?order", "number": 1}))
        .unwrap();

    let found = read(&server, &[pull(1)]).await.remove(0).unwrap();
    let missing = read(&server, &[odd]).await;

    assert_eq!((found.pull, found.state), (pull(1), PullState::Open));
    assert_eq!(missing, [Err(ForgeFailure::Missing)]);
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

/// A redirect to another server is not followed, so that what a question carries reaches no other server, and the pull is unreadable.
///
/// Scenario: a stand-in answers the pull 1 with a redirect, 301, to the same path at another address of this machine, `127.0.0.2`, and would answer whatever is asked next, there too, with the recorded open pull.
///
/// Expected behavior:
/// - the pull is unreadable, and is not the one that the other server holds;
/// - one question was heard.
#[tokio::test]
async fn a_redirect_to_another_server_is_not_followed() {
    let elsewhere = format!("location: http://127.0.0.2{}\r\n", path_of(1));
    let (mut server, forge) = in_memory(vec![
        answers("301 Moved Permanently", &elsewhere, ""),
        answers("200 OK", "", &open_body().to_string()),
    ]);

    let found = forge.read(&[pull(1)]).await;

    assert_eq!(found, [Err(ForgeFailure::Unreadable)]);
    assert_eq!(server.heard().len(), 1);
}
