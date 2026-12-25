// SPDX-License-Identifier: Apache-2.0
//! Whose a pull is: a claim, by the card's branch or by a card line, while it is open or merged, and none once it closed without merging.

use firstorder_landing_domain::{ClaimState, Footing, Linking, Pointer, Stray, Way, Whose};
use wire::landing::{PullFound, PullState};

use crate::fixtures::bot;

use super::{footing, found, judged, merged, persons, running, says};

/// The program's pull from the card's branch, opened while no session of the kind `build` was at work on the card in that repository, is only the card's claim: so a session that holds the program's credentials, a laptop's own among them, or a session at work on another card or in another repository, makes no pull a card's own by naming its branch.
///
/// Scenario: the program's pull from card `FO-12`'s branch, with no session of the kind `build` at work on the card in its repository at its opening, open with a card line that names the card, and merged.
///
/// Expected behavior:
/// - each is the card's claim by its branch, and never its own.
#[test]
fn the_programs_pull_from_the_cards_branch_with_no_build_session_at_work_is_a_claim() {
    let lined = says(found(), "Card: FO-12");
    let done = PullFound {
        state: merged(),
        ..found()
    };

    assert_eq!(judged(&lined, &footing()), Whose::Claim(Pointer::Branch));
    assert_eq!(judged(&done, &footing()), Whose::Claim(Pointer::Branch));
}

/// Another account's pull from the card's branch is the card's claim, whatever runs, until an engineer links it: a person's pull opened there first, or another bot's, is never the program's own.
///
/// Scenario: a person's pull from card `FO-12`'s branch, opened before the program's, with a session of the kind `build` at work on the card, before the card asked and while its claim stands open; the same once an engineer answered the claim by linking it; and another bot's pull from the branch, with a session of the kind `build` at work.
///
/// Expected behavior:
/// - the person's pull is the card's claim by its branch, asked or not;
/// - once linked by the answer, it is the card's own, by the answer;
/// - the other bot's pull is the card's claim by its branch.
#[test]
fn another_accounts_pull_from_the_cards_branch_is_its_claim_until_an_engineer_links_it() {
    let first = persons(found());
    let asked = Footing {
        claim: ClaimState::Open,
        ..running(footing())
    };
    let linked = Footing {
        linking: Linking::Here(Way::Answered),
        claim: ClaimState::Answered,
        ..running(footing())
    };
    let other_bot = PullFound {
        author: bot("dependabot"),
        ..found()
    };

    assert_eq!(
        judged(&first, &running(footing())),
        Whose::Claim(Pointer::Branch)
    );
    assert_eq!(judged(&first, &asked), Whose::Claim(Pointer::Branch));
    assert_eq!(judged(&first, &linked), Whose::Own(Way::Answered));
    assert_eq!(
        judged(&other_bot, &running(footing())),
        Whose::Claim(Pointer::Branch)
    );
}

/// A fork's pull from a branch of the card's branch's name is no claim by its branch: the branch stands in another repository.
///
/// Scenario: a person's pull from a fork, from a branch named as card `FO-12`'s is, with no card line, and with a card line that names the card, its author able to write to the repository.
///
/// Expected behavior:
/// - with no card line, it is none, as nothing points it at the card;
/// - with the card line, it is the card's claim by the line.
#[test]
fn a_forks_pull_from_a_branch_of_the_cards_name_is_no_claim_by_its_branch() {
    let fork = PullFound {
        fork: true,
        ..persons(found())
    };

    assert_eq!(
        judged(&fork, &running(footing())),
        Whose::None(Stray::Nothing)
    );
    assert_eq!(
        judged(&says(fork, "Card: FO-12"), &running(footing())),
        Whose::Claim(Pointer::Line)
    );
}

/// A pull whose card line names the card is its claim where the pull's author may write to its repository, and none where they may not; a card line counts wherever it stands in the text, inside a fenced block of code among it.
///
/// Scenario: a person's pull from a branch that is not the card's, whose text holds `Card: FO-12`, by an author who may write and by one who may not; the same with the line inside a fenced block of code; and one whose card line names another card, `FO-30`.
///
/// Expected behavior:
/// - by an author who may write, it is the card's claim by the line, the line inside a fence among it;
/// - by an author who may not, it is none, as an outsider's;
/// - a card line that names another card points nothing at this one.
#[test]
fn a_card_line_puts_a_claim_only_where_its_author_may_write() {
    let elsewhere = PullFound {
        branch: "reminder".parse().unwrap(),
        ..persons(found())
    };
    let outsider = Footing {
        may_write: false,
        ..footing()
    };

    for text in [
        "Mends the reminder.\n\nCard: FO-12",
        "```\nCard: FO-12\n```",
    ] {
        let lined = says(elsewhere.clone(), text);
        assert_eq!(
            judged(&lined, &footing()),
            Whose::Claim(Pointer::Line),
            "{text}"
        );
        assert_eq!(
            judged(&lined, &outsider),
            Whose::None(Stray::Outsider),
            "{text}"
        );
    }
    assert_eq!(
        judged(&says(elsewhere, "Card: FO-30"), &footing()),
        Whose::None(Stray::Nothing)
    );
}

/// A pull that closed without merging is no claim, while a merged one stays a claim until an engineer answers, and a pull that an engineer settled is settled before it is closed.
///
/// Scenario: a person's pull from the card's branch, closed without merging after its claim was withdrawn; the same pull merged before the card ever asked about it; a person's pull whose card line names the card, closed, and merged; and the person's pull from the branch, closed after it was unlinked.
///
/// Expected behavior:
/// - the closed pulls are none, as closed;
/// - the merged pull from the branch is the card's claim by its branch, and the merged pull with the line its claim by the line;
/// - the pull unlinked and then closed is none, as settled.
#[test]
fn a_pull_closed_without_merging_is_no_claim_and_a_merged_one_stays_a_claim() {
    let closed = PullFound {
        state: PullState::Closed,
        ..persons(found())
    };
    let done = PullFound {
        state: merged(),
        ..persons(found())
    };
    let lined = |state: PullState| {
        says(
            PullFound {
                state,
                branch: "reminder".parse().unwrap(),
                ..persons(found())
            },
            "Card: FO-12",
        )
    };
    let withdrawn = Footing {
        claim: ClaimState::Withdrawn,
        ..footing()
    };
    let unlinked = Footing {
        linking: Linking::Unlinked,
        ..footing()
    };

    assert_eq!(judged(&closed, &withdrawn), Whose::None(Stray::Closed));
    assert_eq!(judged(&done, &footing()), Whose::Claim(Pointer::Branch));
    assert_eq!(
        judged(&lined(PullState::Closed), &footing()),
        Whose::None(Stray::Closed)
    );
    assert_eq!(
        judged(&lined(merged()), &footing()),
        Whose::Claim(Pointer::Line)
    );
    assert_eq!(judged(&closed, &unlinked), Whose::None(Stray::Settled));
}
