// SPDX-License-Identifier: Apache-2.0
//! The folds of what marks a card: its tags, links, files, checks and proof.

use std::collections::BTreeMap;

use firstorder_board_domain::{Attempt, Card, Check, evolve};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Bytes, CheckSet, CheckState, CheckWaived, FileAttached, LinkAdded, LinkKind, LinkRemoved,
    ProofGiven, Stage, Subject, TagAdded, TagRemoved, Target,
};
use wire::log::Event;
use wire::{Open, Sample};

use super::{card, fold, later, revision};
use crate::fixtures::{ada, at, engineer, entry, grace, id, stop, turn};

/// Returns the declared tag `id`, keyed by its id.
fn tag(id: &str) -> (wire::board::TagId, TagAdded) {
    (
        id.parse().unwrap(),
        TagAdded {
            tag: id.parse().unwrap(),
            plain: false,
            reason: None,
        },
    )
}

/// Returns the plain tag `id`, keyed by its id.
fn plain(id: &str) -> (wire::board::TagId, TagAdded) {
    let (id, added) = tag(id);
    (
        id,
        TagAdded {
            plain: true,
            ..added
        },
    )
}

/// Returns the link `n` to card `target`, of `kind`.
fn link(n: u128, kind: LinkKind, target: u128) -> (wire::board::LinkId, LinkAdded) {
    (
        id(n),
        LinkAdded {
            link: id(n),
            kind,
            target: Open::Known(Target::Card(id(target))),
        },
    )
}

/// Returns the check `name` of the card in `state`, holding up landing.
fn set(name: &str, state: CheckState) -> CheckSet {
    CheckSet {
        check: name.parse().unwrap(),
        subject: Open::Known(Subject::Card),
        stages: vec![Open::Known(Stage::Landing)],
        state: Open::Known(state),
        url: Some("https://ci.example/runs/8".to_owned()),
        detail: None,
    }
}

/// `tag.added` puts the tag on the card as the line names it.
///
/// Scenario: an engineer adds the plain tag `flaky` to a card that carries `ui`.
///
/// Expected behavior:
/// - the card carries `flaky`, plain, and `ui`; at revision 2.
#[test]
fn tag_added_puts_the_tag_on_the_card() {
    let start = Card {
        tags: BTreeMap::from([tag("ui")]),
        ..card()
    };
    let (_, added) = plain("flaky");

    assert_eq!(
        fold(Some(start), &engineer(), &Event::TagAdded(added)),
        Some(Card {
            tags: BTreeMap::from([plain("flaky"), tag("ui")]),
            revision: revision(2),
            ..card()
        })
    );
}

/// `tag.removed` takes the tag off the card and leaves the others.
///
/// Scenario: an engineer removes `flaky` from a card that carries `flaky` and `ui`.
///
/// Expected behavior:
/// - the card carries `ui` alone; at revision 2.
#[test]
fn tag_removed_takes_the_tag_off_the_card() {
    let start = Card {
        tags: BTreeMap::from([plain("flaky"), tag("ui")]),
        ..card()
    };
    let removed = Event::TagRemoved(TagRemoved {
        tag: "flaky".parse().unwrap(),
        reason: None,
    });

    assert_eq!(
        fold(Some(start), &engineer(), &removed),
        Some(Card {
            tags: BTreeMap::from([tag("ui")]),
            revision: revision(2),
            ..card()
        })
    );
}

/// A card is paused by the line that puts the tag `paused` on it in effect, by its actor, through its door and at its time, until the tag is taken off; one put on plain pauses nothing.
///
/// Scenario: an engineer adds `paused` to a card in effect, and to another plain; removes it from a card that ada paused; and adds it, plain, to that card.
///
/// Expected behavior:
/// - the first card carries the tag and says that the engineer paused it, from a page and at the line's time;
/// - the second carries it, plain, and says that nobody paused it;
/// - the third carries it no more, and says so too;
/// - the fourth stands as ada paused it, since a plain tag ends no pause;
/// - each is at revision 2.
#[test]
fn a_card_is_paused_by_the_line_that_puts_the_tag_in_effect() {
    let paused = || vec![stop(&engineer(), later(), None)];
    let carrying = |tag, pauses| Card {
        tags: BTreeMap::from([tag]),
        pauses,
        ..card()
    };
    let removed = Event::TagRemoved(TagRemoved {
        tag: "paused".parse().unwrap(),
        reason: None,
    });
    let folds = [
        (
            card(),
            Event::TagAdded(tag("paused").1),
            carrying(tag("paused"), paused()),
        ),
        (
            card(),
            Event::TagAdded(plain("paused").1),
            carrying(plain("paused"), Vec::new()),
        ),
        (carrying(tag("paused"), paused()), removed, card()),
        (
            carrying(tag("paused"), paused()),
            Event::TagAdded(plain("paused").1),
            carrying(tag("paused"), paused()),
        ),
    ];

    for (start, event, then) in folds {
        assert_eq!(
            fold(Some(start), &engineer(), &event),
            Some(Card {
                revision: revision(2),
                ..then
            }),
            "{event:?}"
        );
    }
}

/// Returns the line that puts `paused` on a card in effect, for `reason`.
fn pause(reason: &str) -> Event {
    Event::TagAdded(TagAdded {
        reason: Some(reason.to_owned()),
        ..tag("paused").1
    })
}

/// A card keeps each pause of it, in their order, beside the first, whose reason its tag keeps, until the tag is taken off, which ends them all. The program's own pause is kept as a person's is.
///
/// Scenario: ada pauses a card, then grace's laptop does, and then the program by itself, an hour apart and each for a reason of its own; then the tag is taken off.
///
/// Expected behavior:
/// - once all three paused it, the card keeps ada's pause, grace's and the program's, in that order, each with its actor, its door, its time and its reason, and its tag says ada's reason;
/// - once the tag is off, no pause stands, and the card carries no tag.
#[test]
fn a_card_keeps_each_pause_beside_the_first_until_one_removal_ends_them() {
    let graces = Caller::Laptop {
        actor: grace(),
        role: PersonRole::Engineer,
    };
    let program = Caller::Platform { actor: id(70) };
    let lines = [
        (engineer(), "2026-12-19T13:00:00Z", "The brief is wrong."),
        (graces, "2026-12-19T14:00:00Z", "It writes to my table."),
        (program, "2026-12-19T15:00:00Z", "It spends too fast."),
    ];
    let paused = lines.iter().fold(card(), |card, (by, time, why)| {
        evolve(Some(card), &entry(2, by, at(time), &pause(why))).unwrap()
    });
    let removed = Event::TagRemoved(TagRemoved {
        tag: "paused".parse().unwrap(),
        reason: None,
    });

    let resumed = fold(Some(paused.clone()), &engineer(), &removed).unwrap();

    let kept = lines.map(|(by, time, why)| stop(&by, at(time), Some(why)));
    assert_eq!(paused.pauses, kept);
    let tags: Vec<Event> = paused.tags.into_values().map(Event::TagAdded).collect();
    assert_eq!(tags, [pause("The brief is wrong.")]);
    assert_eq!(
        (resumed.pauses, resumed.tags),
        (Vec::new(), BTreeMap::new())
    );
}

/// A card keeps one pause of each person, the first of theirs, whether they paused it or an agent of theirs did, and one of the program's.
///
/// Scenario: ada pauses a card at one, for a reason, and the program does; then ada's laptop pauses it at two, for another, and so does ada, and the program.
///
/// Expected behavior:
/// - the card keeps ada's first pause and the program's first, each with its own reason, and no other.
#[test]
fn a_card_keeps_one_pause_of_each_person_and_one_of_the_programs() {
    let program = Caller::Platform { actor: id(70) };
    let hers = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let firsts = [
        (engineer(), "The brief is wrong."),
        (program.clone(), "It spends too fast."),
    ];
    let start = firsts.iter().fold(card(), |card, (by, why)| {
        fold(Some(card), by, &pause(why)).unwrap()
    });

    let again = [hers, engineer(), program].iter().fold(start, |card, by| {
        let line = entry(4, by, at("2026-12-19T14:00:00Z"), &pause("It still is."));
        evolve(Some(card), &line).unwrap()
    });

    let kept = firsts.map(|(by, why)| stop(&by, later(), Some(why)));
    assert_eq!(again.pauses, kept);
}

/// `link.added` puts the link on the card under its id.
///
/// Scenario: an engineer links the card to card 101 as its duplicate.
///
/// Expected behavior:
/// - the card holds link 20, of the kind `duplicate`, to card 101; at revision 2.
#[test]
fn link_added_puts_the_link_on_the_card() {
    let (_, added) = link(20, LinkKind::duplicate(), 101);

    assert_eq!(
        fold(Some(card()), &engineer(), &Event::LinkAdded(added)),
        Some(Card {
            links: BTreeMap::from([link(20, LinkKind::duplicate(), 101)]),
            revision: revision(2),
            ..card()
        })
    );
}

/// `link.removed` takes the link of its id off the card and leaves the others.
///
/// Scenario: an engineer removes link 20 from a card that holds links 20 and 21.
///
/// Expected behavior:
/// - the card holds link 21 alone; at revision 2.
#[test]
fn link_removed_takes_the_link_off_the_card() {
    let related: LinkKind = "related".parse().unwrap();
    let start = Card {
        links: BTreeMap::from([
            link(20, LinkKind::duplicate(), 101),
            link(21, related.clone(), 102),
        ]),
        ..card()
    };
    let removed = Event::LinkRemoved(LinkRemoved {
        link: id(20),
        reason: "Not a duplicate after all.".to_owned(),
    });

    assert_eq!(
        fold(Some(start), &engineer(), &removed),
        Some(Card {
            links: BTreeMap::from([link(21, related, 102)]),
            revision: revision(2),
            ..card()
        })
    );
}

/// `file.attached` puts the file on the card under its id, with its facts.
///
/// Scenario: an engineer attaches file 40, a CSV of 120 bytes.
///
/// Expected behavior:
/// - the card holds file 40 with its name, media type, size and digest; at revision 2.
#[test]
fn file_attached_puts_the_file_on_the_card() {
    let file = FileAttached {
        file: id(40),
        name: "export.csv".to_owned(),
        media_type: "text/csv".to_owned(),
        bytes: Bytes::new(120).unwrap(),
        sha256: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".to_owned(),
    };

    assert_eq!(
        fold(
            Some(card()),
            &engineer(),
            &Event::FileAttached(file.clone())
        ),
        Some(Card {
            files: BTreeMap::from([(id(40), file)]),
            revision: revision(2),
            ..card()
        })
    );
}

/// `check.set` puts a new check on the card with the line's actor as its setter, and replaces the state of one of its subject and name, keeping its setter.
///
/// Scenario: the platform sets `ci` pending on a card with no checks; a build's turn sets `ci` passed on a card where the platform set it pending, beside `lint`.
///
/// Expected behavior:
/// - the first card holds `ci` pending, set by the platform, its setter;
/// - the second holds `ci` passed, the platform still its setter, and `lint` as it was;
/// - each is at revision 2.
#[test]
fn check_set_puts_or_replaces_the_check_and_keeps_its_setter() {
    let platform = Caller::Platform { actor: id(70) };
    let set_by = |setter, set| Check { setter, set };
    let start = Card {
        checks: vec![
            set_by(id(70), set("ci", CheckState::Pending)),
            set_by(id(50), set("lint", CheckState::Failed)),
        ],
        ..card()
    };

    assert_eq!(
        fold(
            Some(card()),
            &platform,
            &Event::CheckSet(set("ci", CheckState::Pending))
        ),
        Some(Card {
            checks: vec![set_by(id(70), set("ci", CheckState::Pending))],
            revision: revision(2),
            ..card()
        })
    );
    assert_eq!(
        fold(
            Some(start),
            &turn(Kind::Build, Attempt::Live),
            &Event::CheckSet(set("ci", CheckState::Passed))
        ),
        Some(Card {
            checks: vec![
                set_by(id(70), set("ci", CheckState::Passed)),
                set_by(id(50), set("lint", CheckState::Failed)),
            ],
            revision: revision(2),
            ..card()
        })
    );
}

/// `check.waived` puts the check of its subject and name in the state waived, keeping the rest of it; a waiver of no check on the card changes none.
///
/// Scenario: an engineer waives `lint`, which a build's turn set failed; then waives `docs`, which the card does not hold.
///
/// Expected behavior:
/// - `lint` is waived, with its stages, url and setter as they were; the card is at revision 2;
/// - the waiver of `docs` leaves the checks as they were, at revision 2.
#[test]
fn check_waived_puts_the_check_in_the_state_waived() {
    let start = Card {
        checks: vec![Check {
            setter: id(50),
            set: set("lint", CheckState::Failed),
        }],
        ..card()
    };
    let waived = |name: &str| {
        Event::CheckWaived(CheckWaived {
            check: name.parse().unwrap(),
            subject: Open::Known(Subject::Card),
            reason: "It runs in the nightly job.".to_owned(),
            cites: None,
        })
    };

    assert_eq!(
        fold(Some(start.clone()), &engineer(), &waived("lint")),
        Some(Card {
            checks: vec![Check {
                setter: id(50),
                set: set("lint", CheckState::Waived),
            }],
            revision: revision(2),
            ..card()
        })
    );
    assert_eq!(
        fold(Some(start.clone()), &engineer(), &waived("docs")),
        Some(Card {
            revision: revision(2),
            ..start
        })
    );
}

/// `proof.given` puts its entries on the card, in the place of the proof that it held, whole.
///
/// Scenario: a build's turn gives a proof of two repositories to a card with none, and then one of a single repository, whose run failed, to the card that holds the first.
///
/// Expected behavior:
/// - the first card holds the two entries, and the second the one alone; each is at revision 2.
#[test]
fn proof_given_takes_the_place_of_the_proof_before_it() {
    let build = turn(Kind::Build, Attempt::Live);
    let [two, one, _] = ProofGiven::samples().try_into().unwrap();
    let holding = |proof: &ProofGiven| Card {
        proof: Some(proof.clone()),
        ..card()
    };
    let at_two = |card| Card {
        revision: revision(2),
        ..card
    };

    assert_eq!(
        fold(Some(card()), &build, &Event::ProofGiven(two.clone())),
        Some(at_two(holding(&two)))
    );
    assert_eq!(
        fold(Some(holding(&two)), &build, &Event::ProofGiven(one.clone())),
        Some(at_two(holding(&one)))
    );
}
