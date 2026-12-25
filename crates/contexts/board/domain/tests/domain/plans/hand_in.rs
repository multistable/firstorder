// SPDX-License-Identifier: Apache-2.0
//! The judging of a plan at hand-in: each refusal from the smallest plan that earns it, every problem at once in one refusal, and the circles of what pieces and milestones need.

use std::num::NonZeroU32;

use firstorder_board_domain::{PlanGiven, judge_hand_in};
use serde_json::json;
use wire::Sample;
use wire::board::plan::Plan;
use wire::board::{CheckState, Role};

use super::{LEAST, checks, cut_as, each, given, plan, problems, refused, said};

/// A plan that says what a plan must, and whose every id names something, answers no problem.
///
/// Scenario: the least plan, a first plan, is handed in beside the tests' project, which holds no plan yet; and the plan of the published samples that says every part, written against the revision 4, beside the same project whose newest revision is the 4th. Of neither is anything cut, and nothing has passed.
///
/// Expected behavior:
/// - neither is refused.
#[test]
fn a_plan_that_holds_answers_no_problem() {
    let whole = &Plan::samples()[0];
    let fourth = PlanGiven {
        newest: NonZeroU32::new(4),
        ..given()
    };

    assert_eq!(judge_hand_in(&plan(LEAST), &given()), None);
    assert_eq!(judge_hand_in(whole, &fourth), None);
}

/// Each refusal of a plan at hand-in is given by the smallest plan that earns it, at the value that it is said of, and a plan with one fault is refused of that fault's own code.
///
/// Scenario: the least plan, each time with one fault: no aim; an aim of spaces; nothing said of what keeps the work from users; no criterion; a criterion's number twice; a piece's id twice; a piece's id taken again by a milestone; a piece that neither proves nor says when it is done; a piece that says when it is done in spaces alone; a piece that proves criterion 9; a milestone that asks for criterion 9; a piece that needs `ghost`; a milestone that follows `ghost`; a milestone that follows a milestone.
///
/// Expected behavior:
/// - each is refused of the code of its one problem, which it holds, as the board's law of the plan at hand-in states it: `plan_without_aim` at `/aim` twice; `plan_without_behind` at `/behind`; `plan_without_proof` at `/criterion`; `plan_shape` at `/criterion/1/number`, `/piece/1/id` and `/milestone/0/id`; `piece_without_proof` at `/piece/0` twice; `criterion_unknown` at `/piece/0/proves/0` and `/milestone/0/criteria/0`; `piece_needs_unknown` at `/piece/0/needs/0`; `milestone_follows_unknown` at `/milestone/0/after/0` and `/milestone/1/after/0`.
#[test]
fn each_refusal_is_given_by_the_smallest_plan_that_earns_it() {
    let piece = "\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nproves = [1]\n";
    let cases = [
        (
            LEAST.replace("aim = \"The log can be exported.\"\n", ""),
            said("plan_without_aim", "/aim"),
        ),
        (
            LEAST.replace("The log can be exported.", "   "),
            said("plan_without_aim", "/aim"),
        ),
        (
            LEAST.replace("behind = \"nothing: it has no users yet\"\n", ""),
            said("plan_without_behind", "/behind"),
        ),
        (
            "v = 2\naim = \"a\"\nbehind = \"b\"\n".to_owned(),
            said("plan_without_proof", "/criterion"),
        ),
        (
            format!("{LEAST}[[criterion]]\nnumber = 1\nsays = \"Again.\"\noracle = \"trial\"\n"),
            said("plan_shape", "/criterion/1/number"),
        ),
        (
            format!("{LEAST}{piece}{piece}"),
            said("plan_shape", "/piece/1/id"),
        ),
        (
            format!("{LEAST}{piece}\n[[milestone]]\nid = \"one\"\ntitle = \"One\"\n"),
            said("plan_shape", "/milestone/0/id"),
        ),
        (
            format!("{LEAST}\n[[piece]]\nid = \"one\"\ntitle = \"One\"\n"),
            said("piece_without_proof", "/piece/0"),
        ),
        (
            format!("{LEAST}\n[[piece]]\nid = \"one\"\ntitle = \"One\"\ndone_when = \"  \"\n"),
            said("piece_without_proof", "/piece/0"),
        ),
        (
            format!("{LEAST}\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nproves = [9]\n"),
            said("criterion_unknown", "/piece/0/proves/0"),
        ),
        (
            format!("{LEAST}\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\ncriteria = [9]\n"),
            said("criterion_unknown", "/milestone/0/criteria/0"),
        ),
        (
            format!("{LEAST}{}needs = [\"ghost\"]\n", piece.trim_start()),
            said("piece_needs_unknown", "/piece/0/needs/0"),
        ),
        (
            format!("{LEAST}\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\nafter = [\"ghost\"]\n"),
            said("milestone_follows_unknown", "/milestone/0/after/0"),
        ),
        (
            format!(
                "{LEAST}\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\n\n[[milestone]]\nid = \"n\"\ntitle = \"N\"\nafter = [\"m\"]\n"
            ),
            said("milestone_follows_unknown", "/milestone/1/after/0"),
        ),
    ];

    for (text, expected) in cases {
        assert_eq!(
            refused(&text, &given())["code"],
            json!(expected.0),
            "{text}"
        );
        assert_eq!(problems(&text, &given()), [expected], "{text}");
    }
}

/// A plan with three faults is refused once, with its three problems in the order that the law states, each whole, and of the code of the first.
///
/// Scenario: a plan with no aim whose one piece proves criterion 9 and needs `ghost` is handed in.
///
/// Expected behavior:
/// - it is refused `plan_without_aim`, of the class `invalid`, not to be retried, its message the number of problems and the first, as "The plan has 3 problems, each in `details`; the first is at `/aim`: …";
/// - its details hold `plan_without_aim` at `/aim`, then `criterion_unknown` at `/piece/0/proves/0`, then `piece_needs_unknown` at `/piece/0/needs/0`, each in no file, with the sentence that the law's refusal words: what is missing or unknown, and what to write instead.
#[test]
fn a_plan_with_three_faults_answers_three_problems() {
    let text = format!(
        "{}\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nproves = [9]\nneeds = [\"ghost\"]\n",
        LEAST.replace("aim = \"The log can be exported.\"\n", "")
    );
    let problem = |code: &str, pointer: &str, message: &str| json!({"code": code, "location": "value", "pointer": pointer, "message": message});

    assert_eq!(
        refused(&text, &given()),
        json!({
            "code": "plan_without_aim",
            "class": "invalid",
            "message": "The plan has 3 problems, each in `details`; the first is at `/aim`: The plan says no aim: write in `aim` what will be true when its project is done.",
            "retryable": false,
            "details": {"problems": [
                problem(
                    "plan_without_aim",
                    "/aim",
                    "The plan says no aim: write in `aim` what will be true when its project is done."
                ),
                problem(
                    "criterion_unknown",
                    "/piece/0/proves/0",
                    "The piece `one` proves the criterion 9, which the plan does not hold: name one of its criteria."
                ),
                problem(
                    "piece_needs_unknown",
                    "/piece/0/needs/0",
                    "The piece `one` needs `ghost`, which is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed: name one of those."
                ),
            ]},
        })
    );
}

/// A piece may need a piece that is cut already, or a milestone that has passed, though the plan no longer lists either; and a milestone may follow a piece that is cut.
///
/// Scenario: a plan whose piece needs `written` and `pilot`, and whose milestone follows `written`, none of which it lists, is handed in twice: beside a project of which nothing is cut and nothing has passed, and beside one where the piece `written` is cut and the milestone `pilot` has passed.
///
/// Expected behavior:
/// - the first answers `piece_needs_unknown` at `/piece/0/needs/0` and `/piece/0/needs/1`, and `milestone_follows_unknown` at `/milestone/0/after/0`;
/// - the second answers none.
#[test]
fn a_piece_may_need_what_is_cut_or_has_passed() {
    let text = format!(
        "{LEAST}\n[[piece]]\nid = \"read\"\ntitle = \"Read\"\nproves = [1]\nneeds = [\"written\", \"pilot\"]\n\n[[milestone]]\nid = \"done\"\ntitle = \"Done\"\nafter = [\"written\"]\n"
    );
    let cut = cut_as(
        &format!("{LEAST}\n[[piece]]\nid = \"written\"\ntitle = \"Write\"\nproves = [1]\n"),
        Role::Working,
    );
    let beside = PlanGiven {
        cut,
        milestones: checks(&[("pilot", CheckState::Passed)]),
        ..given()
    };

    assert_eq!(
        problems(&text, &given()),
        [
            said("piece_needs_unknown", "/piece/0/needs/0"),
            said("piece_needs_unknown", "/piece/0/needs/1"),
            said("milestone_follows_unknown", "/milestone/0/after/0"),
        ]
    );
    assert_eq!(problems(&text, &beside), []);
}

/// Pieces and milestones that need one another in a circle are found as one circle, a circle through a milestone among them, and a piece that needs itself as a circle of one.
///
/// Scenario: three plans are handed in: one whose piece `a` needs the milestone `m`, which follows `a`; one whose pieces `a`, `b` and `c` need `b`, `c` and `a`, beside a piece `d` that needs `a` and is in no circle; and one whose piece `a` needs itself. Then a plan whose piece `b` needs `a`, and whose milestone `m` follows `b`, with no circle.
///
/// Expected behavior:
/// - the first answers one `piece_cycle`, at `/piece/0/needs`: "The piece `a` and the milestone `m` need one another in a circle, so none of them is ever cut: drop one of their needs.";
/// - the second answers one `piece_cycle`, at `/piece/0/needs`, that names the pieces `a`, `b` and `c` and not `d`;
/// - the third answers one `piece_cycle`, at `/piece/0/needs`: "The piece `a` needs itself, so it is never cut: drop it from what it needs.";
/// - the fourth answers none.
#[test]
fn a_circle_through_a_milestone_is_found_as_a_circle() {
    let piece = |id: &str, needs: &str| {
        format!("\n[[piece]]\nid = \"{id}\"\ntitle = \"T\"\nproves = [1]\nneeds = [{needs}]\n")
    };
    let milestone = "\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\n";
    let through = format!("{LEAST}{}{milestone}after = [\"a\"]\n", piece("a", "\"m\""));
    let three = format!(
        "{LEAST}{}{}{}{}",
        piece("a", "\"b\""),
        piece("b", "\"c\""),
        piece("c", "\"a\""),
        piece("d", "\"a\"")
    );
    let itself = format!("{LEAST}{}", piece("a", "\"a\""));
    let chain = format!(
        "{LEAST}{}{}{milestone}after = [\"b\"]\n",
        piece("a", ""),
        piece("b", "\"a\"")
    );
    let messages = |text: &str| -> Vec<(String, String, String)> {
        each(&refused(text, &given()), |problem| {
            (
                problem["pointer"].as_str().unwrap().to_owned(),
                problem["message"].as_str().unwrap().to_owned(),
            )
        })
        .into_iter()
        .map(|(code, (pointer, message))| (code, pointer, message))
        .collect()
    };
    let cycle = |message: &str| {
        (
            "piece_cycle".to_owned(),
            "/piece/0/needs".to_owned(),
            message.to_owned(),
        )
    };

    assert_eq!(
        messages(&through),
        [cycle(
            "The piece `a` and the milestone `m` need one another in a circle, so none of them is ever cut: drop one of their needs."
        )]
    );
    assert_eq!(
        messages(&three),
        [cycle(
            "The piece `a`, the piece `b` and the piece `c` need one another in a circle, so none of them is ever cut: drop one of their needs."
        )]
    );
    assert_eq!(
        messages(&itself),
        [cycle(
            "The piece `a` needs itself, so it is never cut: drop it from what it needs."
        )]
    );
    assert_eq!(messages(&chain), []);
}

/// A plan that earns a refusal of each group is answered in the order that the law states: the plan's own, the ids named twice, piece by piece, milestone by milestone, then the circles.
///
/// Scenario: a plan with no aim names criterion 1 twice; its piece `a` neither proves nor says when it is done, and needs `ghost` and itself; its piece `b` proves criterion 9 and needs `ghost`; its milestone `m` follows `ghost` and asks for criterion 9.
///
/// Expected behavior:
/// - it answers, in this order: `plan_without_aim` at `/aim`; `plan_shape` at `/criterion/1/number`; `piece_without_proof` at `/piece/0`; `piece_needs_unknown` at `/piece/0/needs/0`; `criterion_unknown` at `/piece/1/proves/0`; `piece_needs_unknown` at `/piece/1/needs/0`; `milestone_follows_unknown` at `/milestone/0/after/0`; `criterion_unknown` at `/milestone/0/criteria/0`; `piece_cycle` at `/piece/0/needs`.
#[test]
fn the_refusals_come_in_the_order_that_the_law_states() {
    let text = format!(
        "{}[[criterion]]\nnumber = 1\nsays = \"Again.\"\noracle = \"trial\"\n\n[[piece]]\nid = \"a\"\ntitle = \"A\"\nneeds = [\"ghost\", \"a\"]\n\n[[piece]]\nid = \"b\"\ntitle = \"B\"\nproves = [9]\nneeds = [\"ghost\"]\n\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\nafter = [\"ghost\"]\ncriteria = [9]\n",
        LEAST.replace("aim = \"The log can be exported.\"\n", "")
    );

    assert_eq!(
        problems(&text, &given()),
        [
            said("plan_without_aim", "/aim"),
            said("plan_shape", "/criterion/1/number"),
            said("piece_without_proof", "/piece/0"),
            said("piece_needs_unknown", "/piece/0/needs/0"),
            said("criterion_unknown", "/piece/1/proves/0"),
            said("piece_needs_unknown", "/piece/1/needs/0"),
            said("milestone_follows_unknown", "/milestone/0/after/0"),
            said("criterion_unknown", "/milestone/0/criteria/0"),
            said("piece_cycle", "/piece/0/needs"),
        ]
    );
}
