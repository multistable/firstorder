// SPDX-License-Identifier: Apache-2.0
//! What a card command offers to run next once the server refused it, code by code.

use serde_json::Value;
use wire::{Code, Envelope, Refusal};

use super::{answered, recording};

/// The codes whose fix sends the caller to the card, to read what it holds or how it stands before it sends anything more.
const LOOKS: [Code; 10] = [
    Code::Stale,
    Code::Duplicate,
    Code::NoComment,
    Code::NoAsk,
    Code::NoLink,
    Code::NoTag,
    Code::NotOnCard,
    Code::AlreadySettled,
    Code::BeforeAcceptance,
    Code::NoSuchMove,
];

/// Returns the lines that `line` offers to run next, in their order, once a server refused it with `code`.
fn offered(line: &str, code: Code) -> Vec<String> {
    let refusal = Refusal::new(code, "The server's sentence.");
    let refused = Envelope::<()>::refused("card", refusal, "The server's fix.", Vec::new());
    let server = recording(vec![Ok(serde_json::to_vec(&refused).unwrap())]);
    let (_, said) = answered(line, &server);
    assert_eq!(
        said["error"]["code"],
        serde_json::to_value(code).unwrap(),
        "{line}"
    );
    let next: &Vec<Value> = said["next_actions"].as_array().unwrap();
    next.iter()
        .map(|action| action["command"].as_str().unwrap().to_owned())
        .collect()
}

/// A refusal whose fix sends the caller to the card offers `card show` of that card first, its name as one word of a shell, and never the same line, which no repeat mends.
///
/// Scenario: a move and a link of the card named `it's;ls`, which a shell would part, and a create under the key `k1`, are each refused with each code whose fix sends the caller to the card: `stale`, `duplicate`, `no_comment`, `no_ask`, `no_link`, `no_tag`, `not_on_card`, `already_settled`, `before_acceptance` and `no_such_move`.
///
/// Expected behavior:
/// - the move and the link offer `card show` of the card, between single quotes with its own quote closed, escaped and opened again, and then `describe`;
/// - the create offers `card show` of the card of the id that `k1` makes, and then `describe`.
#[test]
fn a_refusal_that_sends_its_caller_to_the_card_offers_to_show_it() {
    let quoted = r"firstorder card show 'it'\''s;ls'";
    let created = "firstorder card show 8606a6b6-44e6-8a90-b72b-d0ff8958d04a";
    let lines = [
        ("card move it's;ls working", quoted),
        (
            "card link it's;ls --kind pull --address example/widgets#12",
            quoted,
        ),
        ("card create --title Flaky", created),
    ];

    for code in LOOKS {
        for (line, show) in lines {
            assert_eq!(
                offered(line, code),
                [show, "firstorder describe"],
                "{line}: {code:?}"
            );
        }
    }
}

/// A refusal of any other code offers what it did: the same line under its key and then `describe` where a repeat may mend it, and `describe` alone where none does.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that refuses it with each code of the published language but those whose fix sends the caller to the card.
///
/// Expected behavior:
/// - `busy`, `away` and each other code that may be tried again offers the same line under `k1`, and then `describe`;
/// - each other offers `describe` alone.
#[test]
fn a_refusal_of_any_other_code_offers_the_line_again_or_describe_alone() {
    let line = "card move ABC-1 working";
    let again = "firstorder card move ABC-1 working --key k1";
    let others = Code::ALL.iter().filter(|code| !LOOKS.contains(code));
    let (mut tried, mut left) = (Vec::new(), 0);

    for code in others {
        let next = offered(line, *code);
        if code.retryable() {
            assert_eq!(next, [again, "firstorder describe"], "{code:?}");
            tried.push(*code);
        } else {
            assert_eq!(next, ["firstorder describe"], "{code:?}");
            left += 1;
        }
    }
    assert!(tried.contains(&Code::Busy) && tried.contains(&Code::Away));
    assert!(left > 0);
}
