// SPDX-License-Identifier: Apache-2.0
//! A token that the forge gives: what it is asked with, and which answer it is taken from, as law 30 of `docs/spec/landing.md` states both.

use landing_domain::ForgeRights;
use landing_ports::{Failed, ForgeTokens as _, Unminted, Unrevoked};
use outward::Does;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::{
    answers, asked_of, body, key, made_up, mint, now, reading, revoke, the_one_heard, token,
    writing,
};

/// The manifest, from which whoever runs the program registers an app.
const MANIFEST: &str = include_str!("../../../../../../../packaging/app/manifest.json");

/// Returns a success of the forge's whose body is `body`.
fn created(body: &Value) -> Does {
    answers("201 Created", "", &body.to_string())
}

/// A token is asked for in one question that names the repositories that it opens, by their numbers, and each of its rights, and it is the one that the forge answers with.
///
/// Scenario: a token of the installation 7 that opens the repositories 11 and 42 is minted with the rights to write, and then with those to read alone, and the forge answers each with a made-up token that opens just that until 13:00.
///
/// Expected behavior:
/// - each is the forge's token, which ends at 13:00;
/// - each was asked for by one `POST` to the installation's tokens, by `firstorder`, for the version `2022-11-28`, whose body in JSON holds the two numbers and each right by GitHub's name with its level, and nothing else.
#[tokio::test]
async fn a_token_is_asked_for_with_its_repositories_and_its_rights() {
    for (rights, named) in [
        (ForgeRights::Writing, writing()),
        (ForgeRights::Reading, reading()),
    ] {
        let given = created(&body(&made_up(), &named));
        let (mut server, tokens) = asked_of(vec![given], Some(key()));

        let minted = mint(&tokens, rights).await;

        assert_eq!(minted, Ok(token(&made_up())), "{rights:?}");
        let heard = the_one_heard(&mut server);
        assert_eq!(
            heard.line,
            "POST /app/installations/7/access_tokens HTTP/1.1"
        );
        for (name, value) in [
            ("user-agent", "firstorder"),
            ("x-github-api-version", "2022-11-28"),
            ("content-type", "application/json"),
        ] {
            assert_eq!(heard.headers[name], value, "{name}");
        }
        assert_eq!(
            serde_json::from_str::<Value>(&heard.body).unwrap(),
            json!({"repository_ids": [11, 42], "permissions": named}),
            "{rights:?}"
        );
    }
}

/// Each right that a token is asked with is one that the app asks for, at that level or above it, since the forge gives no token a right that the app was not given; and none is the right to read an organisation's members, which the app asks for so that the forge says whose an installation is, and for nothing else.
///
/// Scenario: a token is asked for with the rights to write, and with those to read alone; each right of the question is held to the manifest of the program's app, from which whoever runs the program registers one.
///
/// Expected behavior:
/// - the manifest asks to read the members, and no token does;
/// - each right is asked for by the manifest, at the same level, or to write where the token only reads.
#[tokio::test]
async fn each_right_that_a_token_is_asked_with_is_one_that_the_app_asks_for() {
    let manifest: Value = serde_json::from_str(MANIFEST).unwrap();
    let app = manifest["default_permissions"].as_object().unwrap();
    assert_eq!(app["members"], "read");

    for rights in [ForgeRights::Writing, ForgeRights::Reading] {
        let failed = answers("503 Service Unavailable", "", "");
        let (mut server, tokens) = asked_of(vec![failed], Some(key()));
        assert!(mint(&tokens, rights).await.is_err(), "{rights:?}");

        let asked: Value = serde_json::from_str(&the_one_heard(&mut server).body).unwrap();
        assert_eq!(asked["permissions"].get("members"), None, "{rights:?}");
        for (right, level) in asked["permissions"].as_object().unwrap() {
            let given = app.get(right).and_then(Value::as_str);
            assert!(
                given == Some("write") || given == level.as_str(),
                "{right}: a token asks for {level}, and the app for {given:?}. Add the right to `packaging/app/manifest.json`, with its row in the page beside it, or take it from the token."
            );
        }
    }
}

/// A token is taken only where the forge says that it opens the repositories that were asked for with the rights that were asked for, and nothing more and nothing less; any other is dropped, and whoever asked is told.
///
/// Scenario: a token that only reads the repositories 11 and 42 is asked for, and the forge answers with a made-up token in place of each of these: with one right more; with the right to read an organisation's members, which the app has and no token is asked with; with one right to write where reading was asked; with one right less; with no word of its rights; with one repository more; with another in place of one; with one less; with none; with no word of its repositories; and with those that were asked for and the forge's word that it opens all of them. Last it answers twice with what was asked: with its word that the token opens those selected, and with no such word.
///
/// Expected behavior:
/// - each but the last two is not as asked;
/// - the last two are taken.
#[tokio::test]
async fn a_token_that_opens_anything_but_what_was_asked_is_dropped() {
    let rights = |change: &dyn Fn(&mut Value)| {
        let mut body = body(&made_up(), &reading());
        change(&mut body["permissions"]);
        body
    };
    let without = |field: &str| {
        let mut body = body(&made_up(), &reading());
        body.as_object_mut().unwrap().remove(field);
        body
    };
    let opening = |repositories: Value| {
        let mut body = body(&made_up(), &reading());
        body["repositories"] = repositories;
        body
    };
    let planted = [
        rights(&|rights| rights["issues"] = json!("read")),
        rights(&|rights| rights["members"] = json!("read")),
        rights(&|rights| rights["contents"] = json!("write")),
        rights(&|rights| {
            rights.as_object_mut().unwrap().remove("checks");
        }),
        without("permissions"),
        opening(json!([{"id": 11}, {"id": 42}, {"id": 43}])),
        opening(json!([{"id": 11}, {"id": 43}])),
        opening(json!([{"id": 11}])),
        opening(json!([])),
        without("repositories"),
        {
            let mut all = body(&made_up(), &reading());
            all["repository_selection"] = json!("all");
            all
        },
    ];

    for (n, planted) in planted.iter().enumerate() {
        let (_server, tokens) = asked_of(vec![created(planted)], Some(key()));

        let minted = mint(&tokens, ForgeRights::Reading).await;

        assert_eq!(minted, Err(Unminted::NotAsAsked), "the answer {}", n + 1);
    }
    for (case, asked) in [
        ("those selected", body(&made_up(), &reading())),
        ("no such word", without("repository_selection")),
    ] {
        let (_server, tokens) = asked_of(vec![created(&asked)], Some(key()));

        let minted = mint(&tokens, ForgeRights::Reading).await;

        assert_eq!(minted, Ok(token(&made_up())), "{case}");
    }
}

/// A token of any length is taken whole, and revoked whole.
///
/// Scenario: the forge gives a made-up token of 40 characters, as its older form has; one of 520 with two full stops, as its form of today has; and one of 8,000. Each is minted, and then revoked, which the forge answers with 204.
///
/// Expected behavior:
/// - each token's text is the one that the forge gave, to the last character;
/// - each is revoked by a question whose bearer is that text.
#[tokio::test]
async fn a_token_of_any_length_is_taken_and_revoked_whole() {
    let older = "a".repeat(40);
    assert_eq!(made_up().len(), 520);

    for text in [older, made_up(), "e".repeat(8000)] {
        let given = created(&body(&text, &writing()));
        let gone = answers("204 No Content", "", "");
        let (mut server, tokens) = asked_of(vec![given, gone], Some(key()));

        let minted = mint(&tokens, ForgeRights::Writing).await.unwrap();
        the_one_heard(&mut server);

        assert!(minted.reveal() == text, "of {} characters", text.len());
        assert_eq!(tokens.revoke(&minted, now()).await, Ok(()));
        let heard = the_one_heard(&mut server);
        assert!(heard.bearer == text, "of {} characters", text.len());
    }
}

/// The forge has 30 seconds for the whole of an answer, and an answer is read up to 4 MiB, or to 64 KiB of a revoke, and no byte further: a longer success cannot be read, and any other longer answer is told by its status.
///
/// Scenario: a token is asked for whose answer, with spaces after it, is 4 MiB, and then a byte longer; a token that was made half an hour ago is revoked by an answer of 64 KiB, and then by one of a byte more, which is a success, then a 401 and then a 503; and each is asked of a forge that never answers, while the test's clock moves by itself.
///
/// Expected behavior:
/// - the answers within their bounds give the token and revoke it;
/// - the successes a byte longer are ones that the program cannot read;
/// - the 401 a byte longer says that the token is gone, and the 503 that the forge did not answer;
/// - the forge that never answers did not answer, and was given up after 30 seconds each time.
#[tokio::test(start_paused = true)]
async fn an_answer_is_waited_for_and_read_within_its_bounds() {
    let padded = |mut body: String, bytes: usize| {
        body.push_str(&" ".repeat(bytes - body.len()));
        body
    };
    let four = 4 * 1024 * 1024;
    let given = body(&made_up(), &reading()).to_string();

    for (bytes, expected) in [
        (four, Ok(token(&made_up()))),
        (four + 1, Err(Unminted::Failed(Failed::Unreadable))),
    ] {
        let long = answers("201 Created", "", &padded(given.clone(), bytes));
        let (_server, tokens) = asked_of(vec![long], Some(key()));
        let minted = mint(&tokens, ForgeRights::Reading).await;
        assert_eq!(minted, expected, "{bytes}");
    }
    let most = 64 * 1024;
    for (status, bytes, expected) in [
        ("200 OK", most, Ok(())),
        ("200 OK", most + 1, Err(Failed::Unreadable)),
        ("401 Unauthorized", most + 1, Ok(())),
        (
            "503 Service Unavailable",
            most + 1,
            Err(Failed::Unreachable),
        ),
    ] {
        let long = answers(status, "", &padded(String::new(), bytes));
        let (_server, tokens) = asked_of(vec![long], Some(key()));
        let revoked = revoke(&tokens).await;
        assert_eq!(
            revoked,
            expected.map_err(Unrevoked::Failed),
            "{status}, {bytes}"
        );
    }

    let silent = vec![Does::KeepsSilent, Does::KeepsSilent];
    let (_server, tokens) = asked_of(silent, Some(key()));
    let asked = Instant::now();
    assert_eq!(
        mint(&tokens, ForgeRights::Reading).await,
        Err(Unminted::Failed(Failed::Unreachable))
    );
    assert_eq!(asked.elapsed().as_secs(), 30);
    assert_eq!(
        revoke(&tokens).await,
        Err(Unrevoked::Failed(Failed::Unreachable))
    );
    assert_eq!(asked.elapsed().as_secs(), 60);
}
