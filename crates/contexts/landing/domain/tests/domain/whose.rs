// SPDX-License-Identifier: Apache-2.0
//! Whose a pull is, of one card: its own, by the program's pull from its branch, by hand or by an answer; and every answer, each of some pull. Its claims are in `claims`, and the pulls that are neither its own nor its claim in `strays`.

use firstorder_landing_domain::{ClaimState, Footing, Linking, Pointer, Stray, Way, Whose, whose};
use serde_json::json;
use wire::board::CardId;
use wire::landing::{BranchName, PullFound, PullState};

use crate::fixtures::{COMMIT, PROGRAM, bot, person, table};

mod claims;
mod strays;

/// The id of the card whose footing the tests give, written as its branch's name holds it.
const CARD: &str = "00000000-0000-0000-0000-00000000000c";

/// Returns the branch named `fo/team/<id>`, as the program names the branch of the card whose id is written `id`.
fn branch(id: &str) -> BranchName {
    format!("fo/team/{id}").parse().unwrap()
}

/// Returns the merged state, with the commit that the merge made.
fn merged() -> PullState {
    PullState::Merged {
        commit: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap(),
    }
}

/// Returns pull 7 of `multistable/firstorder`, open, which the program opened from the card's branch in that repository, not a draft, and whose text names no card.
fn found() -> PullFound {
    PullFound {
        pull: "multistable/firstorder#7".parse().unwrap(),
        state: PullState::Open,
        draft: false,
        latest: COMMIT.parse().unwrap(),
        branch: branch(CARD),
        fork: false,
        author: bot(PROGRAM),
        text: "Mends the reminder.".to_owned(),
    }
}

/// Returns `pull` as a person's, `ada`'s.
fn persons(pull: PullFound) -> PullFound {
    PullFound {
        author: person("ada"),
        ..pull
    }
}

/// Returns `pull` with the text `text`.
fn says(pull: PullFound, text: &str) -> PullFound {
    PullFound {
        text: text.to_owned(),
        ..pull
    }
}

/// Returns the footing of card `FO-12` for a pull: its branch is named for its id, the pull's author may write to the repository, no session of the kind `build` was at work on it there at the pull's opening, the push that made its latest commit set off no tripwire, no link of it ever held the pull, and it never asked about it.
fn footing() -> Footing {
    Footing {
        key: "FO-12".parse().unwrap(),
        branch: branch(CARD),
        may_write: true,
        ran: false,
        tripped: false,
        linking: Linking::Never,
        claim: ClaimState::Never,
    }
}

/// Returns `footing` with a session of the kind `build` at work on the card in the pull's repository at the pull's opening.
fn running(footing: Footing) -> Footing {
    Footing {
        ran: true,
        ..footing
    }
}

/// Returns whose `pull` is of the card whose footing is `footing`, where the program's login is `firstorder` and the policy names `multistable/firstorder` alone.
fn judged(pull: &PullFound, footing: &Footing) -> Whose {
    let table = table(&json!([
        {"name": "multistable/firstorder", "required": ["ci-ok"], "merge": "direct"},
    ]));
    whose(pull, footing, &PROGRAM.parse().unwrap(), &table)
}

/// The program's pull from the card's branch, opened while a session of the kind `build` was at work on the card in that repository, is the card's own, whatever its state, and whatever its text names.
///
/// Scenario: the program's pull from card `FO-12`'s branch, with a session of the kind `build` at work on the card in its repository at its opening, open, merged, and closed without merging; then open, with a card line that names another card, `FO-30`.
///
/// Expected behavior:
/// - open, merged and closed, it is the card's own, by the program;
/// - with a card line that names another card, it is still the card's own, by the program.
#[test]
fn the_programs_pull_from_the_cards_branch_opened_while_a_build_session_was_at_work_is_its_own() {
    let footing = running(footing());

    for state in [PullState::Open, merged(), PullState::Closed] {
        let pull = PullFound {
            state: state.clone(),
            ..found()
        };
        assert_eq!(judged(&pull, &footing), Whose::Own(Way::Ours), "{state:?}");
    }
    let other = says(found(), "Card: FO-30");
    assert_eq!(judged(&other, &footing), Whose::Own(Way::Ours));
}

/// A pull that a live link of the card holds is the card's own, by the way that it was linked, whoever opened it, wherever it comes from, and whatever its state.
///
/// Scenario: a person's pull from a branch that is not the card's, closed without merging, held by a live link of the card made by hand; the same held by one made by an answer to the card's claim; a person's pull from a fork, and a pull that another bot opened, each held by hand; and the program's pull from another card's branch, held by hand, with no session of the kind `build` at work.
///
/// Expected behavior:
/// - the person's pull is the card's own by hand, and by an answer;
/// - the fork's and the other bot's are its own by hand;
/// - the program's pull from another card's branch is its own by hand.
#[test]
fn a_pull_that_a_live_link_of_the_card_holds_is_its_own_by_the_way_that_it_was_linked() {
    let closed = PullFound {
        state: PullState::Closed,
        branch: "reminder".parse().unwrap(),
        ..persons(found())
    };
    let by = |way: Way| Footing {
        linking: Linking::Here(way),
        ..footing()
    };
    let fork = PullFound {
        fork: true,
        ..persons(found())
    };
    let other_bot = PullFound {
        author: bot("dependabot"),
        ..found()
    };
    let elsewhere = PullFound {
        branch: branch("00000000-0000-0000-0000-00000000001e"),
        ..found()
    };

    assert_eq!(judged(&closed, &by(Way::Hand)), Whose::Own(Way::Hand));
    assert_eq!(
        judged(&closed, &by(Way::Answered)),
        Whose::Own(Way::Answered)
    );
    assert_eq!(judged(&fork, &by(Way::Hand)), Whose::Own(Way::Hand));
    assert_eq!(judged(&other_bot, &by(Way::Hand)), Whose::Own(Way::Hand));
    assert_eq!(judged(&elsewhere, &by(Way::Hand)), Whose::Own(Way::Hand));
}

/// Every answer is given of some pull: each way of the card's own, each pointer of a claim and each reason of neither.
///
/// Scenario: one pull and footing for each answer, drawn as the tests above draw them, each answer told by a match that names every case.
///
/// Expected behavior:
/// - the answers given are the three ways, the two pointers and the eight reasons, each once.
#[test]
fn every_answer_is_given_of_some_pull() {
    let other = CardId::numbered(0x1e);
    let at = |linking: Linking, claim: ClaimState| Footing {
        linking,
        claim,
        ..footing()
    };
    let elsewhere = PullFound {
        branch: "reminder".parse().unwrap(),
        ..persons(found())
    };
    let cases = [
        (found(), running(footing())),
        (found(), at(Linking::Here(Way::Hand), ClaimState::Never)),
        (
            found(),
            at(Linking::Here(Way::Answered), ClaimState::Answered),
        ),
        (found(), footing()),
        (says(elsewhere.clone(), "Card: FO-12"), footing()),
        (
            PullFound {
                pull: "multistable/other#7".parse().unwrap(),
                ..found()
            },
            footing(),
        ),
        (found(), at(Linking::Elsewhere(other), ClaimState::Never)),
        (
            PullFound {
                fork: true,
                ..found()
            },
            footing(),
        ),
        (
            found(),
            Footing {
                tripped: true,
                ..footing()
            },
        ),
        (found(), at(Linking::Unlinked, ClaimState::Never)),
        (
            PullFound {
                state: PullState::Closed,
                ..found()
            },
            footing(),
        ),
        (
            says(elsewhere.clone(), "Card: FO-12"),
            Footing {
                may_write: false,
                ..footing()
            },
        ),
        (elsewhere, footing()),
    ];

    let mut seen: Vec<usize> = cases
        .iter()
        .map(|(pull, footing)| match judged(pull, footing) {
            Whose::Own(Way::Ours) => 0,
            Whose::Own(Way::Hand) => 1,
            Whose::Own(Way::Answered) => 2,
            Whose::Claim(Pointer::Branch) => 3,
            Whose::Claim(Pointer::Line) => 4,
            Whose::None(Stray::Unnamed) => 5,
            Whose::None(Stray::Owned(_)) => 6,
            Whose::None(Stray::OtherBranch) => 7,
            Whose::None(Stray::Tripped) => 8,
            Whose::None(Stray::Settled) => 9,
            Whose::None(Stray::Closed) => 10,
            Whose::None(Stray::Outsider) => 11,
            Whose::None(Stray::Nothing) => 12,
        })
        .collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..13).collect::<Vec<_>>());
}
