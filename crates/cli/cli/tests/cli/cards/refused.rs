// SPDX-License-Identifier: Apache-2.0
//! What a card command offers to run next once the server refused it, code by code.

use firstorder_cli::testing::next_lines;
use wire::{Code, Envelope, Refusal};

use super::{answered, recording};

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
    next_lines(&said)
        .into_iter()
        .map(ToOwned::to_owned)
        .collect()
}

/// A refusal whose fix sends the caller to the card offers `card show` of that card first, its name as one word of a shell, and never the same line, which no repeat mends.
///
/// Scenario: a move and a link of the card named `it's;ls`, which a shell would part, and a create under the key `k1`, are each refused `no_such_move`, whose fix sends the caller to the card.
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

    for (line, show) in lines {
        assert_eq!(
            offered(line, Code::NoSuchMove),
            [show, "firstorder describe"],
            "{line}"
        );
    }
}

/// A refusal of any code offers one of three: the same line under its key and then `describe`, exactly where a repeat may mend it; else `card show` of the card and then `describe`, where it sends its caller there; else `describe` alone. Which codes send a caller to the card, the server's fixes say, and the program's tests hold the two together.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that refuses it with each code of the published language.
///
/// Expected behavior:
/// - `busy`, `away` and each other code that may be tried again offers the same line under `k1`, and then `describe`;
/// - each other offers `card show ABC-1` and then `describe`, or `describe` alone, and some offer the one and some the other.
#[test]
fn a_refusal_of_any_other_code_offers_the_line_again_or_describe_alone() {
    let again = "firstorder card move ABC-1 working --key k1";
    let show = "firstorder card show ABC-1";
    let describe = "firstorder describe";
    let (mut tried, mut looked, mut left) = (Vec::new(), 0, 0);

    for code in Code::ALL {
        let next = offered("card move ABC-1 working", *code);
        if code.retryable() {
            assert_eq!(next, [again, describe], "{code:?}");
            tried.push(*code);
        } else if next.len() > 1 {
            assert_eq!(next, [show, describe], "{code:?}");
            looked += 1;
        } else {
            assert_eq!(next, [describe], "{code:?}");
            left += 1;
        }
    }
    assert!(tried.contains(&Code::Busy) && tried.contains(&Code::Away));
    assert!(looked > 0 && left > 0);
}
