// SPDX-License-Identifier: Apache-2.0
//! The judging of a plan at hand-in beside its project's facts: the policy's ceiling, the card's asks, the ids that earlier revisions dropped, the pieces cut already, the board's types, the declared tags, and the people who may sign.

use firstorder_board_domain::{Declared, PlanGiven, Setter, judge_hand_in};
use serde_json::json;
use wire::access::Kind;
use wire::board::TagName;
use wire::board::plan::Id;

use super::{LEAST, given, plan, problems, said, written};
use crate::fixtures::declared;

/// A piece that the tests add to the least plan: `one`, which proves criterion 1.
const ONE: &str = "\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nproves = [1]\n";

/// A milestone that the tests add to the least plan: `m`, which its project's owner signs.
const M: &str = "\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\n";

/// Returns the declared tag `name` of the group `area`, with no other effect.
fn of_area(name: &str) -> (TagName, Declared) {
    (
        name.parse().unwrap(),
        Declared {
            group: Some(serde_json::from_value(json!("area")).unwrap()),
            ..declared()
        },
    )
}

/// Each refusal of a plan beside its project's facts is given by the smallest plan that earns it, at the value that it is said of.
///
/// Scenario: beside the tests' project, the least plan, each time with one fault: a budget of 1001 over the ceiling of 1000; a decision on the ask 8 of a card of seven; a decision on the ask 7 that reverses the ask 9; a piece, and then a milestone, whose id an earlier revision dropped; the piece `one`, cut as it is, now retitled; a piece of the type `chore`; a piece that names its plain tag twice; a piece with two declared tags of one group; a milestone signed by the owner of a project with none; a milestone signed by the person numbered 9, who is none of the organisation's.
///
/// Expected behavior:
/// - each answers its one problem, as the board's law of the plan at hand-in states it: `budget_over_ceiling` at `/budget`; `decision_unknown` at `/decision/0/ask` and `/decision/0/reverses/0`; `piece_id_reused` at `/piece/0/id` and `/milestone/0/id`; `piece_already_cut` at `/piece/0`; `type_unknown` at `/piece/0/type`; `duplicate` and `tag_conflict` at `/piece/0/tags/1`; `signer_unknown` at `/milestone/0/signs` twice.
#[test]
fn each_refusal_beside_the_project_is_given_by_the_smallest_plan_that_earns_it() {
    let dropped = PlanGiven {
        dropped: ["one".parse::<Id>().unwrap(), "m".parse().unwrap()].into(),
        ..given()
    };
    let cut = PlanGiven {
        cut: plan(&format!("{LEAST}{ONE}"))
            .piece
            .into_iter()
            .map(|piece| (piece.id.clone(), piece))
            .collect(),
        ..given()
    };
    let areas = PlanGiven {
        tags: [of_area("area:log"), of_area("area:read")].into(),
        ..given()
    };
    let ownerless = PlanGiven {
        owner: None,
        ..given()
    };
    let cases = [
        (
            LEAST.replace("v = 2\n", "v = 2\nbudget = 1001\n"),
            given(),
            said("budget_over_ceiling", "/budget"),
        ),
        (
            format!("{LEAST}\n[[decision]]\nask = 8\n"),
            given(),
            said("decision_unknown", "/decision/0/ask"),
        ),
        (
            format!("{LEAST}\n[[decision]]\nask = 7\nreverses = [9]\n"),
            given(),
            said("decision_unknown", "/decision/0/reverses/0"),
        ),
        (
            format!("{LEAST}{ONE}"),
            dropped.clone(),
            said("piece_id_reused", "/piece/0/id"),
        ),
        (
            format!("{LEAST}{M}"),
            dropped,
            said("piece_id_reused", "/milestone/0/id"),
        ),
        (
            format!("{LEAST}{}", ONE.replace("\"One\"", "\"One, again\"")),
            cut,
            said("piece_already_cut", "/piece/0"),
        ),
        (
            format!("{LEAST}{ONE}type = \"chore\"\n"),
            given(),
            said("type_unknown", "/piece/0/type"),
        ),
        (
            format!("{LEAST}{ONE}tags = [\"log\", \"log\"]\n"),
            given(),
            said("duplicate", "/piece/0/tags/1"),
        ),
        (
            format!("{LEAST}{ONE}tags = [\"area:log\", \"area:read\"]\n"),
            areas,
            said("tag_conflict", "/piece/0/tags/1"),
        ),
        (
            format!("{LEAST}{M}"),
            ownerless,
            said("signer_unknown", "/milestone/0/signs"),
        ),
        (
            format!("{LEAST}{M}signs = \"00000000-0000-0000-0000-000000000009\"\n"),
            given(),
            said("signer_unknown", "/milestone/0/signs"),
        ),
    ];

    for (text, beside, expected) in cases {
        assert_eq!(problems(&text, &beside), [expected], "{text}");
    }
}

/// What a project gives beside its plan lets the plan be handed in where it holds: a budget at the ceiling, a cut piece carried as it was cut, a member's signature, and a tag that only an engineer or its setters may set.
///
/// Scenario: beside the tests' project, with the piece `one` cut as the least plan with it writes it and a declared tag `area:log` that only an investigation's turn may set besides an engineer, the least plan is handed in with a budget of 1000, the piece `one` as it was cut, a piece `two` of the type `change` that carries `area:log`, and a milestone signed by the person numbered 4; then the same plan beside a project that sets no ceiling and asks for a budget of a million.
///
/// Expected behavior:
/// - both answer no problem: the tag is judged as an engineer's, since an engineer accepts the plan.
#[test]
fn what_the_project_gives_lets_a_plan_that_holds_be_handed_in() {
    let tag: TagName = "area:log".parse().unwrap();
    let beside = PlanGiven {
        cut: plan(&format!("{LEAST}{ONE}"))
            .piece
            .into_iter()
            .map(|piece| (piece.id.clone(), piece))
            .collect(),
        tags: [(
            tag,
            Declared {
                setters: vec![Setter::Kind(Kind::Investigate)],
                ..declared()
            },
        )]
        .into(),
        ..given()
    };
    let text = |budget: u32| {
        format!(
            "{}{ONE}\n[[piece]]\nid = \"two\"\ntitle = \"Two\"\nproves = [1]\ntype = \"change\"\ntags = [\"area:log\"]\n{M}signs = \"00000000-0000-0000-0000-000000000004\"\n",
            LEAST.replace("v = 2\n", &format!("v = 2\nbudget = {budget}\n"))
        )
    };
    let unbounded = PlanGiven {
        ceiling: None,
        ..beside.clone()
    };

    assert_eq!(problems(&text(1000), &beside), []);
    assert_eq!(problems(&text(1_000_000), &unbounded), []);
}

/// The refusals beside a project's facts say what is wrong and how to mend it, and those of a revision against what its project already did are of the class `conflict`.
///
/// Scenario: beside a project with no owner whose card holds no ask, whose earlier revision dropped `one` and whose board takes `change` alone, a plan is handed in with a decision on the ask 1, a piece `one` of the type `chore`, and a milestone `m` that its owner signs.
///
/// Expected behavior:
/// - it answers, in this order: `decision_unknown`, invalid, "The decision names the ask 1, and the project's card holds no ask: name an ask of the card by its number, from 1."; `piece_id_reused`, conflict, "The id `one` was dropped by an earlier revision of the plan, and an id is never taken again: give the piece an id of its own."; `type_unknown`, invalid, "The piece `one` is of the type `chore`, which its board does not take: give it one of `change`."; `signer_unknown`, invalid, "The milestone `m` is signed by the project's owner, and the project has none: name in `signs` a person of the organisation, by their id, or give the project an owner first.".
#[test]
fn the_refusals_beside_the_project_say_how_to_mend_the_plan() {
    let beside = PlanGiven {
        owner: None,
        asks: 0,
        dropped: ["one".parse::<Id>().unwrap()].into(),
        ..given()
    };
    let text = format!("{LEAST}\n[[decision]]\nask = 1\n{ONE}type = \"chore\"\n{M}");

    let found: Vec<_> = judge_hand_in(&plan(&text), &beside)
        .iter()
        .map(written)
        .map(|written| {
            (
                written["code"].as_str().unwrap().to_owned(),
                written["class"].as_str().unwrap().to_owned(),
                written["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect();

    let row = |code: &str, class: &str, message: &str| {
        (code.to_owned(), class.to_owned(), message.to_owned())
    };
    assert_eq!(
        found,
        [
            row(
                "decision_unknown",
                "invalid",
                "The decision names the ask 1, and the project's card holds no ask: name an ask of the card by its number, from 1."
            ),
            row(
                "piece_id_reused",
                "conflict",
                "The id `one` was dropped by an earlier revision of the plan, and an id is never taken again: give the piece an id of its own."
            ),
            row(
                "type_unknown",
                "invalid",
                "The piece `one` is of the type `chore`, which its board does not take: give it one of `change`."
            ),
            row(
                "signer_unknown",
                "invalid",
                "The milestone `m` is signed by the project's owner, and the project has none: name in `signs` a person of the organisation, by their id, or give the project an owner first."
            ),
        ]
    );
}
