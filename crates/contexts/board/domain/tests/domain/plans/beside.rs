// SPDX-License-Identifier: Apache-2.0
//! The judging of a plan at hand-in beside its project's facts: the ceiling of a budget, the card's asks, the ids and the criteria's numbers that earlier revisions dropped, the pieces cut already, the board's types, the declared tags, and the people who may sign.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use firstorder_board_domain::{Declared, PlanGiven, Setter};
use serde_json::json;
use wire::access::Kind;
use wire::board::plan::Id;
use wire::board::{Role, TagId};

use super::{LEAST, cut_as, each, given, problems, refused, said, taking};
use crate::fixtures::declared;

/// A piece that the tests add to the least plan: `one`, which proves criterion 1.
const ONE: &str = "\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nproves = [1]\n";

/// A milestone that the tests add to the least plan: `m`, which its project's owner signs.
const M: &str = "\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\n";

/// What the tests add to a milestone so that the person numbered 9, who is none of the organisation's, signs it.
const SIGNED_BY_9: &str = "signs = \"00000000-0000-0000-0000-000000000009\"\n";

/// Returns the declared tag `id` of the group `area`, with no other effect.
fn of_area(id: &str) -> (TagId, Declared) {
    (
        id.parse().unwrap(),
        Declared {
            group: Some(serde_json::from_value(json!("area")).unwrap()),
            ..declared()
        },
    )
}

/// Each refusal of a plan beside its project's facts is given by the smallest plan that earns it, at the value that it is said of.
///
/// Scenario: beside the tests' project, the least plan, each time with one fault: a budget of 1001 over the ceiling of 1000; a decision on the ask 8 of a card of seven; a decision on the ask 7 that reverses the ask 9; a piece, and then a milestone, whose id an earlier revision dropped; the piece `one`, cut as it is, now retitled; a piece of the type `chore`; a piece that names its plain tag twice; a piece with two declared tags of one group; a piece with the tag `paused`; a milestone signed by the person numbered 9, who is none of the organisation's.
///
/// Expected behavior:
/// - each is refused of the code of its one problem, which it holds, as the board's law of the plan at hand-in states it: `budget_over_ceiling` at `/budget`; `decision_unknown` at `/decision/0/ask` and `/decision/0/reverses/0`; `piece_id_reused` at `/piece/0/id` and `/milestone/0/id`; `piece_already_cut` at `/piece/0`; `type_unknown` at `/piece/0/type`; `duplicate` and `tag_conflict` at `/piece/0/tags/1`; `reserved_tag` at `/piece/0/tags/0`; `signer_unknown` at `/milestone/0/signs`.
#[test]
fn each_refusal_beside_the_project_is_given_by_the_smallest_plan_that_earns_it() {
    let dropped = PlanGiven {
        dropped_ids: ["one".parse::<Id>().unwrap(), "m".parse().unwrap()].into(),
        ..given()
    };
    let cut = PlanGiven {
        cut: cut_as(&format!("{LEAST}{ONE}"), Role::Working),
        ..given()
    };
    let areas = PlanGiven {
        tags: [of_area("area-log"), of_area("area-read")].into(),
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
            format!("{LEAST}{ONE}tags = [\"area-log\", \"area-read\"]\n"),
            areas,
            said("tag_conflict", "/piece/0/tags/1"),
        ),
        (
            format!("{LEAST}{ONE}tags = [\"paused\"]\n"),
            given(),
            said("reserved_tag", "/piece/0/tags/0"),
        ),
        (
            format!("{LEAST}{M}{SIGNED_BY_9}"),
            given(),
            said("signer_unknown", "/milestone/0/signs"),
        ),
    ];

    for (text, beside, expected) in cases {
        assert_eq!(refused(&text, &beside)["code"], json!(expected.0), "{text}");
        assert_eq!(problems(&text, &beside), [expected], "{text}");
    }
}

/// A milestone that its project's owner signs is never refused for its signer, since every project has an owner, whoever the organisation's people are.
///
/// Scenario: beside the tests' project, and then beside one whose organisation has no person, the least plan with the milestone `m` is handed in twice: with no signer named, which its project's owner signs; and with `owner` named as its signer.
///
/// Expected behavior:
/// - none of the four answers a problem.
#[test]
fn a_milestone_that_the_owner_signs_is_never_refused_for_its_signer() {
    let nobody = PlanGiven {
        people: BTreeSet::new(),
        ..given()
    };
    let unnamed = format!("{LEAST}{M}");
    let named = format!("{LEAST}{M}signs = \"owner\"\n");

    for beside in [given(), nobody] {
        assert_eq!(problems(&unnamed, &beside), []);
        assert_eq!(problems(&named, &beside), []);
    }
}

/// A plan that was not written against its project's newest revision is refused `stale`, at its `on`, and one written against it is not.
///
/// Scenario: beside the tests' project, the least plan is handed in five times: written against the revision 3 where the project's newest is the 4th; written against the revision 5, which the project does not hold yet, where its newest is the 4th; written against none where the project's newest is the 4th; written against the revision 4 where the project holds no plan; and written against the revision 4 where the project's newest is the 4th.
///
/// Expected behavior:
/// - the first four each answer `stale` at `/on`, as the board's law of the plan at hand-in states it: an `on` before the newest revision and one after it alike;
/// - the fifth answers no problem.
#[test]
fn a_plan_not_written_against_the_newest_revision_is_stale() {
    let fourth = PlanGiven {
        newest: NonZeroU32::new(4),
        ..given()
    };
    let on = |revision: u32| LEAST.replace("v = 2\n", &format!("v = 2\non = {revision}\n"));

    assert_eq!(problems(&on(3), &fourth), [said("stale", "/on")]);
    assert_eq!(problems(&on(5), &fourth), [said("stale", "/on")]);
    assert_eq!(problems(LEAST, &fourth), [said("stale", "/on")]);
    assert_eq!(problems(&on(4), &given()), [said("stale", "/on")]);
    assert_eq!(problems(&on(4), &fourth), []);
}

/// A plan that earns every refusal of the law at once, of the plan alone and beside its project, is answered in the order that the law states.
///
/// Scenario: beside the tests' project, whose newest revision is the 4th, where the piece `one` is cut as the least plan with it writes it, an earlier revision dropped `gone`, and `area-log` and `area-read` are declared tags of one group, a plan is handed in written against the revision 3, with no aim, nothing said of what keeps the work from users, no criterion, a budget of 1001 and a decision on the ask 8. Its piece `one` is retitled, proves nothing and needs `ghost`. Its piece `two` proves nothing, is of the type `chore`, carries the tags `log`, `log`, `area-log` and `area-read`, and needs the milestone `m` and `ghost`. Its piece `gone` proves criterion 9 and needs `ghost`. A fourth piece takes the id `two` again. Its milestone `m` follows `two` and `ghost`, asks for criterion 9, and is signed by the person numbered 9.
///
/// Expected behavior:
/// - it answers, in this order: `stale` at `/on`; `plan_without_aim` at `/aim`; `plan_without_behind` at `/behind`; `plan_without_proof` at `/criterion`; `budget_over_ceiling` at `/budget`; `decision_unknown` at `/decision/0/ask`; `plan_shape` at `/piece/3/id`; `piece_id_reused` at `/piece/2/id`;
/// - then the piece `one`'s: `piece_already_cut` at `/piece/0`, `piece_without_proof` at `/piece/0`, `piece_needs_unknown` at `/piece/0/needs/0`;
/// - then the piece `two`'s: `piece_without_proof` at `/piece/1`, `piece_needs_unknown` at `/piece/1/needs/1`, `type_unknown` at `/piece/1/type`, `duplicate` at `/piece/1/tags/1`, `tag_conflict` at `/piece/1/tags/3`;
/// - then the piece `gone`'s: `criterion_unknown` at `/piece/2/proves/0`, `piece_needs_unknown` at `/piece/2/needs/0`;
/// - so one piece answers, in the law's order, each two of its steps that stand next to each other and that one piece can earn: a change to a cut piece before no proof; no proof before an id that it needs; a criterion that it proves before an id that it needs; an id that it needs before its type, and its type before its tags;
/// - then the milestone `m`'s: `milestone_follows_unknown` at `/milestone/0/after/1`, `criterion_unknown` at `/milestone/0/criteria/0`, `signer_unknown` at `/milestone/0/signs`;
/// - then `piece_cycle` at `/piece/1/needs`, for the piece `two` and the milestone `m`;
/// - all in one refusal, of the code of the first, `stale`.
#[test]
fn every_refusal_of_the_law_comes_in_the_order_that_it_states() {
    let beside = PlanGiven {
        cut: cut_as(&format!("{LEAST}{ONE}"), Role::Working),
        dropped_ids: ["gone".parse::<Id>().unwrap()].into(),
        tags: [of_area("area-log"), of_area("area-read")].into(),
        newest: NonZeroU32::new(4),
        ..given()
    };
    let text = concat!(
        "v = 2\non = 3\nbudget = 1001\n",
        "\n[[decision]]\nask = 8\n",
        "\n[[piece]]\nid = \"one\"\ntitle = \"One, again\"\nneeds = [\"ghost\"]\n",
        "\n[[piece]]\nid = \"two\"\ntitle = \"Two\"\ntype = \"chore\"\n",
        "tags = [\"log\", \"log\", \"area-log\", \"area-read\"]\nneeds = [\"m\", \"ghost\"]\n",
        "\n[[piece]]\nid = \"gone\"\ntitle = \"Gone\"\nproves = [9]\nneeds = [\"ghost\"]\n",
        "\n[[piece]]\nid = \"two\"\ntitle = \"Two, again\"\ndone_when = \"it is written\"\n",
        "\n[[milestone]]\nid = \"m\"\ntitle = \"M\"\nafter = [\"two\", \"ghost\"]\ncriteria = [9]\n",
        "signs = \"00000000-0000-0000-0000-000000000009\"\n",
    );

    assert_eq!(
        problems(text, &beside),
        [
            said("stale", "/on"),
            said("plan_without_aim", "/aim"),
            said("plan_without_behind", "/behind"),
            said("plan_without_proof", "/criterion"),
            said("budget_over_ceiling", "/budget"),
            said("decision_unknown", "/decision/0/ask"),
            said("plan_shape", "/piece/3/id"),
            said("piece_id_reused", "/piece/2/id"),
            said("piece_already_cut", "/piece/0"),
            said("piece_without_proof", "/piece/0"),
            said("piece_needs_unknown", "/piece/0/needs/0"),
            said("piece_without_proof", "/piece/1"),
            said("piece_needs_unknown", "/piece/1/needs/1"),
            said("type_unknown", "/piece/1/type"),
            said("duplicate", "/piece/1/tags/1"),
            said("tag_conflict", "/piece/1/tags/3"),
            said("criterion_unknown", "/piece/2/proves/0"),
            said("piece_needs_unknown", "/piece/2/needs/0"),
            said("milestone_follows_unknown", "/milestone/0/after/1"),
            said("criterion_unknown", "/milestone/0/criteria/0"),
            said("signer_unknown", "/milestone/0/signs"),
            said("piece_cycle", "/piece/1/needs"),
        ]
    );
    assert_eq!(refused(text, &beside)["code"], json!("stale"));
}

/// A criterion's number that an earlier revision dropped is refused at that number, after each id that an earlier revision dropped and before each piece's problems; a number that no revision dropped is not.
///
/// Scenario: beside the tests' project, where an earlier revision dropped the criterion number 2 and the id `gone`, a plan with the criteria 1, 2 and 3 is handed in, with the piece `gone`, which proves criterion 1, and the piece `two`, which proves nothing; then the same plan beside the tests' project, where no revision dropped anything.
///
/// Expected behavior:
/// - the first answers `piece_id_reused` at `/piece/0/id`, `criterion_number_reused` at `/criterion/1/number` and `piece_without_proof` at `/piece/1`;
/// - the second answers `piece_without_proof` at `/piece/1` alone.
#[test]
fn a_criterions_number_that_an_earlier_revision_dropped_is_not_given_again() {
    let beside = PlanGiven {
        dropped_ids: ["gone".parse::<Id>().unwrap()].into(),
        dropped_criteria: [NonZeroU32::new(2).unwrap()].into(),
        ..given()
    };
    let text = format!(
        "{LEAST}{}{}{}",
        "\n[[criterion]]\nnumber = 2\nsays = \"Two.\"\noracle = \"cases\"\n",
        "\n[[criterion]]\nnumber = 3\nsays = \"Three.\"\noracle = \"cases\"\n",
        "\n[[piece]]\nid = \"gone\"\ntitle = \"Gone\"\nproves = [1]\n\n[[piece]]\nid = \"two\"\ntitle = \"Two\"\n",
    );

    assert_eq!(
        problems(&text, &beside),
        [
            said("piece_id_reused", "/piece/0/id"),
            said("criterion_number_reused", "/criterion/1/number"),
            said("piece_without_proof", "/piece/1"),
        ]
    );
    assert_eq!(
        problems(&text, &given()),
        [said("piece_without_proof", "/piece/1")]
    );
}

/// What a project gives beside its plan lets the plan be handed in where it holds: written against the newest revision, a budget at the ceiling, a cut piece carried as it was cut, a person's signature, and a tag that only an engineer or its setters may set.
///
/// Scenario: beside the tests' project, whose newest revision is the 4th, with the piece `one` cut as the least plan with it writes it and a declared tag `area-log` that only an investigation's turn may set besides an engineer, the least plan is handed in written against the revision 4, with a budget of 1000, the piece `one` as it was cut, a piece `two` of the type `change` that carries `area-log`, and a milestone signed by the person numbered 4; then the same plan beside a project that sets no ceiling and asks for a budget of a million.
///
/// Expected behavior:
/// - both answer no problem: the tag is judged as an engineer's, since an engineer accepts the plan.
#[test]
fn what_the_project_gives_lets_a_plan_that_holds_be_handed_in() {
    let tag: TagId = "area-log".parse().unwrap();
    let beside = PlanGiven {
        cut: cut_as(&format!("{LEAST}{ONE}"), Role::Working),
        tags: [(
            tag,
            Declared {
                setters: vec![Setter::Kind(Kind::Investigate)],
                ..declared()
            },
        )]
        .into(),
        newest: NonZeroU32::new(4),
        ..given()
    };
    let text = |budget: u32| {
        format!(
            "{}{ONE}\n[[piece]]\nid = \"two\"\ntitle = \"Two\"\nproves = [1]\ntype = \"change\"\ntags = [\"area-log\"]\n{M}signs = \"00000000-0000-0000-0000-000000000004\"\n",
            LEAST.replace("v = 2\n", &format!("v = 2\non = 4\nbudget = {budget}\n"))
        )
    };
    let unbounded = PlanGiven {
        ceiling: None,
        ..beside.clone()
    };

    assert_eq!(problems(&text(1000), &beside), []);
    assert_eq!(problems(&text(1_000_000), &unbounded), []);
}

/// A piece that is cut already, and that the plan carries as it was cut, is not judged again by its card's type and tags, which the board's types and the declared tags may no longer let a card be created with.
///
/// Scenario: the piece `one`, of the type `change` with the tags `area-log` and `area-read`, was cut as the least plan with it writes it; since then, its project's board takes `question` alone, and both tags are declared of one group. The least plan with `one` as it was cut is handed in beside that project, and then beside the same project where `one` is not cut.
///
/// Expected behavior:
/// - beside the project where `one` is cut, it answers no problem;
/// - beside the one where it is not, it answers `type_unknown` at `/piece/0/type` and `tag_conflict` at `/piece/0/tags/1`.
#[test]
fn a_cut_piece_carried_as_it_was_is_not_judged_by_its_cards_type_and_tags() {
    let text = format!("{LEAST}{ONE}tags = [\"area-log\", \"area-read\"]\n");
    let since = PlanGiven {
        board: taking(&["question"]),
        tags: [of_area("area-log"), of_area("area-read")].into(),
        ..given()
    };
    let cut = PlanGiven {
        cut: cut_as(&text, Role::Working),
        ..since.clone()
    };

    assert_eq!(problems(&text, &cut), []);
    assert_eq!(
        problems(&text, &since),
        [
            said("type_unknown", "/piece/0/type"),
            said("tag_conflict", "/piece/0/tags/1"),
        ]
    );
}

/// The refusals beside a project's facts say what is wrong and how to mend it, in one refusal of the code and the class of the first.
///
/// Scenario: beside a project whose newest revision is the 4th, whose card holds no ask, whose earlier revision dropped `one` and the criterion number 1, whose board takes `change` alone and whose ceiling of a budget is 1000 US dollars, a plan is handed in written against the revision 3, with a budget of 1001, a decision on the ask 1, a piece `one` of the type `chore`, and a milestone `m` signed by the person numbered 9, who is none of the organisation's.
///
/// Expected behavior:
/// - it is refused `stale`, of the class `conflict`, its message "The plan has 7 problems, each in `details`; the first is at `/on`: …";
/// - its problems are, in this order: `stale`, "The plan was written against the revision 3, and its project's newest is the revision 4: read that revision, and hand the plan in again written against it, with `on = 4`."; `budget_over_ceiling`, "The plan's budget is 1001 US dollars, above the ceiling of a budget, 1000 US dollars: give it 1000 at most."; `decision_unknown`, "The decision names the ask 1, and the project's card holds no ask: name an ask of the card by its number, from 1."; `piece_id_reused`, "The id `one` was dropped by an earlier revision of the plan, and an id is never taken again: give the piece an id of its own."; `criterion_number_reused`, "The criterion number 1 was dropped by an earlier revision of the plan, and a criterion's number is never given again: give the criterion a number of its own."; `type_unknown`, "The piece `one` is of the type `chore`, which its board does not take: give it one of `change`."; `signer_unknown`, "The milestone `m` is signed by `00000000-0000-0000-0000-000000000009`, who is no person of the organisation: name one by their id, or `owner`.".
#[test]
fn the_refusals_beside_the_project_say_how_to_mend_the_plan() {
    let beside = PlanGiven {
        asks: 0,
        dropped_ids: ["one".parse::<Id>().unwrap()].into(),
        dropped_criteria: [NonZeroU32::new(1).unwrap()].into(),
        newest: NonZeroU32::new(4),
        ..given()
    };
    let text = format!(
        "{}\n[[decision]]\nask = 1\n{ONE}type = \"chore\"\n{M}{SIGNED_BY_9}",
        LEAST.replace("v = 2\n", "v = 2\non = 3\nbudget = 1001\n")
    );

    let refusal = refused(&text, &beside);
    let found = each(&refusal, |problem| {
        problem["message"].as_str().unwrap().to_owned()
    });

    let row = |code: &str, message: &str| (code.to_owned(), message.to_owned());
    assert_eq!(refusal["code"], json!("stale"));
    assert_eq!(refusal["class"], json!("conflict"));
    assert_eq!(
        refusal["message"],
        json!(
            "The plan has 7 problems, each in `details`; the first is at `/on`: The plan was written against the revision 3, and its project's newest is the revision 4: read that revision, and hand the plan in again written against it, with `on = 4`."
        )
    );
    assert_eq!(
        found,
        [
            row(
                "stale",
                "The plan was written against the revision 3, and its project's newest is the revision 4: read that revision, and hand the plan in again written against it, with `on = 4`."
            ),
            row(
                "budget_over_ceiling",
                "The plan's budget is 1001 US dollars, above the ceiling of a budget, 1000 US dollars: give it 1000 at most."
            ),
            row(
                "decision_unknown",
                "The decision names the ask 1, and the project's card holds no ask: name an ask of the card by its number, from 1."
            ),
            row(
                "piece_id_reused",
                "The id `one` was dropped by an earlier revision of the plan, and an id is never taken again: give the piece an id of its own."
            ),
            row(
                "criterion_number_reused",
                "The criterion number 1 was dropped by an earlier revision of the plan, and a criterion's number is never given again: give the criterion a number of its own."
            ),
            row(
                "type_unknown",
                "The piece `one` is of the type `chore`, which its board does not take: give it one of `change`."
            ),
            row(
                "signer_unknown",
                "The milestone `m` is signed by `00000000-0000-0000-0000-000000000009`, who is no person of the organisation: name one by their id, or `owner`."
            ),
        ]
    );
}

/// A plan whose first problem holds against what its project already did is refused of the class `conflict`, and one whose first problem is of the plan's own values `invalid`, since the refusal takes the code of its first problem.
///
/// Scenario: beside the tests' project, the least plan with one fault each: a piece whose id an earlier revision dropped; a piece that is cut already, retitled; its criterion numbered 1 where an earlier revision dropped that number; and a budget of 1001, over the ceiling.
///
/// Expected behavior:
/// - the first is refused `piece_id_reused`, the second `piece_already_cut` and the third `criterion_number_reused`, each of the class `conflict`;
/// - the fourth is refused `budget_over_ceiling`, of the class `invalid`.
#[test]
fn a_plan_is_refused_of_the_class_of_its_first_problem() {
    let dropped = PlanGiven {
        dropped_ids: ["one".parse::<Id>().unwrap()].into(),
        ..given()
    };
    let renumbered = PlanGiven {
        dropped_criteria: [NonZeroU32::new(1).unwrap()].into(),
        ..given()
    };
    let cut = PlanGiven {
        cut: cut_as(&format!("{LEAST}{ONE}"), Role::Working),
        ..given()
    };
    let classed = |text: &str, given: &PlanGiven| {
        let refused = refused(text, given);
        (refused["code"].clone(), refused["class"].clone())
    };

    assert_eq!(
        classed(&format!("{LEAST}{ONE}"), &dropped),
        (json!("piece_id_reused"), json!("conflict"))
    );
    assert_eq!(
        classed(
            &format!("{LEAST}{}", ONE.replace("\"One\"", "\"One, again\"")),
            &cut
        ),
        (json!("piece_already_cut"), json!("conflict"))
    );
    assert_eq!(
        classed(LEAST, &renumbered),
        (json!("criterion_number_reused"), json!("conflict"))
    );
    assert_eq!(
        classed(
            &LEAST.replace("v = 2\n", "v = 2\nbudget = 1001\n"),
            &given()
        ),
        (json!("budget_over_ceiling"), json!("invalid"))
    );
}
