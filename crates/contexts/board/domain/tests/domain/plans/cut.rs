// SPDX-License-Identifier: Apache-2.0
//! The cut: which pieces may be made cards, the card that a cut makes, and each refusal of a cut judged again under the project's lock.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_board_domain::{Cut, CutCard, PlanGiven, Project, decide_cut, ready};
use wire::board::plan::{Id, Plan};
use wire::board::{CheckState, Holder, Role};
use wire::{Code, Refusal};

use super::{LEAST, checks, cut_one, given, plan, written};
use crate::fixtures::{ada, id, reporter};

/// The revision that the tests cut from: the piece `read`, which needs nothing, of the type `question`, with a repository and a tag; the piece `export`, which needs `read` and the milestone `pilot`, and which a person works; the piece `later`, with no brief; and the milestone `pilot`, which follows `read`.
const REVISION: &str = r#"
[[piece]]
id = "read"
title = "Read"
type = "question"
repositories = ["multistable/firstorder"]
tags = ["area:log"]
proves = [1]
brief = "Read the log."

[[piece]]
id = "export"
title = "Export"
needs = ["read", "pilot"]
holder = "person"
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
"#;

/// Returns the tests' revision.
fn revision() -> Plan {
    plan(&format!("{LEAST}{REVISION}"))
}

/// Returns the id `text`.
fn named(text: &str) -> Id {
    text.parse().unwrap()
}

/// Returns the revision number `number`.
fn number(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

/// Returns the tests' project: its card is the 50th, on the board `fo`, its reporter the tests' reporter, its owner Ada, its engineer the person numbered 5, its newest accepted revision the 2nd, and no hold of turns stands on it.
fn project() -> Project {
    Project {
        card: id(50),
        board: "fo".parse().unwrap(),
        reporter: reporter(),
        owner: ada(),
        engineer: id(5),
        accepted: NonZeroU32::new(2),
        turns_held: false,
    }
}

/// Returns the project's facts where `read` is cut with its card in done and `pilot` has passed.
fn read_landed() -> PlanGiven {
    PlanGiven {
        cut: cut_one(&format!("{LEAST}{REVISION}"), "read", Role::Done),
        milestones: checks(&[("pilot", CheckState::Passed)]),
        ..given()
    }
}

/// Returns the code and the message of `refusal`.
fn said(refusal: &Refusal) -> (String, String) {
    let written = written(refusal);
    (
        written["code"].as_str().unwrap().to_owned(),
        written["message"].as_str().unwrap().to_owned(),
    )
}

/// The ready pieces of the newest accepted revision are listed in its order, and a ready piece is cut as a card that waits to start, of the project's board, people and card, with the piece's type, title, brief, repositories and tags.
///
/// Scenario: the tests' revision beside its project with nothing cut, where `read` is ready; and where `read` has landed and `pilot` has passed, where `export` is ready. `read` is cut in the first, and `export`, which a person works, in the second.
///
/// Expected behavior:
/// - the ready pieces are `read` alone, and then `export` alone;
/// - `read`'s card waits to start, held by the program, on `fo`, from the 50th card, with Ada as its owner, the person numbered 5 as its engineer and the tests' reporter, of the type `question`, titled "Read", with its brief, its repository and its tag;
/// - `export`'s card is held by the project's engineer, of the type `change`, with no repository and no tag.
#[test]
fn a_ready_piece_is_cut_as_a_card_that_waits_to_start() {
    let card = |holder: Holder, card_type: &str, title: &str, brief: &str| CutCard {
        role: Role::WaitingToStart,
        holder,
        board: "fo".parse().unwrap(),
        from: id(50),
        owner: ada(),
        engineer: id(5),
        reporter: reporter(),
        r#type: card_type.parse().unwrap(),
        title: title.to_owned(),
        brief: brief.to_owned(),
        repositories: Vec::new(),
        tags: Vec::new(),
    };
    let read = CutCard {
        repositories: vec!["multistable/firstorder".parse().unwrap()],
        tags: vec!["area:log".parse().unwrap()],
        ..card(Holder::Program, "question", "Read", "Read the log.")
    };
    let export = card(
        Holder::Person { actor: id(5) },
        "change",
        "Export",
        "Export the log.",
    );

    assert_eq!(ready(&revision(), &given()), [named("read")]);
    assert_eq!(ready(&revision(), &read_landed()), [named("export")]);
    assert_eq!(
        decide_cut(&named("read"), number(2), &revision(), &project(), &given()),
        Ok(Cut {
            piece: named("read"),
            revision: number(2),
            card: read,
        })
    );
    assert_eq!(
        decide_cut(
            &named("export"),
            number(2),
            &revision(),
            &project(),
            &read_landed()
        ),
        Ok(Cut {
            piece: named("export"),
            revision: number(2),
            card: export,
        })
    );
}

/// Returns the code and the sentence of the refusal of a cut of `piece` from `revision` of the tests' revision, beside `project` and `given`.
fn refused(piece: &str, revision: u32, project: &Project, given: &PlanGiven) -> (String, String) {
    said(
        &decide_cut(
            &named(piece),
            number(revision),
            &self::revision(),
            project,
            given,
        )
        .unwrap_err(),
    )
}

/// Returns the code `code`, as it is written, and `message`, as [`refused`] gives them.
fn row(code: Code, message: &str) -> (String, String) {
    (
        serde_json::to_value(code)
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned(),
        message.to_owned(),
    )
}

/// A cut is judged again under the project's lock, and refused, in this order, from a revision that is not the newest accepted, of a project on which a hold of turns stands, and of a piece cut already.
///
/// Scenario: cuts of `read` from the tests' revision beside its project: from the revision 1, and from the 2nd of a project with no accepted revision; while a hold of turns stands on the project, and from the revision 1 while it stands; and where `read` is cut already, as the 100th card, held and not.
///
/// Expected behavior:
/// - each answers the refusal of its code, with its sentence: `stale` twice, `held`, `stale` before `held`, `held` before `piece_already_cut`, and `piece_already_cut`, the code that a plan handed in or accepted that changes a piece cut already is refused with too.
#[test]
fn a_cut_is_refused_from_an_older_revision_of_a_project_whose_turns_are_held_and_of_a_piece_cut_already()
 {
    let held_turns = Project {
        turns_held: true,
        ..project()
    };
    let never = Project {
        accepted: None,
        ..project()
    };
    let cut = PlanGiven {
        cut: cut_one(&format!("{LEAST}{REVISION}"), "read", Role::Working),
        ..given()
    };
    let stale = row(
        Code::Stale,
        "The piece `read` is cut from the revision 1, and its project's newest accepted revision is 2: cut it from that revision.",
    );
    let held = row(
        Code::Held,
        "The piece `read` is not cut while a hold of turns stands on its project: lift the hold first.",
    );

    assert_eq!(refused("read", 1, &project(), &given()), stale);
    assert_eq!(
        refused("read", 2, &never, &given()),
        row(
            Code::Stale,
            "The piece `read` is cut from the revision 2, and its project's plan has no accepted revision: accept one first."
        )
    );
    assert_eq!(refused("read", 2, &held_turns, &given()), held);
    assert_eq!(refused("read", 1, &held_turns, &given()), stale);
    assert_eq!(refused("read", 2, &held_turns, &cut), held);
    assert_eq!(
        refused("read", 2, &project(), &cut),
        row(
            Code::PieceAlreadyCut,
            "The piece `read` is cut already, as the card 00000000-0000-0000-0000-000000000064: a piece is cut once."
        )
    );
}

/// A piece is cut only when it is ready: one that the revision does not hold, one with no brief, and one that needs a piece that has not landed or a milestone that has not passed are refused.
///
/// Scenario: cuts from the tests' revision beside its project: of `ghost`; of `later`; and of `export` with nothing cut, where `read` landed and `pilot` has no check, and where `pilot` passed and nothing is cut.
///
/// Expected behavior:
/// - `ghost` is `no_such_move`, and `later` `no_brief`, each with its sentence;
/// - `export` is `no_such_move`, naming what it waits for: `read` and `pilot`, then `pilot` alone, then `read` alone.
#[test]
fn a_piece_is_cut_only_when_it_is_ready() {
    assert_eq!(
        refused("ghost", 2, &project(), &given()),
        row(
            Code::NoSuchMove,
            "The piece `ghost` is no piece of the revision 2: cut one that it holds."
        )
    );
    assert_eq!(
        refused("later", 2, &project(), &given()),
        row(
            Code::NoBrief,
            "The piece `later` has no brief, so it is coarse: give it one in a revision of the plan, and accept that revision."
        )
    );
    assert_eq!(
        refused("export", 2, &project(), &given()),
        row(
            Code::NoSuchMove,
            "The piece `export` is cut once what it needs has landed or passed, and this has not: `read`, `pilot`."
        )
    );
    assert_eq!(
        refused(
            "export",
            2,
            &project(),
            &PlanGiven {
                milestones: BTreeMap::new(),
                ..read_landed()
            }
        ),
        row(
            Code::NoSuchMove,
            "The piece `export` is cut once what it needs has landed or passed, and this has not: `pilot`."
        )
    );
    assert_eq!(
        refused(
            "export",
            2,
            &project(),
            &PlanGiven {
                cut: BTreeMap::new(),
                ..read_landed()
            }
        ),
        row(
            Code::NoSuchMove,
            "The piece `export` is cut once what it needs has landed or passed, and this has not: `read`."
        )
    );
}

/// The ready pieces of the newest accepted revision come in the revision's order, which is not the order of their ids, and a piece that is not ready is left out.
///
/// Scenario: beside the tests' project with nothing cut, a revision that holds, in this order, `read`, `later`, which has no brief, `write` and `audit`, each with a brief and needing nothing.
///
/// Expected behavior:
/// - the ready pieces are `read`, `write` and `audit`, in this order.
#[test]
fn the_ready_pieces_come_in_the_revisions_order() {
    let pieces = r#"
[[piece]]
id = "read"
title = "Read"
done_when = "Read."
brief = "Read the log."

[[piece]]
id = "later"
title = "Later"
done_when = "Later."

[[piece]]
id = "write"
title = "Write"
done_when = "Written."
brief = "Write the log."

[[piece]]
id = "audit"
title = "Audit"
done_when = "Audited."
brief = "Audit the log."
"#;

    assert_eq!(
        ready(&plan(&format!("{LEAST}{pieces}")), &given()),
        [named("read"), named("write"), named("audit")]
    );
}

/// A cut of a piece that is cut already is refused `piece_already_cut` before it is asked whether the revision holds the piece, so a piece cut already that the revision dropped is refused as cut already.
///
/// Scenario: beside the tests' project, where the piece `gone` of an earlier revision is cut, as the 100th card, in working, `gone` is cut from the tests' revision, the newest accepted, which does not hold it.
///
/// Expected behavior:
/// - it answers `piece_already_cut`, "The piece `gone` is cut already, as the card 00000000-0000-0000-0000-000000000064: a piece is cut once.".
#[test]
fn a_piece_cut_already_that_the_revision_dropped_is_refused_as_cut_already() {
    let gone = PlanGiven {
        cut: cut_one(
            &format!(
                "{LEAST}\n[[piece]]\nid = \"gone\"\ntitle = \"Gone\"\nproves = [1]\nbrief = \"Go.\"\n"
            ),
            "gone",
            Role::Working,
        ),
        ..given()
    };

    assert_eq!(
        refused("gone", 2, &project(), &gone),
        row(
            Code::PieceAlreadyCut,
            "The piece `gone` is cut already, as the card 00000000-0000-0000-0000-000000000064: a piece is cut once."
        )
    );
}
