// SPDX-License-Identifier: Apache-2.0
//! The commands of the marks on a card, of the built program, against a served program: what each does to the card's tags, its pause among them, and to its links, and what the board, and access's check before it, refuse of them.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::served;
use crate::policy::folder;
use crate::refusals::{A_PERSON, NOT_PAUSED, RESERVED_TAG};
use crate::serve::fresh;

/// Each command of the marks on a card acts on a served card as its sentence says, and the board refuses a mark that the card has already, or has not, and an unlink that says no reason.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that does not declare the tag `needs-data`, and with its first admin's first token; `card create` makes a card; `card tag` puts `needs-data` on it, twice, and `card untag` takes it off, twice; `card link` ties the card to a thing outside, and `card unlink` takes that link off it with an empty reason, and then for a reason, twice. `card show` reads the card after each step that writes.
///
/// Expected behavior:
/// - the card carries `needs-data`, plain, once tagged, and no tag once untagged; it holds the link that the link's run printed, and none once unlinked;
/// - the second tag is refused `duplicate`, exit 4, the second untag `no_tag` and the second unlink `no_link`, each exit 3, and each offers `card show` of the card first;
/// - the empty reason is refused `empty_words`, exit 6, with a fix that asks for the words;
/// - no answer to an unlink holds its reason.
#[tokio::test]
async fn each_command_of_the_marks_on_a_card_changes_a_served_card() {
    let test = fresh().await;
    let policy = folder("commands marks", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands marks", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let made =
        |said: &Value, what: &str| said["args"][what].as_str().unwrap_or_default().to_owned();
    let card = made(&commanded(&server, &create).1, "card");
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card.as_str()], more].concat();
        commanded(&server, &line)
    };
    let marks = || {
        let view = sent("show", &[]).1["result"].clone();
        json!([view["tags"], view["links"]])
    };
    let named = ["--tag", "needs-data"];

    let tagged = (sent("tag", &named), marks());
    let tagged_again = sent("tag", &named);
    let untagged = (sent("untag", &named), marks());
    let untagged_again = sent("untag", &named);
    let outside = ["--kind", "thread", "--address", "example.com/threads/1"];
    let linked = (sent("link", &outside), marks());
    let link = made(&linked.0.1, "link");
    let unlinking = |reason| ["--link", link.as_str(), "--reason", reason];
    let unsaid = sent("unlink", &unlinking(""));
    let unlinked = (sent("unlink", &unlinking("Superseded")), marks());
    let unlinked_again = sent("unlink", &unlinking("Superseded"));
    drop(server);
    test.remove().await.unwrap();

    for ((exit, said), _) in [&tagged, &untagged, &linked, &unlinked] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let carried = json!([[{"tag": "needs-data", "plain": true}], []]);
    assert_eq!(tagged.1, carried);
    assert_eq!(untagged.1, json!([[], []]));
    let target = json!({"form": "address", "locator": "example.com/threads/1"});
    let tied = json!([{"link": link, "kind": "thread", "target": target}]);
    assert_eq!(linked.1, json!([[], tied]));
    assert_eq!(unlinked.1, json!([[], []]));

    let show = format!("firstorder card show {card}");
    let code = |(exit, said): &(Option<i32>, Value)| (*exit, said["error"]["code"].clone());
    assert_eq!(code(&tagged_again), (Some(4), json!("duplicate")));
    assert_eq!(code(&untagged_again), (Some(3), json!("no_tag")));
    assert_eq!(code(&unlinked_again), (Some(3), json!("no_link")));
    for (_, said) in [&tagged_again, &untagged_again, &unlinked_again] {
        assert_eq!(said["next_actions"][0]["command"], show, "{said}");
    }
    assert_eq!(code(&unsaid), (Some(6), json!("empty_words")));
    assert_eq!(
        unsaid.1["fix"],
        "Give the words that the refusal names, and send the command again under a new key."
    );
    for (_, said) in [&unlinked.0, &unlinked_again] {
        assert!(!said.to_string().contains("Superseded"), "{said}");
    }
}

/// A card is paused and resumed by its two commands, run on the laptop of an engineer: the card says who paused it for as long as it stands so, a second pause is told to send nothing and who may resume the card, a second resume is told to send nothing, and a split of the paused card is refused until it is resumed.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with its first admin's first token, a laptop's; `card create` makes a card, which `card close` and `card reopen` bring to working; `card pause` pauses it, for a reason, twice; `card split` splits it; and `card resume` resumes it, twice. `card show` reads the card after the pause and after the resume.
///
/// Expected behavior:
/// - the first pause and the first resume exit 0;
/// - the paused card says under `paused` that whoever created it paused it, through a laptop, and its tag `paused` holds the reason; the resumed one holds neither;
/// - the second pause is refused `already_paused`, the split `held` and the second resume `not_paused`, each exit 4 and with the fix that this test holds it to; the split's offers `card show` of the card first;
/// - no answer but the card's holds the reason.
#[tokio::test]
async fn a_card_is_paused_and_resumed_by_its_two_commands() {
    let test = fresh().await;
    let policy = folder("commands pause", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands pause", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let created = commanded(&server, &create).1;
    let card = created["args"]["card"].as_str().unwrap_or_default();
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card], more].concat();
        commanded(&server, &line)
    };
    let shown = || sent("show", &[]).1["result"].clone();
    let why = ["--reason", "Swordfish"];
    let pieces = ["--pieces", r#"[{"title":"Read the export"}]"#];

    let closed = sent("close", &["--how", "answer", "--words", "Read the page."]);
    let reopened = sent("reopen", &["--reason", "The page is gone."]);
    let paused = (sent("pause", &why), shown());
    let refused = [sent("pause", &why), sent("split", &pieces)];
    let resumed = (sent("resume", &[]), shown());
    let refused = [refused.to_vec(), vec![sent("resume", &[])]].concat();
    drop(server);
    test.remove().await.unwrap();

    for (exit, said) in [&closed, &reopened, &paused.0, &resumed.0] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let (view, by) = (&paused.1, &paused.1["paused"]);
    assert_eq!(
        json!([by["by"], by["via"]]),
        json!([view["creator"], "laptop"])
    );
    let tag = json!([{ "tag": "paused", "plain": false, "reason": "Swordfish" }]);
    assert_eq!(view["tags"], tag);
    assert_eq!(
        json!([resumed.1["paused"], resumed.1["tags"]]),
        json!([null, []])
    );
    let stands = "Send nothing: the card stands paused. Since when, by whom and why stand in the refusal's `details` and on the card itself. Whoever paused it, or an agent of theirs, may resume it: a person who wants the pause to stand in their own name resumes the card and pauses it again.";
    let held = "Read the card, whose card view says under `paused` who paused it, and once it is resumed, send the command again under a new key.";
    let expected = [
        ("already_paused", stands),
        ("held", held),
        ("not_paused", NOT_PAUSED),
    ];
    for ((exit, said), (code, fix)) in refused.iter().zip(expected) {
        let met = (*exit, &said["error"]["code"], &said["fix"]);
        assert_eq!(met, (Some(4), &json!(code), &json!(fix)), "{said}");
    }
    let show = format!("firstorder card show {card}");
    assert_eq!(refused[1].1["next_actions"][0]["command"], show);
    let answers = [&paused.0.1, &refused[1].1, &resumed.0.1];
    for said in answers {
        assert!(!said.to_string().contains("Swordfish"), "{said}");
    }
}

/// A tag that the policy declares is refused to a laptop's token by access's check, whether the line puts it on a card or takes it off, in the check's own words and with a fix that leaves it to a person.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that declares the tag `quarantined`, and with its first admin's first token, a laptop's; `card create` makes a card, and `card tag` and `card untag` of it name `quarantined`; `card show` reads the card after them.
///
/// Expected behavior:
/// - each of the two is refused `person_only`, exit 4, for the permission `card.tag_guarded`, by the check's sentence, and its fix says to leave it to a person and where a person does it, and nothing of asks, with `describe` alone to run next;
/// - the card carries no tag.
#[tokio::test]
async fn a_tag_that_the_policy_declares_is_refused_to_a_laptop() {
    let test = fresh().await;
    let policy = folder("commands guarded", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands guarded", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let created = commanded(&server, &create).1;
    let card = created["args"]["card"].as_str().unwrap_or_default();

    let guarded = ["tag", "untag"]
        .map(|command| commanded(&server, &["card", command, card, "--tag", "quarantined"]));
    let shown = commanded(&server, &["card", "show", card]).1;
    drop(server);
    test.remove().await.unwrap();

    for (exit, said) in &guarded {
        let error = &said["error"];
        assert_eq!(
            (*exit, &error["code"]),
            (Some(4), &json!("person_only")),
            "{said}"
        );
        assert_eq!(error["details"]["permission"], "card.tag_guarded", "{said}");
        assert_eq!(
            error["message"],
            "Only a person may do this, never an agent: `card.tag_guarded` is a person's own act.",
            "{said}"
        );
        assert_eq!(said["fix"], A_PERSON, "{said}");
        let next = said["next_actions"].as_array().unwrap();
        let next: Vec<&Value> = next.iter().map(|action| &action["command"]).collect();
        assert_eq!(next, ["firstorder describe"], "{said}");
    }
    assert_eq!(shown["result"]["tags"], json!([]), "{shown}");
}

/// The tag `paused` is put on a card and taken off it by neither `card tag` nor `card untag`, which are told the commands that do it, though nothing of the check refuses them.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that declares the tag `paused`, and with its first admin's first token; `card create` makes a card, and `card tag` and `card untag` of it name `paused`; `card show` reads the card after them.
///
/// Expected behavior:
/// - each of the two is refused `reserved_tag`, exit 6, by a sentence and a fix that name `pause` and `resume`;
/// - the card carries no tag.
#[tokio::test]
async fn the_tag_paused_is_put_on_by_no_card_tag_and_taken_off_by_no_card_untag() {
    let test = fresh().await;
    let policy = folder("commands reserved", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands reserved", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let created = commanded(&server, &create).1;
    let card = created["args"]["card"].as_str().unwrap_or_default();

    let named = ["tag", "untag"]
        .map(|command| commanded(&server, &["card", command, card, "--tag", "paused"]));
    let shown = commanded(&server, &["card", "show", card]).1;
    drop(server);
    test.remove().await.unwrap();

    for (exit, said) in &named {
        let error = &said["error"];
        assert_eq!(
            (*exit, &error["code"]),
            (Some(6), &json!("reserved_tag")),
            "{said}"
        );
        assert_eq!(
            error["message"],
            "The tag `paused` is put on a card by `pause` and taken off it by `resume`, and no other command names it.",
            "{said}"
        );
        assert_eq!(said["fix"], RESERVED_TAG, "{said}");
    }
    assert_eq!(shown["result"]["tags"], json!([]), "{shown}");
}
