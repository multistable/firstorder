// SPDX-License-Identifier: Apache-2.0
//! What is derived of a project's plan, never kept: the state of each of its pieces, and whether each of its criteria is met.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_board_domain::{CutPiece, PieceState, met, piece_state};
use proptest::prelude::*;
use serde_json::json;
use wire::Open;
use wire::board::plan::{Id, Piece, Plan};
use wire::board::{CheckState, Role};

use super::{LEAST, checks, closes, cut_as, plan};

/// What the tests add to the least plan: the piece `read`, with a brief, which needs nothing and proves criterion 1; the piece `export`, with a brief, which needs `read` and the milestone `pilot`; the piece `later`, with no brief; and the milestone `pilot`, which follows `read` and asks for criterion 1.
const PIECES: &str = r#"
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

[[piece]]
id = "later"
title = "Later"
done_when = "Later."

[[milestone]]
id = "pilot"
title = "Pilot"
after = ["read"]
criteria = [1]
"#;

/// Returns the tests' plan: the least plan with [`PIECES`].
fn whole() -> Plan {
    plan(&format!("{LEAST}{PIECES}"))
}

/// Returns the id `text`.
fn id(text: &str) -> Id {
    text.parse().unwrap()
}

/// Returns the piece `read` of the tests' plan, cut, with its card in `role`, closed where that role is done or dropped.
fn read_in(role: Open<Role>) -> BTreeMap<Id, CutPiece> {
    let (read, mut piece) = cut_as(&format!("{LEAST}{PIECES}"), Role::Working)
        .into_iter()
        .find(|(piece, _)| *piece == id("read"))
        .unwrap();
    piece.closed = closes(&role);
    piece.role = role;
    [(read, piece)].into()
}

/// Returns the checks of the milestones `ids`, each passed.
fn passed(ids: &[&str]) -> BTreeMap<Id, Open<CheckState>> {
    let passed: Vec<(&str, CheckState)> =
        ids.iter().map(|text| (*text, CheckState::Passed)).collect();
    checks(&passed)
}

/// A piece that is not cut is coarse while it has no brief, waiting while a piece that it needs has not landed or a milestone that it needs has not passed, and ready once every one of them has.
///
/// Scenario: the tests' plan, of which nothing is cut and nothing has passed, and then the same plan where `later` has a brief of spaces alone, and where `export` has no brief; the piece `export` beside `read` cut with its card in working, in done and in dropped, each with and without `pilot` passed.
///
/// Expected behavior:
/// - `later`, with no brief and with a brief of spaces, is coarse;
/// - `read`, which needs nothing, is ready;
/// - `export` is waiting while nothing is cut, while `read` is cut and its card works, while `read` landed and `pilot` has not passed, and while `pilot` passed and `read`'s card closed in dropped;
/// - `export` is ready once `read`'s card is in done and `pilot` has passed;
/// - `export` with no brief is coarse though both have.
#[test]
fn a_piece_that_is_not_cut_is_coarse_waiting_or_ready_by_its_brief_and_its_needs() {
    let nothing = BTreeMap::new();
    let none = BTreeMap::new();
    let pilot = passed(&["pilot"]);
    let spaces = plan(&format!(
        "{LEAST}{}",
        PIECES.replace(
            "done_when = \"Later.\"\n",
            "done_when = \"Later.\"\nbrief = \"   \"\n"
        )
    ));
    let briefless = plan(&format!(
        "{LEAST}{}",
        PIECES.replace("brief = \"Export the log.\"\n", "")
    ));
    let done = read_in(Open::Known(Role::Done));
    let export = id("export");

    assert_eq!(
        piece_state(&id("later"), &whole(), &nothing, &none),
        PieceState::Coarse
    );
    assert_eq!(
        piece_state(&id("later"), &spaces, &nothing, &none),
        PieceState::Coarse
    );
    assert_eq!(
        piece_state(&id("read"), &whole(), &nothing, &none),
        PieceState::Ready
    );
    assert_eq!(
        piece_state(&export, &whole(), &nothing, &pilot),
        PieceState::Waiting
    );
    assert_eq!(
        piece_state(
            &export,
            &whole(),
            &read_in(Open::Known(Role::Working)),
            &pilot
        ),
        PieceState::Waiting
    );
    assert_eq!(
        piece_state(&export, &whole(), &done, &none),
        PieceState::Waiting
    );
    assert_eq!(
        piece_state(
            &export,
            &whole(),
            &read_in(Open::Known(Role::Dropped)),
            &pilot
        ),
        PieceState::Waiting
    );
    assert_eq!(
        piece_state(&export, &whole(), &done, &pilot),
        PieceState::Ready
    );
    assert_eq!(
        piece_state(&export, &briefless, &done, &pilot),
        PieceState::Coarse
    );
}

/// A cut piece's state is its card's: landed where its card is in done, whether the plan still holds it or not; the state closed where its card is in the role dropped and the plan holds it; the state dropped where it is in the role dropped and the plan does not; and the state cut in any other role, or in one that this program does not know.
///
/// Scenario: the piece `read`, cut, beside the tests' plan and beside a later revision that holds `export` and `later` alone, with its card in each role of a column and in a role that a newer program wrote; and the piece `later`, which has no brief, cut with its card in working.
///
/// Expected behavior:
/// - in done, `read` is landed beside both revisions;
/// - in the role dropped, it is in the state closed beside the plan that holds it, and in the state dropped beside the one that does not;
/// - in each of intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off and landing, and in the role that this program does not know, it is cut beside both;
/// - `later` is cut, though it has no brief.
#[test]
fn a_cut_pieces_state_is_its_cards() {
    let none = BTreeMap::new();
    let later_revision = plan(&format!(
        "{LEAST}{}",
        PIECES.replace("id = \"read\"", "id = \"gone\"")
    ));
    let read = id("read");
    let open = [
        Role::Intake,
        Role::WaitingForYes,
        Role::WaitingToStart,
        Role::Working,
        Role::NeedsPerson,
        Role::AwaitingSignoff,
        Role::Landing,
    ]
    .map(Open::Known)
    .into_iter()
    .chain([Open::Unknown(json!("archived"))]);
    let mut later_cut = cut_as(&format!("{LEAST}{PIECES}"), Role::Working);
    later_cut.retain(|piece, _| *piece == id("later"));

    for revision in [whole(), later_revision.clone()] {
        assert_eq!(
            piece_state(&read, &revision, &read_in(Open::Known(Role::Done)), &none),
            PieceState::Landed
        );
    }
    let dropped = read_in(Open::Known(Role::Dropped));
    assert_eq!(
        piece_state(&read, &whole(), &dropped, &none),
        PieceState::Closed
    );
    assert_eq!(
        piece_state(&read, &later_revision, &dropped, &none),
        PieceState::Dropped
    );
    for role in open {
        for revision in [whole(), later_revision.clone()] {
            assert_eq!(
                piece_state(&read, &revision, &read_in(role.clone()), &none),
                PieceState::Cut,
                "in {role:?}"
            );
        }
    }
    assert_eq!(
        piece_state(&id("later"), &whole(), &later_cut, &none),
        PieceState::Cut
    );
}

/// A cut piece whose card closed in a way that this program does not know, and so kept the role that it stood in, is in the state closed where the plan holds it and in the state dropped where it does not, and never cut or landed.
///
/// Scenario: the piece `read`, cut, beside the tests' plan and beside a later revision that does not hold it, with its card closed and in working, and closed and in a role that a newer program wrote.
///
/// Expected behavior:
/// - beside the plan that holds it, it is in the state closed in both roles;
/// - beside the revision that does not, it is in the state dropped in both.
#[test]
fn a_cut_piece_whose_card_closed_in_an_unknown_way_is_closed_or_dropped() {
    let none = BTreeMap::new();
    let later_revision = plan(&format!(
        "{LEAST}{}",
        PIECES.replace("id = \"read\"", "id = \"gone\"")
    ));
    let read = id("read");

    for role in [Open::Known(Role::Working), Open::Unknown(json!("archived"))] {
        let mut closed = read_in(role.clone());
        for piece in closed.values_mut() {
            piece.closed = true;
        }
        assert_eq!(
            piece_state(&read, &whole(), &closed, &none),
            PieceState::Closed,
            "in {role:?}"
        );
        assert_eq!(
            piece_state(&read, &later_revision, &closed, &none),
            PieceState::Dropped,
            "in {role:?}"
        );
    }
}

/// A piece that the plan no longer holds, and that was never cut, is in the state dropped.
///
/// Scenario: the piece `gone`, which an earlier revision held, beside the tests' plan, of which nothing is cut.
///
/// Expected behavior:
/// - it is in the state dropped.
#[test]
fn a_piece_that_the_plan_no_longer_holds_and_was_never_cut_is_dropped() {
    assert_eq!(
        piece_state(&id("gone"), &whole(), &BTreeMap::new(), &BTreeMap::new()),
        PieceState::Dropped
    );
}

/// A criterion is met once a piece proves it or a milestone asks for it, every piece that proves it has landed, and every milestone that asks for it has passed; a landed piece that a later revision no longer lists still proves it, and one that the plan no longer holds and that has not landed proves nothing.
///
/// Scenario: criterion 1 of the tests' plan, which `read` proves and `pilot` asks for: with nothing cut and `pilot` passed; with `read`'s card working, in done and in dropped, with and without `pilot` passed; criterion 2, which a plan holds and nothing proves or asks for; criterion 1 beside a later revision that holds neither `read` nor `pilot`'s ask, with `read` cut as it was, in done, in dropped and working; beside one whose `read` proves it and whose `pilot` asks for nothing; and beside a later revision that no longer holds `read` and whose `pilot` still asks for it.
///
/// Expected behavior:
/// - criterion 1 is not met while `read` is not cut, while its card works, while it closed in dropped, or while `pilot` has not passed;
/// - it is met once `read` is in done and `pilot` has passed;
/// - criterion 2 is not met;
/// - beside the later revision, it is met where `read` landed, and is not where `read`'s card closed in dropped or works, since then nothing proves or asks for it;
/// - beside the revision whose milestone asks for nothing, it is met once `read` is in done, `pilot` not passed;
/// - beside the later revision whose `pilot` asks for it, it is met once `pilot` has passed, whether `read`'s card closed in dropped or works, since `read` proves nothing there; and not while `pilot` has not passed, though `read` landed.
#[test]
fn a_criterion_is_met_once_its_pieces_have_landed_and_its_milestones_have_passed() {
    let one = NonZeroU32::new(1).unwrap();
    let none = BTreeMap::new();
    let pilot = passed(&["pilot"]);
    let done = read_in(Open::Known(Role::Done));
    let dropped = read_in(Open::Known(Role::Dropped));
    let working = read_in(Open::Known(Role::Working));
    let two = plan(&format!(
        "{LEAST}[[criterion]]\nnumber = 2\nsays = \"Nothing shows it.\"\noracle = \"cases\"\n{PIECES}"
    ));
    let later_revision = plan(&format!(
        "{LEAST}{}",
        PIECES
            .replace("id = \"read\"", "id = \"gone\"")
            .replace("proves = [1]\n", "done_when = \"Gone.\"\n")
            .replace("criteria = [1]\n", "")
    ));
    let unasked = plan(&format!(
        "{LEAST}{}",
        PIECES.replace("criteria = [1]\n", "")
    ));
    let asked_later = plan(&format!(
        "{LEAST}{}",
        PIECES
            .replace("id = \"read\"", "id = \"gone\"")
            .replace("proves = [1]\n", "done_when = \"Gone.\"\n")
    ));

    assert!(!met(one, &whole(), &BTreeMap::new(), &pilot));
    assert!(!met(one, &whole(), &working, &pilot));
    assert!(!met(one, &whole(), &dropped, &pilot));
    assert!(!met(one, &whole(), &done, &none));
    assert!(met(one, &whole(), &done, &pilot));
    assert!(!met(NonZeroU32::new(2).unwrap(), &two, &done, &pilot));
    assert!(met(one, &later_revision, &done, &none));
    assert!(!met(one, &later_revision, &dropped, &pilot));
    assert!(!met(one, &later_revision, &working, &pilot));
    assert!(met(one, &unasked, &done, &none));
    assert!(met(one, &asked_later, &dropped, &pilot));
    assert!(met(one, &asked_later, &working, &pilot));
    assert!(!met(one, &asked_later, &done, &none));
}

/// The ids that the property's pieces and milestones take.
const IDS: [&str; 6] = ["p0", "p1", "p2", "p3", "m0", "m1"];

/// Returns a role of a column of a cut piece's card, among them one that this program does not know.
fn roles() -> impl Strategy<Value = Open<Role>> {
    prop_oneof![
        proptest::sample::select(wire::board::Role::ALL).prop_map(Open::Known),
        Just(Open::Unknown(json!("archived"))),
    ]
}

/// Returns a project of four pieces and two milestones: whether the plan holds each piece, whether it has a brief, what it needs among the six ids, and where its card stands if it is cut, and whether it is closed, as it is in done or dropped and may be in any role; and which milestones have passed.
fn projects()
-> impl Strategy<Value = (Plan, BTreeMap<Id, CutPiece>, BTreeMap<Id, Open<CheckState>>)> {
    let piece = (
        any::<bool>(),
        any::<bool>(),
        proptest::sample::subsequence(IDS.to_vec(), 0..=3),
        proptest::option::of((roles(), any::<bool>())),
    );
    (
        proptest::collection::vec(piece, 4),
        proptest::sample::subsequence(vec!["m0", "m1"], 0..=2),
    )
        .prop_map(|(drawn, passed_ids)| {
            let mut revision = plan(LEAST);
            let mut cut = BTreeMap::new();
            for (index, (held, briefed, needs, role)) in drawn.into_iter().enumerate() {
                let name = format!("p{index}");
                let mut written =
                    json!({"id": name, "title": name, "needs": needs, "done_when": "Done."});
                if briefed {
                    written["brief"] = json!("Do it.");
                }
                let piece: Piece = serde_json::from_value(written).unwrap();
                if let Some((role, closed)) = role {
                    cut.insert(
                        id(&name),
                        CutPiece {
                            piece: piece.clone(),
                            card: crate::fixtures::id(100 + u128::try_from(index).unwrap()),
                            closed: closed || closes(&role),
                            role,
                        },
                    );
                }
                if held {
                    revision.piece.push(piece);
                }
            }
            (revision, cut, passed(&passed_ids))
        })
}

proptest! {
    /// A landed piece is never in the state dropped, a cut piece is in the state cut exactly while its card is open, and a piece is ready exactly where the plan holds it with a brief, it is not cut, every piece that it needs has landed and every milestone that it needs has passed.
    ///
    /// Scenario: a project of four pieces and two milestones, each piece held by the plan or not, with a brief or not, needing up to three of the six ids, and cut with its card in any role, closed or not, or not cut; some of the milestones passed.
    ///
    /// Expected behavior:
    /// - a piece whose card is in done is landed, and so never in the state dropped;
    /// - a cut piece whose card is not in done is in the state cut where its card is open, and where its card is closed, in the state closed where the plan holds it and in the state dropped where it does not;
    /// - a piece is ready exactly where the plan holds it with a brief, it is not cut, and each id that it needs is a piece whose card is in done or a milestone that has passed.
    #[test]
    fn a_landed_piece_is_never_dropped_and_a_ready_piece_has_what_it_needs(
        (revision, cut, have_passed) in projects()
    ) {
        let landed = |needed: &Id| cut.get(needed).is_some_and(|card| card.role == Open::Known(Role::Done));
        for index in 0..4 {
            let piece = id(&format!("p{index}"));
            let state = piece_state(&piece, &revision, &cut, &have_passed);
            let held = revision.piece.iter().find(|held| held.id == piece);

            prop_assert_eq!(landed(&piece), state == PieceState::Landed);
            if let Some(card) = cut.get(&piece).filter(|_| !landed(&piece)) {
                let expected = match (card.closed, held.is_some()) {
                    (false, _) => PieceState::Cut,
                    (true, true) => PieceState::Closed,
                    (true, false) => PieceState::Dropped,
                };
                prop_assert_eq!(state, expected, "a card in {:?}, closed {}", card.role, card.closed);
            }
            let has_what_it_needs = held.is_some_and(|held| {
                held.brief.is_some()
                    && held.needs.iter().all(|needed| landed(needed) || have_passed.contains_key(needed))
            }) && !cut.contains_key(&piece);
            prop_assert_eq!(state == PieceState::Ready, has_what_it_needs);
        }
    }
}
