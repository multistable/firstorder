// SPDX-License-Identifier: Apache-2.0
//! Whose a pull is: none of the card's, for each reason in the order judged, an unnamed repository, another card's link, another branch, a tripwire, an engineer's settling and nothing that points it here.

use firstorder_landing_domain::{ClaimState, Footing, Linking, Pointer, Stray, Way, Whose};
use wire::board::CardId;
use wire::landing::{BranchName, PullFound};

use crate::fixtures::bot;

use super::{branch, footing, found, judged, persons, running, says};

/// A pull is one card's own at most: a pull that another card's live link holds is none of this card's, whatever else points it here.
///
/// Scenario: the program's pull from the card's branch, with a session of the kind `build` at work on the card at its opening, and a person's pull whose card line names the card, written by an author who may write, each held by a live link of card `00000000-0000-0000-0000-00000000001e`.
///
/// Expected behavior:
/// - each is none of this card's, being owned by that other card.
#[test]
fn a_pull_that_another_cards_live_link_holds_is_none_of_this_cards() {
    let other = CardId::numbered(0x1e);
    let held = |footing: Footing| Footing {
        linking: Linking::Elsewhere(other),
        ..footing
    };
    let lined = says(
        PullFound {
            branch: "reminder".parse().unwrap(),
            ..persons(found())
        },
        "Card: FO-12",
    );

    assert_eq!(
        judged(&found(), &held(running(footing()))),
        Whose::None(Stray::Owned(other))
    );
    assert_eq!(
        judged(&lined, &held(footing())),
        Whose::None(Stray::Owned(other))
    );
}

/// A pull of a repository that the policy does not name is none, before anything else is judged, and a repository is compared as it is written.
///
/// Scenario: the program's pull from the card's branch, with a session of the kind `build` at work on the card at its opening, of `multistable/other`, which the policy does not name; the same pull held by a live link of the card made by hand; and the same pull of `Multistable/Firstorder`, the named repository in other capitals.
///
/// Expected behavior:
/// - each is none, its repository not being named.
#[test]
fn a_pull_of_a_repository_that_the_policy_does_not_name_is_none() {
    let unnamed = |repository: &str| PullFound {
        pull: format!("{repository}#7").parse().unwrap(),
        ..found()
    };
    let linked = Footing {
        linking: Linking::Here(Way::Hand),
        ..running(footing())
    };

    for repository in ["multistable/other", "Multistable/Firstorder"] {
        let pull = unnamed(repository);
        assert_eq!(
            judged(&pull, &running(footing())),
            Whose::None(Stray::Unnamed),
            "{repository}"
        );
        assert_eq!(
            judged(&pull, &linked),
            Whose::None(Stray::Unnamed),
            "{repository}"
        );
    }
}

/// The program's pull from another branch than the card's, or from a fork, is none of the card's, whatever its card lines name, with a session of the kind `build` at work or not.
///
/// Scenario: the program's pull from the branch of another card, `FO-30`, whose card line names `FO-12`, with a session of the kind `build` at work on `FO-12` at its opening and with none; the program's pull from a branch that is no card's, `reminder`, with the same line; and the program's pull from a fork, from a branch of `FO-12`'s name.
///
/// Expected behavior:
/// - each is none, as the program's pull from another branch.
#[test]
fn the_programs_pull_from_another_branch_is_none_whatever_its_card_lines_name() {
    let from = |name: BranchName| {
        says(
            PullFound {
                branch: name,
                ..found()
            },
            "Card: FO-12",
        )
    };
    let fork = PullFound {
        fork: true,
        ..found()
    };
    let pulls = [
        from(branch("FO-30")),
        from("reminder".parse().unwrap()),
        fork,
    ];

    for pull in &pulls {
        for footing in [footing(), running(footing())] {
            assert_eq!(
                judged(pull, &footing),
                Whose::None(Stray::OtherBranch),
                "{pull:?} {footing:?}"
            );
        }
    }
}

/// The program's pull from the card's branch, where the push that made its latest commit set off a tripwire, is none of the card's, with a session of the kind `build` at work and with a card line that names it.
///
/// Scenario: the program's pull from the card's branch, where the push that made its latest commit set off a tripwire, with a session of the kind `build` at work on the card at its opening; and the same with none at work and a card line that names `FO-12`.
///
/// Expected behavior:
/// - each is none, as one whose push set off a tripwire.
#[test]
fn the_programs_pull_whose_push_tripped_is_none() {
    let tripped = |footing: Footing| Footing {
        tripped: true,
        ..footing
    };

    assert_eq!(
        judged(&found(), &tripped(running(footing()))),
        Whose::None(Stray::Tripped)
    );
    assert_eq!(
        judged(&says(found(), "Card: FO-12"), &tripped(footing())),
        Whose::None(Stray::Tripped)
    );
}

/// A branch named with another form of the card's key is not the card's branch: a branch is compared with the name of the card's, byte for byte.
///
/// Scenario: the program's pull, and a person's, from a branch named for card `FO-12`'s key in small letters, `fo/fo-12`, from one that says more after the key, `fo/FO-12-mend`, and from one that is the key alone, `FO-12`, each with a session of the kind `build` at work on the card at its opening.
///
/// Expected behavior:
/// - the program's pull is none, as from another branch, from each;
/// - the person's is none, as nothing points it at the card, from each.
#[test]
fn a_branch_named_with_another_form_of_the_cards_key_is_not_its_branch() {
    for name in ["fo/fo-12", "fo/FO-12-mend", "FO-12"] {
        let pull = PullFound {
            branch: name.parse().unwrap(),
            ..found()
        };

        assert_eq!(
            judged(&pull, &running(footing())),
            Whose::None(Stray::OtherBranch),
            "{name}"
        );
        assert_eq!(
            judged(&persons(pull), &running(footing())),
            Whose::None(Stray::Nothing),
            "{name}"
        );
    }
}

/// A pull that a link of the card held, and that was unlinked, is neither its own nor its claim again, however it came to be linked and whatever points it here.
///
/// Scenario: the program's pull from the card's branch, with a session of the kind `build` at work on the card at its opening, unlinked; a person's pull from the card's branch, unlinked after an engineer answered its claim by linking it; the same, unlinked with no claim; and a person's pull whose card line names the card, unlinked.
///
/// Expected behavior:
/// - each is none, as settled.
#[test]
fn a_pull_unlinked_from_the_card_is_never_its_own_or_its_claim_again() {
    let unlinked = |footing: Footing| Footing {
        linking: Linking::Unlinked,
        ..footing
    };
    let answered = Footing {
        claim: ClaimState::Answered,
        ..unlinked(footing())
    };
    let lined = says(
        PullFound {
            branch: "reminder".parse().unwrap(),
            ..persons(found())
        },
        "Card: FO-12",
    );

    assert_eq!(
        judged(&found(), &unlinked(running(footing()))),
        Whose::None(Stray::Settled)
    );
    assert_eq!(
        judged(&persons(found()), &answered),
        Whose::None(Stray::Settled)
    );
    assert_eq!(
        judged(&persons(found()), &unlinked(footing())),
        Whose::None(Stray::Settled)
    );
    assert_eq!(
        judged(&lined, &unlinked(footing())),
        Whose::None(Stray::Settled)
    );
}

/// A pull whose claim an engineer answered is never asked about again, whoever opened it, while a claim that stands open or was withdrawn unanswered changes nothing.
///
/// Scenario: a person's pull from the card's branch, and a person's pull whose card line names the card, each with its claim answered with no link written, so not this card's; the program's pull from the card's branch, with a session of the kind `build` at work on the card at its opening, whose claim was so answered; and the person's pull from the branch with its claim open, and withdrawn.
///
/// Expected behavior:
/// - the answered pulls are none, as settled, the program's among them, which is not the card's own;
/// - with its claim open or withdrawn, the person's pull is the card's claim by its branch.
#[test]
fn a_pull_whose_claim_was_answered_is_never_asked_about_again() {
    let claimed = |claim: ClaimState| Footing { claim, ..footing() };
    let lined = says(
        PullFound {
            branch: "reminder".parse().unwrap(),
            ..persons(found())
        },
        "Card: FO-12",
    );
    let answered = Footing {
        claim: ClaimState::Answered,
        ..running(footing())
    };

    assert_eq!(
        judged(&persons(found()), &claimed(ClaimState::Answered)),
        Whose::None(Stray::Settled)
    );
    assert_eq!(
        judged(&lined, &claimed(ClaimState::Answered)),
        Whose::None(Stray::Settled)
    );
    assert_eq!(judged(&found(), &answered), Whose::None(Stray::Settled));
    for claim in [ClaimState::Open, ClaimState::Withdrawn] {
        assert_eq!(
            judged(&persons(found()), &claimed(claim)),
            Whose::Claim(Pointer::Branch),
            "{claim:?}"
        );
    }
}

/// A pull that nothing points at the card is none of its own and no claim.
///
/// Scenario: a person's pull, and another bot's, each from a branch that is no card's, whose text names no card.
///
/// Expected behavior:
/// - each is none, as nothing points it at the card.
#[test]
fn a_pull_that_nothing_points_at_the_card_is_none() {
    let elsewhere = PullFound {
        branch: "reminder".parse().unwrap(),
        ..persons(found())
    };
    let other_bot = PullFound {
        author: bot("dependabot"),
        ..elsewhere.clone()
    };

    assert_eq!(
        judged(&elsewhere, &running(footing())),
        Whose::None(Stray::Nothing)
    );
    assert_eq!(
        judged(&other_bot, &running(footing())),
        Whose::None(Stray::Nothing)
    );
}
