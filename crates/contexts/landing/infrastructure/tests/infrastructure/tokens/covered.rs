// SPDX-License-Identifier: Apache-2.0
//! Whether an installation covers a repository: what the forge is asked with, which answer is believed, as law 40 of `docs/spec/landing.md` states both, and the end of the token that the question is asked for with, as law 41 does.

use landing_domain::{AskedRepository, CoveredRepository, InstallationId, RepositoryId};
use landing_ports::{Failed, ForgeTokens as _, Uncovered};
use outward::Does;
use serde_json::{Value, json};
use tokio::time::Instant;
use wire::access::Unsigned;

use super::refused::{DATE, limited, refusal};
use super::{Heard, MadeUpKey, answers, asked_of, key, made_up, now, question};

/// Returns the repository that the tests ask about, as the forge says it.
fn web() -> CoveredRepository {
    CoveredRepository {
        id: RepositoryId::numbered(42),
        name: "octo-org/web".parse().unwrap(),
        default_branch: "trunk".parse().unwrap(),
        private: true,
    }
}

/// Returns the repository named `name`, as it is asked for.
pub(super) fn named(name: &str) -> AskedRepository {
    AskedRepository::Named(name.parse().unwrap())
}

/// Returns the repository of the tests, asked for by its name, and by its number.
fn both_ways() -> [AskedRepository; 2] {
    [
        named("octo-org/web"),
        AskedRepository::Numbered(RepositoryId::numbered(42)),
    ]
}

/// Returns what the forge says of the repository numbered `id` and named `name`.
fn repository(id: u64, name: &str) -> Value {
    json!({
        "id": id,
        "name": "made-up",
        "full_name": name,
        "private": true,
        "default_branch": "trunk",
    })
}

/// Returns the body of the forge's answer whose made-up token opens the repository of the tests as it was asked for, with each field of `changes` in place of its own.
pub(super) fn opening(changes: &Value) -> Value {
    let mut body = json!({
        "token": made_up(),
        "expires_at": "2026-12-31T13:00:00Z",
        "permissions": {"metadata": "read"},
        "repository_selection": "selected",
        "repositories": [repository(42, "octo-org/web")],
    });
    for (field, value) in changes.as_object().unwrap() {
        body[field] = value.clone();
    }
    body
}

/// Returns `body` without its field `field`.
fn without(field: &str, mut body: Value) -> Value {
    body.as_object_mut().unwrap().remove(field).unwrap();
    body
}

/// Returns a forge that gives a token by an answer whose body is `body`, and then ends one.
fn gives(body: &Value) -> Vec<Does> {
    vec![
        answers("201 Created", "", &body.to_string()),
        answers("204 No Content", "", ""),
    ]
}

/// Asks now whether the installation 7, on the account `octo-org`, covers `asked`, by an app whose key is `key`, of a forge that does each of `does`; and returns the answer, and each question that the forge heard.
async fn covers_by(
    key: Option<MadeUpKey>,
    does: Vec<Does>,
    asked: &AskedRepository,
) -> (Result<CoveredRepository, Uncovered>, Vec<Heard>) {
    let (mut server, tokens) = asked_of(does, key);
    let account = "octo-org".parse().unwrap();
    let answer = tokens
        .covers(InstallationId::numbered(7), &account, asked, now())
        .await;
    let heard = server.heard().iter().map(|text| question(text)).collect();
    (answer, heard)
}

/// Asks as [`covers_by`] does, by an app whose key signs.
async fn covers(
    does: Vec<Does>,
    asked: &AskedRepository,
) -> (Result<CoveredRepository, Uncovered>, Vec<Heard>) {
    covers_by(Some(key()), does, asked).await
}

/// The forge is asked for a token of that one repository, with the right to read its metadata, and of nothing else; and the repository is the one that it answers with, as it is now.
///
/// Scenario: whether an installation covers a repository is asked three times: of `octo-org/web` by its name; of the same in other letters, `Octo-Org/Web`; and of the repository 42 by its number, which the forge now calls `hexa-org/site`, and which is public, with the default branch `main`.
///
/// Expected behavior:
/// - each was asked for by one `POST` to the installation's tokens, whose body names the repository by what its owner calls it, or by its number, and the right to read the metadata, byte for byte, and nothing beside them;
/// - each answer is the repository 42 as the forge says it is: its name, its default branch and whether it is private.
#[tokio::test]
async fn one_repository_is_asked_for_with_the_right_to_read_its_metadata_alone() {
    let renamed = CoveredRepository {
        name: "hexa-org/site".parse().unwrap(),
        default_branch: "main".parse().unwrap(),
        private: false,
        ..web()
    };
    for (asked, body, expected) in [
        (
            named("octo-org/web"),
            r#"{"permissions":{"metadata":"read"},"repositories":["web"]}"#,
            web(),
        ),
        (
            named("Octo-Org/Web"),
            r#"{"permissions":{"metadata":"read"},"repositories":["Web"]}"#,
            web(),
        ),
        (
            AskedRepository::Numbered(RepositoryId::numbered(42)),
            r#"{"permissions":{"metadata":"read"},"repository_ids":[42]}"#,
            renamed,
        ),
    ] {
        let mut covered = repository(42, expected.name.as_str());
        covered["default_branch"] = json!(expected.default_branch.as_str());
        covered["private"] = json!(expected.private);
        let given = opening(&json!({"repositories": [covered]}));

        let (answer, heard) = covers(gives(&given), &asked).await;

        assert_eq!(
            heard[0].line, "POST /app/installations/7/access_tokens HTTP/1.1",
            "{asked:?}"
        );
        assert_eq!(heard[0].body, body, "{asked:?}");
        assert_eq!(answer, Ok(expected), "{asked:?}");
    }
}

/// A repository of another owner that has the name of the one that was asked for is not taken for it, since the forge takes a name without its owner.
///
/// Scenario: `octo-org/web` is asked for by its name, and the forge answers with a token that opens `hexa-org/web`, as where the account was renamed.
///
/// Expected behavior:
/// - the answer is not as asked.
#[tokio::test]
async fn another_owners_repository_of_the_same_name_is_not_believed() {
    let given = opening(&json!({"repositories": [repository(43, "hexa-org/web")]}));

    let (answer, _) = covers(gives(&given), &named("octo-org/web")).await;

    assert_eq!(answer, Err(Uncovered::NotAsAsked));
}

/// An answer whose token has any right but the one that it was asked for with is believed in nothing, even of the repository that was asked for.
///
/// Scenario: a repository is asked for by its name and by its number, and the forge answers each time with a token that opens it: with the right to read its files too; with the right to write its metadata; with the right to read its files in place of the metadata; with no right; and with no word of its rights.
///
/// Expected behavior:
/// - none of the answers is as asked.
#[tokio::test]
async fn an_answer_with_another_right_is_not_believed() {
    for asked in both_ways() {
        for given in [
            opening(&json!({"permissions": {"contents": "read", "metadata": "read"}})),
            opening(&json!({"permissions": {"metadata": "write"}})),
            opening(&json!({"permissions": {"contents": "read"}})),
            opening(&json!({"permissions": {}})),
            without("permissions", opening(&json!({}))),
        ] {
            let (answer, _) = covers(gives(&given), &asked).await;

            let rights = &given["permissions"];
            assert_eq!(answer, Err(Uncovered::NotAsAsked), "{asked:?}, {rights}");
        }
    }
}

/// An answer whose token opens another repository than the one that was asked for, or more than that one, or does not say which, is believed in nothing.
///
/// Scenario: a repository is asked for by its name and by its number, and the forge answers each time with a token that opens another one, which has another name and another number; another one that has its name, which is asked for by the number alone; the one that was asked for and one more; none; and with no word of its repositories; and then with the one that was asked for, and the forge's word that the token opens all of them, or no such word.
///
/// Expected behavior:
/// - none of the answers is as asked.
#[tokio::test]
async fn an_answer_that_opens_another_repository_or_more_is_not_believed() {
    let [by_name, by_number] = both_ways();
    let the_one = repository(42, "octo-org/web");
    let another = repository(43, "octo-org/site");
    let of_both = [
        opening(&json!({"repositories": [another]})),
        opening(&json!({"repositories": [the_one, another]})),
        opening(&json!({"repositories": []})),
        without("repositories", opening(&json!({}))),
        opening(&json!({"repository_selection": "all"})),
        without("repository_selection", opening(&json!({}))),
    ];
    let namesake = opening(&json!({"repositories": [repository(43, "octo-org/web")]}));
    let mut cases = vec![(&by_number, &namesake)];
    for given in &of_both {
        cases.extend([(&by_name, given), (&by_number, given)]);
    }

    for (n, (asked, given)) in cases.into_iter().enumerate() {
        let (answer, _) = covers(gives(given), asked).await;

        assert_eq!(answer, Err(Uncovered::NotAsAsked), "{asked:?}, answer {n}");
    }
}

/// The token that the forge gives is ended by one question that it asks by itself, whether or not the answer is believed.
///
/// Scenario: a repository is asked for by its name and by its number, and the forge gives a made-up token each time: one that opens what was asked for; one with the right to write files beside it; one that opens every repository; one that opens another owner's of the same name; one that says nothing of what it opens, nor of when it ends; and one of a repository with no default branch, which does not read.
///
/// Expected behavior:
/// - each time the forge heard two questions, and the second was a `DELETE` of the installation's token whose bearer is the token that it gave.
#[tokio::test]
async fn the_token_of_the_question_is_ended_whatever_its_answer_says() {
    let unread = without("default_branch", repository(42, "octo-org/web"));
    let silent = json!({"token": made_up()});
    for asked in both_ways() {
        for (case, given) in [
            ("as asked", opening(&json!({}))),
            (
                "another right",
                opening(&json!({"permissions": {"contents": "write", "metadata": "read"}})),
            ),
            (
                "every repository",
                opening(&json!({"repository_selection": "all"})),
            ),
            (
                "another owner's",
                opening(&json!({"repositories": [repository(43, "hexa-org/web")]})),
            ),
            ("not said", silent.clone()),
            ("unread", opening(&json!({"repositories": [unread]}))),
        ] {
            let (_, heard) = covers(gives(&given), &asked).await;

            let lines: Vec<&str> = heard.iter().map(|one| one.line.as_str()).collect();
            assert_eq!(
                lines,
                [
                    "POST /app/installations/7/access_tokens HTTP/1.1",
                    "DELETE /installation/token HTTP/1.1"
                ],
                "{case}, {asked:?}"
            );
            let ended = heard[1].bearer == made_up();
            assert!(ended, "{case}, {asked:?}: another token was ended");
        }
    }
}

/// What the forge said of the repository stands where it does not end the token, and it is not asked to end it again.
///
/// Scenario: the forge says that a repository is covered, and then answers the question that ends the token in turn: 401, as of a token that it does not know yet; 403; 404; 429 with a date; 503; and not at all, while the test's clock moves by itself.
///
/// Expected behavior:
/// - each time the answer is the repository;
/// - each time the forge heard two questions, and it was given up after 30 seconds where it did not answer.
#[tokio::test(start_paused = true)]
async fn the_answer_stands_where_its_token_is_not_ended() {
    let [asked, _] = both_ways();
    let started = Instant::now();
    for (case, planted) in [
        ("401", refusal("401 Unauthorized", "")),
        ("403", refusal("403 Forbidden", "")),
        ("404", refusal("404 Not Found", "")),
        ("429", refusal("429 Too Many Requests", DATE)),
        ("503", refusal("503 Service Unavailable", "")),
        ("no answer", Does::KeepsSilent),
    ] {
        let mut does = gives(&opening(&json!({})));
        does[1] = planted;

        let (answer, heard) = covers(does, &asked).await;

        assert_eq!(answer, Ok(web()), "{case}");
        assert_eq!(heard.len(), 2, "{case}");
    }
    assert_eq!(started.elapsed().as_secs(), 30);
}

/// Returns answers of the forge that say what a token opens, as it was asked for, and give no token that reads, each by what it gives in the place of one.
fn with_no_token() -> [(&'static str, String); 6] {
    let token = |token: Value| opening(&json!({"token": token})).to_string();
    let twice = token(json!("made-up")).replacen('{', r#"{"token":"made-up-too","#, 1);
    [
        (
            "no token",
            without("token", opening(&json!({}))).to_string(),
        ),
        ("null", token(Value::Null)),
        ("a number", token(json!(7))),
        ("two tokens", twice),
        ("empty", token(json!(""))),
        ("a line's end", token(json!("made\nup"))),
    ]
}

/// Each answer of the forge that gives no token, or none that reads, is the reason that it states: that the repository is not covered, that the forge does not let the app use the installation, or that the forge itself failed, a limit among it; and the forge is asked no second time.
///
/// Scenario: a repository is asked for, and the forge answers each in turn: 422; 403, as for an installation that is suspended; 404, as for one that was taken away; 403 with a date and `retry-after: 30`; 403 with a date, whose sentence says a rate limit; 429 with a date; 401; 503; 302 to another address; and 201 with a body that is no JSON. Then it answers 201 with a body that says that a token opens what was asked for, and gives no token; null for one; a number; two of them; an empty one; and one that holds a line's end.
///
/// Expected behavior:
/// - 422 says that the repository is not covered;
/// - the first 403 and the 404 say that the forge does not let the app use the installation;
/// - the second 403 is a limit until 30 seconds after the date, and the third and the 429 are one until a minute after it, and neither says anything of the installation;
/// - 401 is a refused proof, 503 a forge that did not answer, and each of the rest an answer that the program cannot read;
/// - each was one question.
#[tokio::test]
async fn each_answer_that_gives_no_repository_is_its_reason() {
    let [asked, _] = both_ways();
    let retried = format!("{DATE}retry-after: 30\r\n");
    let limit = json!({"message": "API rate limit exceeded for installation ID 7."}).to_string();
    let unreadable = Uncovered::Failed(Failed::Unreadable);
    let tokenless =
        with_no_token().map(|(case, body)| (case, answers("201 Created", "", &body), unreadable));
    let cases = [
        (
            "422",
            refusal("422 Unprocessable Entity", ""),
            Uncovered::NotCovered,
        ),
        (
            "403",
            refusal("403 Forbidden", ""),
            Uncovered::InstallationRefused,
        ),
        (
            "404",
            refusal("404 Not Found", ""),
            Uncovered::InstallationRefused,
        ),
        (
            "403 with retry-after",
            refusal("403 Forbidden", &retried),
            Uncovered::Failed(limited(30)),
        ),
        (
            "403 that says a limit",
            answers("403 Forbidden", DATE, &limit),
            Uncovered::Failed(limited(60)),
        ),
        (
            "429",
            refusal("429 Too Many Requests", DATE),
            Uncovered::Failed(limited(60)),
        ),
        (
            "401",
            refusal("401 Unauthorized", ""),
            Uncovered::Failed(Failed::Refused),
        ),
        (
            "503",
            refusal("503 Service Unavailable", ""),
            Uncovered::Failed(Failed::Unreachable),
        ),
        (
            "302",
            refusal("302 Found", "location: http://127.0.0.1/elsewhere\r\n"),
            unreadable,
        ),
        ("no JSON", answers("201 Created", "", "made up"), unreadable),
    ];
    for (case, planted, expected) in cases.into_iter().chain(tokenless) {
        let (answer, heard) = covers(vec![planted], &asked).await;

        assert_eq!(answer, Err(expected), "{case}");
        assert_eq!(heard.len(), 1, "{case}");
    }
}

/// What the program cannot ask the forge, or need not, it does not ask.
///
/// Scenario: a repository is asked for by a program that was given no key of the app, and by one whose key makes no signature; and then `hexa-org/web` is asked for of the installation on the account `octo-org`, which may hold a repository of that name itself. The forge would answer each.
///
/// Expected behavior:
/// - the first says that the program has no key, and the second that no proof was signed;
/// - the third is not covered;
/// - the forge heard no question.
#[tokio::test]
async fn what_cannot_be_asked_asks_the_forge_nothing() {
    let [asked, _] = both_ways();
    let another = named("hexa-org/web");
    let signs_nothing = MadeUpKey::making(Err(Unsigned));
    for (case, key, asked, expected) in [
        ("no key", None, &asked, Uncovered::NoKey),
        (
            "no signature",
            Some(signs_nothing),
            &asked,
            Uncovered::Unsigned,
        ),
        (
            "another account's",
            Some(key()),
            &another,
            Uncovered::NotCovered,
        ),
    ] {
        let does = gives(&opening(&json!({})));

        let (answer, heard) = covers_by(key, does, asked).await;

        assert_eq!(answer, Err(expected), "{case}");
        assert_eq!(heard.len(), 0, "{case}");
    }
}
