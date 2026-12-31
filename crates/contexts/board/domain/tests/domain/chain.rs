// SPDX-License-Identifier: Apache-2.0
//! The chain of the log: what is found in a run of lines, the three of `chain.txt` as they are, and then changed, taken out, put in another order or blanked. The text and the digest of one line are held in `text`.

#[cfg(test)]
mod text;

use std::collections::BTreeSet;
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::LazyLock;

use firstorder_board_domain::chain::{
    Broken, ChainedLine, How, KeptLine, LineDigest, Salt, Tip, Whole, digest, verify, verify_head,
};
use wire::access::OrganisationId;
use wire::board::{PolicyNumber, Seq, Spot};

use crate::fixtures::id;

/// The organisation whose log the examples open.
static ACME: LazyLock<OrganisationId> = LazyLock::new(|| "acme".parse().unwrap());

/// Another organisation.
static OTHER: LazyLock<OrganisationId> = LazyLock::new(|| "other".parse().unwrap());

/// The payload of the first example as a store keeps it: its names in the order in which the program writes them.
const CREATED: &str = r#"{"id":"00000000-0000-0000-0000-000000000064","board":"main","number":1,"title":"Export the log","body":"","priority":0,"reporter":"00000000-0000-0000-0000-000000000003","holder":"no_one","role":"intake","channel":"direct","owner":"00000000-0000-0000-0000-000000000003"}"#;

/// The payload of the second, with spaces, a character written as itself and others as escapes, some of which the canonical text writes otherwise.
const COMMENTED: &str = r#"{"comment": "00000000-0000-0000-0000-000000000012", "to": "everyone", "private": false, "body": "\u00c0 \"3 %\"\n\tof C:\\logs\/new \u0007\u001F caf\u00e9 → \ud83d\ude00"}"#;

/// The payload of the third, of a kind that this program does not know: the greatest and the least number, an object in a list, and what is empty.
const UNKNOWN: &str = r#"{"seats":9007199254740991,"below":-9007199254740991,"groups":[{"name":"b","id":0},null,true,[],{}],"Name":"","name":"acme"}"#;

/// Returns the line's number `n`.
fn seq(n: u64) -> Seq {
    Seq::new(n).unwrap()
}

/// Returns the number of the policy `n`.
fn policy(n: u32) -> PolicyNumber {
    PolicyNumber::new(NonZeroU32::new(n).unwrap())
}

/// Returns the spot of the examples' card at `revision`.
fn spot(revision: u32) -> Spot {
    Spot {
        card: id(100),
        revision: NonZeroU32::new(revision).unwrap(),
    }
}

/// Returns the salt whose bytes count on from `first`.
fn salt(first: u8) -> Salt {
    Salt(std::array::from_fn(|index| {
        first + u8::try_from(index).unwrap()
    }))
}

/// Returns the three examples as a store keeps them.
fn kept() -> [KeptLine<'static>; 3] {
    let created = KeptLine {
        organisation: &ACME,
        seq: seq(1),
        spot: Some(spot(1)),
        at_micros: 1_797_681_600_000_000,
        actor: id(3),
        via: "page",
        kind: "card.created",
        v: NonZeroU16::MIN,
        payload: CREATED,
        policy: policy(1),
        cause: None,
        salt: salt(0x00),
    };
    let commented = KeptLine {
        seq: seq(2),
        spot: Some(spot(2)),
        at_micros: 1_797_681_601_123_456,
        actor: id(1),
        via: "laptop",
        kind: "comment.added",
        payload: COMMENTED,
        salt: salt(0x10),
        ..created
    };
    let unknown = KeptLine {
        seq: seq(3),
        spot: None,
        at_micros: 1_797_681_602_500_000,
        actor: id(0x00ab_cdef),
        via: "engine",
        kind: "organisation.weighed",
        v: NonZeroU16::new(2).unwrap(),
        payload: UNKNOWN,
        policy: policy(2),
        cause: Some(seq(2)),
        salt: salt(0xf0),
        ..created
    };
    [created, commented, unknown]
}

/// Returns each example's canonical text and its digest, as `chain.txt` holds them.
fn written() -> [(&'static str, LineDigest); 3] {
    let mut lines = include_str!("chain.txt")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let examples = std::array::from_fn(|_| {
        let text = lines.next().unwrap();
        (text, LineDigest::read(lines.next().unwrap()).unwrap())
    });
    assert_eq!(lines.next(), None);
    examples
}

/// Returns the three examples as a chain, with the digests of `chain.txt`.
fn run() -> [ChainedLine<'static>; 3] {
    let [created, commented, unknown] = kept();
    let [first, second, third] = written().map(|(_, digest)| digest);
    let chained = |line, prev, digest| ChainedLine { line, prev, digest };
    [
        chained(created, None, first.clone()),
        chained(commented, Some(first), second.clone()),
        chained(unknown, Some(second), third),
    ]
}

/// Returns the tip that `line` is, where it is the last.
fn tip(line: &ChainedLine<'_>) -> Tip {
    Tip {
        seq: line.line.seq,
        digest: line.digest.clone(),
    }
}

/// Returns what is said of a run that holds up to `line`, of which `redacted` lines were redacted.
fn whole(line: &ChainedLine<'_>, redacted: usize) -> Whole {
    Whole {
        tip: Some(tip(line)),
        redacted,
    }
}

/// Returns what is said of a run whose line `n` is the first that does not hold.
fn broken(n: u64, how: How) -> Broken {
    Broken { seq: seq(n), how }
}

/// A change of one value of a line.
type Change = fn(&mut KeptLine<'static>);

/// Returns the second example with each value that its digest covers changed alone, by the value's name in the canonical text, `prev` left out.
fn changed() -> [(&'static str, KeptLine<'static>); 13] {
    let changes: [(&str, Change); 13] = [
        ("organisation", |line| line.organisation = &OTHER),
        ("seq", |line| line.seq = seq(4)),
        ("card", |line| {
            line.spot = line.spot.map(|spot| Spot {
                card: id(101),
                ..spot
            });
        }),
        ("revision", |line| line.spot = Some(spot(3))),
        ("at_micros", |line| line.at_micros += 1),
        ("actor", |line| line.actor = id(3)),
        ("via", |line| line.via = "cli"),
        ("kind", |line| line.kind = "comment.edited"),
        ("v", |line| line.v = NonZeroU16::new(2).unwrap()),
        ("payload", |line| line.payload = r#"{"body":""}"#),
        ("policy", |line| line.policy = policy(2)),
        ("cause", |line| line.cause = Some(seq(1))),
        ("salt", |line| line.salt = salt(0x11)),
    ];
    changes.map(|(name, change)| {
        let mut line = kept()[1];
        change(&mut line);
        (name, line)
    })
}

/// A line changed after it was written is found at its own number, whichever of its values was changed.
///
/// Scenario: the three examples, the second with each covered value changed alone and its digests left as they were; then with its own digest changed; and then with a payload that has no canonical text.
///
/// Expected behavior:
/// - a changed number is found as a number out of its order, at the number that the line now carries;
/// - each other change is found at line 2, whose digest is not that of what it says.
#[test]
fn a_line_changed_after_it_was_written_is_found() {
    let [first, second, third] = run();
    let judged = |second| {
        verify(
            None,
            &[first.clone(), second, third.clone()],
            &BTreeSet::new(),
        )
    };

    for (value, line) in changed() {
        let expected = if value == "seq" {
            Err(broken(4, How::Number))
        } else {
            Err(broken(2, How::Digest))
        };
        let changed = ChainedLine {
            line,
            ..second.clone()
        };
        assert_eq!(judged(changed), expected, "{value}");
    }
    let other_digest = ChainedLine {
        digest: third.digest.clone(),
        ..second.clone()
    };
    assert_eq!(judged(other_digest), Err(broken(2, How::Digest)));
    let fraction = KeptLine {
        payload: "0.5",
        ..second.line
    };
    let with_none = ChainedLine {
        line: fraction,
        ..second.clone()
    };
    assert_eq!(judged(with_none), Err(broken(2, How::Digest)));
}

/// A line changed and given the digest of what it now says is found at the line after it.
///
/// Scenario: the three examples, the second with other words and the digest that fits them.
///
/// Expected behavior:
/// - line 3 does not hold, since the digest that it carries is not line 2's.
#[test]
fn a_line_given_a_digest_that_fits_its_change_is_found_at_the_next() {
    let [first, mut second, third] = run();
    second.line.payload = r#"{"body":""}"#;
    second.digest = digest(&second.line, second.prev.as_ref()).unwrap();

    assert_eq!(
        verify(None, &[first, second, third], &BTreeSet::new()),
        Err(broken(3, How::Prev))
    );
}

/// The digest that a line carries of the line before it is that line's, and an organisation's first line alone carries none.
///
/// Scenario: the first example carrying a digest of a line before it, and the second carrying none, or the third's.
///
/// Expected behavior:
/// - each is the first line that does not hold, for what it carries of the line before.
#[test]
fn a_line_carries_the_digest_of_the_line_before_and_the_first_none() {
    let [first, second, third] = run();
    let carrying = |line: &ChainedLine<'static>, prev| ChainedLine {
        prev,
        ..line.clone()
    };
    let none = BTreeSet::new();

    let opening = carrying(&first, Some(third.digest.clone()));
    assert_eq!(verify(None, &[opening], &none), Err(broken(1, How::Prev)));
    for prev in [None, Some(third.digest.clone())] {
        let following = carrying(&second, prev);
        assert_eq!(
            verify(None, &[first.clone(), following], &none),
            Err(broken(2, How::Prev))
        );
    }
}

/// A line that is missing, written twice or out of its order is found by its number.
///
/// Scenario: runs of the three examples: without the second; without the first; the second twice; and the second and the third the other way round.
///
/// Expected behavior:
/// - each stops at the first line whose number is not the one after the line before it, or 1 where it starts the log.
#[test]
fn a_line_missing_repeated_or_out_of_order_is_found() {
    let [first, second, third] = run();
    let runs = [
        (vec![first.clone(), third.clone()], 3),
        (vec![second.clone(), third.clone()], 2),
        (vec![first.clone(), second.clone(), second.clone()], 2),
        (vec![first, third, second], 3),
    ];

    for (run, at) in runs {
        assert_eq!(
            verify(None, &run, &BTreeSet::new()),
            Err(broken(at, How::Number))
        );
    }
}

/// The last line taken out is not seen by the run, whose tip shows it to whoever kept the log's tip elsewhere.
///
/// Scenario: the three examples without the last, beside the tip of the three.
///
/// Expected behavior:
/// - the run holds, up to line 2;
/// - its tip is not the one that was kept.
#[test]
fn a_last_line_taken_out_is_seen_by_the_tip_alone() {
    let [first, second, third] = run();
    let kept_elsewhere = tip(&third);

    let judged = verify(None, &[first, second.clone()], &BTreeSet::new());

    assert_eq!(judged, Ok(whole(&second, 0)));
    assert_ne!(judged.unwrap().tip, Some(kept_elsewhere));
}

/// A log's head is held to the tip that its lines reach: where the two differ, the chain is broken at the first number that only one of them reaches, whichever it is.
///
/// Scenario: the tip of the line 2, and none, as of a log with no line, are each held to the heads 1, 2, 3 and 9, and to none.
///
/// Expected behavior:
/// - the tip 2 holds with the head 2, and no tip with no head;
/// - the tip 2 is broken at 3 with the heads 3 and 9, at 2 with the head 1, and at 1 with none;
/// - no tip is broken at 1 with each head.
#[test]
fn a_head_that_is_not_the_tips_number_is_broken_where_the_two_part() {
    let [_, second, _] = run();
    let two = tip(&second);
    let judged = |tip: Option<&Tip>| {
        [Some(1), Some(2), Some(3), Some(9), None].map(|head| verify_head(tip, head.map(seq)))
    };
    let at = |n| Some(broken(n, How::Head));

    assert_eq!(judged(Some(&two)), [at(2), None, at(3), at(3), at(1)]);
    assert_eq!(judged(None), [at(1), at(1), at(1), at(1), None]);
}

/// A log is judged a part at a time, each part from the tip that the one before it reached.
///
/// Scenario: the three examples cut in two at each place, the empty part among them; then the second and third from a tip of the first's number with another digest; and no line from no tip.
///
/// Expected behavior:
/// - at each cut the second part reaches the tip that the three reach together;
/// - from the other digest, line 2 does not hold for what it carries of the line before;
/// - a log with no line holds, and has no tip.
#[test]
fn a_log_is_judged_a_part_at_a_time() {
    let run = run();
    let none = BTreeSet::new();

    for cut in 0..=run.len() {
        let (before, after) = run.split_at(cut);
        let reached = verify(None, before, &none).unwrap().tip;
        assert_eq!(
            verify(reached, after, &none),
            Ok(whole(&run[2], 0)),
            "{cut}"
        );
    }
    let other = Tip {
        seq: seq(1),
        digest: run[2].digest.clone(),
    };
    assert_eq!(
        verify(Some(other), &run[1..], &none),
        Err(broken(2, How::Prev))
    );
    let empty = Whole {
        tip: None,
        redacted: 0,
    };
    assert_eq!(verify(None, &[], &none), Ok(empty));
}

/// A redacted line holds by its number and the digests that it carries, and is counted; a line blanked that nobody named as redacted is found.
///
/// Scenario: the three examples, the second with its words and its salt blanked by hand and its digests left, since no command redacts yet. The run is judged with line 2 named as redacted, with line 9 beside it, which is not in the run, and with none named; then, with it named, the blanked line carries another digest of the line before, or is given another number, or the third is changed.
///
/// Expected behavior:
/// - with line 2 named, the run holds up to line 3 and one line is counted as redacted, whether line 9 is named or not;
/// - with none named, line 2 does not hold, for its digest;
/// - the blanked line with another digest of the line before does not hold, for that digest;
/// - the blanked line with another number does not hold, for its number;
/// - the third, changed, does not hold, for its digest.
#[test]
fn a_redacted_line_holds_by_its_place_alone_and_is_counted() {
    let [first, second, third] = run();
    let mut blanked = second;
    blanked.line.payload = r#"{"comment":"00000000-0000-0000-0000-000000000012","to":"everyone","private":false,"body":""}"#;
    blanked.line.salt = Salt([0; 16]);
    let judged = |second: &ChainedLine<'static>, third: &ChainedLine<'static>, redacted: &[u64]| {
        let redacted = redacted.iter().copied().map(seq).collect();
        verify(
            None,
            &[first.clone(), second.clone(), third.clone()],
            &redacted,
        )
    };

    assert_eq!(judged(&blanked, &third, &[2]), Ok(whole(&third, 1)));
    assert_eq!(judged(&blanked, &third, &[2, 9]), Ok(whole(&third, 1)));
    assert_eq!(judged(&blanked, &third, &[]), Err(broken(2, How::Digest)));
    let mut moved = blanked.clone();
    moved.prev = Some(third.digest.clone());
    assert_eq!(judged(&moved, &third, &[2]), Err(broken(2, How::Prev)));
    let mut numbered = blanked.clone();
    numbered.line.seq = seq(4);
    assert_eq!(judged(&numbered, &third, &[4]), Err(broken(4, How::Number)));
    let mut changed = third.clone();
    changed.line.via = "page";
    assert_eq!(
        judged(&blanked, &changed, &[2]),
        Err(broken(3, How::Digest))
    );
}
