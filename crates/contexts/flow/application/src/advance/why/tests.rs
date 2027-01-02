// SPDX-License-Identifier: Apache-2.0
//! What is told of an attempt, as it is published: what hides in the words of its turn, and that one who is not shown them is told nothing of that.

use board_application::Words;
use flow_domain::{Attempt, KeptDoing, Reported, Told};
use wire::Time;
use wire::access::Kind;
use wire::board::CardId;
use wire::flow::{AttemptIs, AttemptNumber, AttemptRef, AttemptTold, Doing, DoingTold, TurnNumber};

use super::published;

/// That what a turn does hides something is told beside it; and one who is not shown the words is told neither them nor what they hide, and nothing that says so.
///
/// Scenario: an attempt reported that its turn reads the code, in words that hold a tag character that no screen draws. What is told of it is published for one who is shown the words, for one who is shown the same words without that character, and for one who is not shown the first.
///
/// Expected behavior:
/// - the first is told the words as they were reported, their hidden character among them, and that they hide something;
/// - the second is told the words, and that they hide nothing;
/// - the third is told of the attempt all that the first is, but nothing that its turn does.
#[test]
fn what_hides_in_what_a_turn_does_is_told_beside_it() {
    let at: Time = serde_json::from_str(r#""2026-12-20T10:00:00Z""#).unwrap();
    let told = |says: &str| Told {
        attempt: AttemptRef {
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
        },
        is: Attempt::Started,
        kind: Some(Kind::Build),
        reported: Some(Reported {
            at,
            doing: Some(KeptDoing {
                says: Doing::try_from(says.to_owned()).unwrap(),
                since: at,
            }),
        }),
        silent_at: Some(at),
    };
    let (hiding, plain) = ("Reading the code.\u{e0041}", "Reading the code.");

    let published = [
        published(told(hiding), Words::Shown),
        published(told(plain), Words::Shown),
        published(told(hiding), Words::Withheld),
    ];

    let started = |doing| AttemptTold {
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
        is: AttemptIs::Started.into(),
        reported_at: Some(at),
        silent_at: Some(at),
        doing,
    };
    let does = |says: &str, says_hides| {
        started(Some(DoingTold {
            says: says.to_owned(),
            says_hides,
            since: at,
        }))
    };
    assert_eq!(
        published,
        [does(hiding, true), does(plain, false), started(None)]
    );
}
