// SPDX-License-Identifier: Apache-2.0
//! The commands of the marks on a card, `card tag`, `card untag`, `card pause`, `card resume` and `card unlink`: what each sends, and what each refuses before any call.

use serde_json::{Value, json};

use super::{
    RefusedLine, answered, assert_refused_before_any_call, assert_sends, first, nothing_answered,
    recording,
};

/// The id of a link on the card.
const LINK: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// Each command of the marks on a card sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for a card's words.
///
/// Scenario: a tag and an untag of `area-log`, the first under the key `k2` and at the revision 3; a pause that says nothing of why, and one for the reason `Secret`, at the revision 5; a resume that says nothing of why, and one for the reason `Secret`, under the key `k3`; and an unlink for the reason `Secret`, at the revision 4, each of the card `ABC-1`, run against a server that answers each with what a command committed. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none;
/// - each prints its card, its arguments and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_of_the_marks_on_a_card_sends_what_its_line_says() {
    let lines = [
        (
            "card tag ABC-1 --tag area-log --expect 3 --key k2".to_owned(),
            json!({"command": "tag", "args": {"tag": "area-log"}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "tag": "area-log", "expect": 3, "key": "k2"}),
        ),
        (
            "card untag --tag area-log ABC-1".to_owned(),
            json!({"command": "untag", "args": {"tag": "area-log"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "tag": "area-log", "key": "k1"}),
        ),
        (
            "card pause ABC-1".to_owned(),
            json!({"command": "pause", "args": {}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
        ),
        (
            "card pause ABC-1 --reason Secret --expect 5".to_owned(),
            json!({"command": "pause", "args": {"reason": "Secret"}}),
            ("k1", json!(5)),
            json!({"card": "ABC-1", "expect": 5, "key": "k1"}),
        ),
        (
            "card resume ABC-1".to_owned(),
            json!({"command": "resume", "args": {}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
        ),
        (
            "card resume --reason Secret ABC-1 --key k3".to_owned(),
            json!({"command": "resume", "args": {"reason": "Secret"}}),
            ("k3", Value::Null),
            json!({"card": "ABC-1", "key": "k3"}),
        ),
        (
            format!("card unlink ABC-1 --link {LINK} --reason Secret --expect 4"),
            json!({"command": "unlink", "args": {"link": LINK, "reason": "Secret"}}),
            ("k1", json!(4)),
            json!({"card": "ABC-1", "link": LINK, "expect": 4, "key": "k1"}),
        ),
    ];

    assert_sends(lines);
}

/// An unlink that nothing answered is offered again as it was typed, under the key that the run made, but for its reason, whose place a placeholder holds.
///
/// Scenario: `card unlink ABC-1` of a link, for the reason `Secret`, runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, exit 7, and its first next action is the same line with `--reason <reason>` and `--key k1`;
/// - what it prints holds `Secret` nowhere.
#[test]
fn an_unlink_that_nothing_answered_is_offered_again_without_its_reason() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        &format!("card unlink ABC-1 --link {LINK} --reason Secret"),
        &server,
    );

    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        first(&said),
        format!("firstorder card unlink ABC-1 --link {LINK} --reason <reason> --key k1")
    );
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// A line whose link or whose tag is no id is a wrong line, refused before any call, with what to give in its place.
///
/// Scenario: `card unlink ABC-1` of the link `s3cret`, which is no UUID; and `card tag ABC-1` and `card untag ABC-1`, each of the tag `s3cret:night`, of `s3cret-`, whose last is a hyphen, and of an empty one, which are no slug, each run against a server that answers nothing.
///
/// Expected behavior:
/// - the link is a wrong line, `usage`, exit 2, with its flag and `a UUID` under `argument` and `written`, by a sentence that names the flag alone and a fix that says where the card's view gives such an id;
/// - each tag is such a line too, with its flag and the form of a slug under `argument` and `written`, by a sentence and a fix that name the two;
/// - each offers `describe` alone, and holds no `s3cret`;
/// - no call is made.
#[test]
fn a_mark_that_a_line_does_not_name_is_refused_before_any_call() {
    let slug = "[a-z]([a-z0-9-]{0,61}[a-z0-9])?";
    let tag = RefusedLine::unwritten("card tag", "--tag", slug, "");
    let untag = RefusedLine::unwritten("card untag", "--tag", slug, "");

    assert_refused_before_any_call([
        (
            "card unlink ABC-1 --link s3cret --reason Moved",
            RefusedLine::unwritten(
                "card unlink",
                "--link",
                "a UUID",
                ", as `card show` of the card gives it under `links`",
            ),
        ),
        ("card tag ABC-1 --tag s3cret:night", tag.clone()),
        ("card tag ABC-1 --tag s3cret-", tag.clone()),
        ("card tag ABC-1 --tag ''", tag),
        ("card untag ABC-1 --tag s3cret:night", untag.clone()),
        ("card untag ABC-1 --tag s3cret-", untag.clone()),
        ("card untag ABC-1 --tag ''", untag),
    ]);
}
