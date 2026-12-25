// SPDX-License-Identifier: Apache-2.0
//! The judging of a revision as a person accepts it: what refuses it, the cards that it would close, and the milestones' checks that its acceptance sets.

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Accepted, Accepting, Closing, Confirmation, PlanGiven, judge_accept,
};
use serde_json::json;
use wire::Open;
use wire::board::plan::{Id, Plan};
use wire::board::{CheckState, Role};

use super::{LEAST, checks, cut_as, cut_one, given, plan, written};
use crate::fixtures::id;

/// The revision that the tests accept: the piece `read`, with a brief, which proves criterion 1; the piece `export`, which needs `read` and the milestone `pilot`; and the milestones `pilot`, which follows `read`, and `review` and `beta`, which follow nothing.
const REVISION: &str = r#"
[[piece]]
id = "read"
title = "Read"
proves = [1]
brief = "Read the log."

[[piece]]
id = "export"
title = "Export"
needs = ["read", "pilot"]
done_when = "An export reads back."
brief = "Export the log."

[[milestone]]
id = "pilot"
title = "Pilot"
after = ["read"]

[[milestone]]
id = "review"
title = "Review"

[[milestone]]
id = "beta"
title = "Beta"
"#;

/// The pieces that an earlier revision held and the tests' revision drops, each cut: `old-a`, `old-b`, `old-c`, `old-d` and `old-e`.
const DROPPED: &str = r#"
[[piece]]
id = "old-a"
title = "A"
done_when = "A."

[[piece]]
id = "old-b"
title = "B"
done_when = "B."

[[piece]]
id = "old-c"
title = "C"
done_when = "C."

[[piece]]
id = "old-d"
title = "D"
done_when = "D."

[[piece]]
id = "old-e"
title = "E"
done_when = "E."
"#;

/// Returns the tests' revision.
fn revision() -> Plan {
    plan(&format!("{LEAST}{REVISION}"))
}

/// Returns the revision number `number`.
fn number(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

/// Returns the id `text`.
fn named(text: &str) -> Id {
    text.parse().unwrap()
}

/// Returns each refusal of `found` as its code, its class, its message and the JSON pointer that it is said of.
fn refusals(found: &[wire::Refusal]) -> Vec<(String, String, String, String)> {
    found
        .iter()
        .map(written)
        .map(|written| {
            (
                written["code"].as_str().unwrap().to_owned(),
                written["class"].as_str().unwrap().to_owned(),
                written["message"].as_str().unwrap().to_owned(),
                written["details"]["pointer"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// Returns a refusal's four parts, as [`refusals`] gives each.
fn row(code: &str, class: &str, message: &str, pointer: &str) -> (String, String, String, String) {
    (
        code.to_owned(),
        class.to_owned(),
        message.to_owned(),
        pointer.to_owned(),
    )
}

/// A revision that a newer one follows is refused `stale`, and a piece that the revision changes and that was cut after it was handed in is refused `piece_already_cut`, both at once.
///
/// Scenario: the tests' revision, numbered 2, accepted beside a project whose newest revision is the 2nd and then the 3rd; with nothing cut, with `read` cut as the revision holds it, and with `read` cut under another title.
///
/// Expected behavior:
/// - accepted as the newest, with nothing cut or with `read` cut as it holds it, it answers no refusal;
/// - beside the 3rd, it is `stale`, conflict, at the top of the plan: "The revision 2 of the plan is not its project's newest, which is the revision 3: read that revision, and accept it instead.";
/// - with `read` cut under another title, it is `piece_already_cut`, conflict, at `/piece/0`, after the `stale` where a newer revision follows it.
#[test]
fn a_newer_revision_and_a_piece_cut_since_the_hand_in_refuse_the_acceptance() {
    let newest = |newest: u32| PlanGiven {
        newest: NonZeroU32::new(newest),
        ..given()
    };
    let as_held = cut_one(&format!("{LEAST}{REVISION}"), "read", Role::Working);
    let retitled = cut_one(
        &format!(
            "{LEAST}{}",
            REVISION.replace("title = \"Read\"", "title = \"Read it\"")
        ),
        "read",
        Role::Working,
    );
    let stale = row(
        "stale",
        "conflict",
        "The revision 2 of the plan is not its project's newest, which is the revision 3: read that revision, and accept it instead.",
        "",
    );
    let changed = row(
        "piece_already_cut",
        "conflict",
        "The piece `read` is cut already, and its card's brief speaks for it now: carry it as it was cut, or drop it.",
        "/piece/0",
    );
    let judged =
        |given: &PlanGiven| judge_accept(number(2), &revision(), given, Confirmation::Unconfirmed);

    assert!(judged(&newest(2)).is_ok());
    assert!(
        judged(&PlanGiven {
            cut: as_held,
            ..newest(2)
        })
        .is_ok()
    );
    assert_eq!(
        refusals(&judged(&newest(3)).unwrap_err()),
        std::slice::from_ref(&stale)
    );
    assert_eq!(
        refusals(
            &judged(&PlanGiven {
                cut: retitled.clone(),
                ..newest(2)
            })
            .unwrap_err()
        ),
        std::slice::from_ref(&changed)
    );
    assert_eq!(
        refusals(
            &judged(&PlanGiven {
                cut: retitled,
                ..newest(3)
            })
            .unwrap_err()
        ),
        [stale, changed]
    );
}

/// A revision that drops cut pieces that have not landed is answered, unconfirmed, as a preview of the cards that would close and which of them are working; confirmed, it closes them; one that drops none needs no confirmation.
///
/// Scenario: beside a project whose newest revision is the tests' 2nd, `read` is cut with its card working, and the pieces that the revision drops are cut with their cards in working (`old-a`), waiting to start (`old-b`), done (`old-c`), dropped (`old-d`) and a role that the program does not know (`old-e`). The revision is accepted unconfirmed and confirmed, and then beside the same project with only `read` cut, unconfirmed.
///
/// Expected behavior:
/// - unconfirmed, it is a preview of the cards of `old-a`, working, `old-b` and `old-e`, not working, each told "The revision 2 of its project's plan drops the piece `…`, so its card closes without landing.";
/// - confirmed, it is accepted, closing the same three;
/// - with only `read` cut, it is accepted unconfirmed and closes nothing.
#[test]
fn a_revision_that_drops_cut_pieces_that_have_not_landed_closes_their_cards_once_confirmed() {
    let roles = [
        Open::Known(Role::Working),
        Open::Known(Role::WaitingToStart),
        Open::Known(Role::Done),
        Open::Known(Role::Dropped),
        Open::Unknown(json!("archived")),
    ];
    let mut cut = cut_as(&format!("{LEAST}{DROPPED}"), Role::Working);
    for (piece, role) in cut.values_mut().zip(roles) {
        piece.role = role;
    }
    let read = cut_one(&format!("{LEAST}{REVISION}"), "read", Role::Working);
    cut.extend(read.clone());
    let beside = PlanGiven {
        newest: NonZeroU32::new(2),
        cut,
        ..given()
    };
    let closing = |piece: &str, card: u128, working: bool| Closing {
        piece: named(piece),
        card: id(card),
        working,
        words: format!(
            "The revision 2 of its project's plan drops the piece `{piece}`, so its card closes without landing."
        ),
    };
    let closes = vec![
        closing("old-a", 100, true),
        closing("old-b", 101, false),
        closing("old-e", 104, false),
    ];
    let only_read = PlanGiven {
        cut: read,
        ..beside.clone()
    };

    assert_eq!(
        judge_accept(number(2), &revision(), &beside, Confirmation::Unconfirmed),
        Ok(Accepting::Preview(closes.clone()))
    );
    assert_eq!(
        judge_accept(number(2), &revision(), &beside, Confirmation::Confirmed),
        Ok(Accepting::Accepted(Accepted {
            revision: number(2),
            closes,
            pending: vec![named("pilot"), named("review"), named("beta")],
            not_needed: Vec::new(),
        }))
    );
    assert_eq!(
        judge_accept(
            number(2),
            &revision(),
            &only_read,
            Confirmation::Unconfirmed
        ),
        Ok(Accepting::Accepted(Accepted {
            revision: number(2),
            closes: Vec::new(),
            pending: vec![named("pilot"), named("review"), named("beta")],
            not_needed: Vec::new(),
        }))
    );
}

/// Accepting a revision sets pending the check of each milestone that no accepted revision named, and of each that it holds and whose signer said no, and sets not needed each that it drops and that has not passed.
///
/// Scenario: the tests' revision, numbered 2, is accepted beside a project whose checks stand: `review` rejected, `beta` passed; and of milestones that the revision does not hold, `gone` pending, `odd` in a state that the program does not know, `shipped` passed, `waved` waived and `old` not needed. `pilot` has no check. Then again where `review`'s check failed.
///
/// Expected behavior:
/// - it sets pending `pilot`, first named, and `review`, asked again, in the revision's order, and not `beta`;
/// - it sets not needed `gone` and `odd`, and none of `shipped`, `waved` and `old`;
/// - where `review`'s check failed, it sets it pending as well.
#[test]
fn accepting_a_revision_sets_the_checks_of_the_milestones_that_it_names_and_drops() {
    let mut milestones = checks(&[
        ("review", CheckState::Rejected),
        ("beta", CheckState::Passed),
        ("gone", CheckState::Pending),
        ("shipped", CheckState::Passed),
        ("waved", CheckState::Waived),
        ("old", CheckState::NotNeeded),
    ]);
    milestones.insert(named("odd"), Open::Unknown(json!("paused")));
    let beside = PlanGiven {
        newest: NonZeroU32::new(2),
        milestones: milestones.clone(),
        ..given()
    };
    milestones.insert(named("review"), Open::Known(CheckState::Failed));
    let failed = PlanGiven {
        milestones,
        ..beside.clone()
    };
    let accepted = Ok(Accepting::Accepted(Accepted {
        revision: number(2),
        closes: Vec::new(),
        pending: vec![named("pilot"), named("review")],
        not_needed: vec![named("gone"), named("odd")],
    }));

    assert_eq!(
        judge_accept(number(2), &revision(), &beside, Confirmation::Unconfirmed),
        accepted
    );
    assert_eq!(
        judge_accept(number(2), &revision(), &failed, Confirmation::Unconfirmed),
        accepted
    );
}
