// SPDX-License-Identifier: Apache-2.0
//! The plan, read from TOML as a person writes one and from JSON, against its published schema; refused as `plan_shape` where its text is no plan; and its budget, in whole US dollars, as the flow counts money.

use firstorder_wire::Sample;
use firstorder_wire::board::CardType;
use firstorder_wire::board::plan::{Dollars, PieceHolder, Plan, Signer};
use firstorder_wire::flow::UsdMicros;
use serde_json::{Value, json};

use crate::contracts::{PLAN, admits, schema};

/// A plan that says every part, as a person writes it in TOML: the first sample of [`Plan`].
const WHOLE: &str = r#"
v      = 2
on     = 4
aim    = "The log can be exported to one file and read back whole."
behind = "the command `export`, which no guide names yet"
budget = 400

context    = "The log is read through the board's port. Each line is one event."
not_doing  = ["exporting to a database"]
stops_when = ["an export would need a line that the log does not keep"]

[[criterion]]
number = 1
says   = "An exported log reads back to the same cards."
oracle = "trial"
by     = "an engineer, on three boards of a test cell"

[[criterion]]
number = 2
says   = "A log of ten thousand lines exports inside a second."
oracle = "cases"

[[decision]]
ask = 3

[[decision]]
ask      = 7
reverses = [3]

[[piece]]
id           = "export-write"
title        = "Write the log to one file"
type         = "change"
size         = "m"
repositories = ["example/service"]
tags         = ["area:log"]
holder       = "program"
proves       = [2]
undo         = "revert the change: nothing calls the export yet"
brief        = "Write each line of the log, in its order, to one file."

[[piece]]
id        = "export-read"
title     = "Read an exported file back"
needs     = ["export-write", "pilot"]
holder    = "person"
done_when = "a file that the export wrote reads back"

[[milestone]]
id       = "pilot"
title    = "The export is right on real boards"
after    = ["export-write"]
criteria = [1]
evidence = "the trial's answers, linked"
signs    = "00000000-0000-0000-0000-000000000004"
try      = "export a board and open the file"

[[open]]
question = "Does an export keep a redacted line blank?"
found_by = "export-write"

[[learned]]
from = "export-write"
says = "A line's body is written as the store keeps it, never as it is shown."
"#;

/// Returns the refusal of `read` as it is written, without its message, and its message apart.
fn refused(read: Result<Plan, Box<firstorder_wire::Refusal>>) -> (Value, String) {
    let mut written = serde_json::to_value(read.unwrap_err()).unwrap();
    let message = written["message"].as_str().unwrap().to_owned();
    written.as_object_mut().unwrap().remove("message");
    (written, message)
}

/// A plan written in TOML reads as its JSON does, and the published schema admits both samples.
///
/// Scenario: a plan that says every part is read from its TOML; it is written as JSON and read back; each sample of the plan, one that says every part and one that leaves out all that it may, is written as JSON and held to `contracts/plan.json`.
///
/// Expected behavior:
/// - the TOML reads as the plan that says every part;
/// - its JSON reads back as the same plan;
/// - the schema admits each sample's JSON, and the JSON of each reads back as that sample.
#[test]
fn a_plan_written_in_toml_reads_as_its_json_and_its_schema_admits_it() {
    let plan = Plan::from_toml(WHOLE).unwrap();
    let samples = Plan::samples();

    assert_eq!(plan, samples[0]);
    let json = serde_json::to_string(&plan).unwrap();
    assert_eq!(Plan::from_json(&json).unwrap(), plan);
    for sample in &samples {
        let written = serde_json::to_value(sample).unwrap();
        assert!(admits(&schema(PLAN), &written), "{written}");
        assert_eq!(
            Plan::from_json(&written.to_string()).unwrap(),
            *sample,
            "{written}"
        );
    }
}

/// The published schema takes what the reader takes: a field that reads with its default may be left out of a plan's JSON as of its TOML.
///
/// Scenario: a plan written as JSON names a piece with neither a type nor a holder, which says when it is done, and a milestone with no signer, which follows the piece. Then the same plan with its piece's id empty.
///
/// Expected behavior:
/// - the reader takes the first, and `contracts/plan.json` admits it;
/// - the reader refuses the second with `plan_shape`, and the schema refuses it too, since a name is never empty.
#[test]
fn the_schema_takes_what_the_reader_takes() {
    let plan = json!({
        "v": 2,
        "aim": "a",
        "behind": "b",
        "criterion": [{"number": 1, "says": "s", "oracle": "cases"}],
        "piece": [{"id": "p", "title": "t", "done_when": "d"}],
        "milestone": [{"id": "m", "title": "M", "after": ["p"]}],
    });

    assert!(Plan::from_json(&plan.to_string()).is_ok());
    assert!(admits(&schema(PLAN), &plan));
    let mut nameless = plan;
    nameless["piece"][0]["id"] = json!("");
    let (written, _) = refused(Plan::from_json(&nameless.to_string()));
    assert_eq!(written["code"], "plan_shape");
    assert!(!admits(&schema(PLAN), &nameless));
}

/// A signer is `owner` or a person's actor's id, as the reader takes it and the schema publishes it.
///
/// Scenario: a plan whose milestone is signed by `owner`, by an actor's id, and by `bob` is written as JSON, read, and held to `contracts/plan.json`.
///
/// Expected behavior:
/// - the reader takes `owner` and the id, and the schema admits both;
/// - the reader refuses `bob` with `plan_shape`, and the schema refuses it too.
#[test]
fn a_signer_is_the_owner_or_a_persons_id_in_the_schema_as_in_the_reader() {
    let signed = |signs: &str| {
        json!({
            "v": 2,
            "aim": "a",
            "behind": "b",
            "criterion": [{"number": 1, "says": "s", "oracle": "cases"}],
            "milestone": [{"id": "m", "title": "M", "signs": signs}],
        })
    };

    for signs in ["owner", "00000000-0000-0000-0000-000000000004"] {
        assert!(
            Plan::from_json(&signed(signs).to_string()).is_ok(),
            "{signs}"
        );
        assert!(admits(&schema(PLAN), &signed(signs)), "{signs}");
    }
    let bob = signed("bob");
    let (written, _) = refused(Plan::from_json(&bob.to_string()));
    assert_eq!(written["code"], "plan_shape");
    assert!(!admits(&schema(PLAN), &bob));
}

/// What a plan leaves out reads as its default: a piece's type is `change`, its holder the program, and a milestone's signer the project's owner; and the program writes each of them.
///
/// Scenario: a plan that names one piece and one milestone and says none of the three is read from TOML, then written as JSON.
///
/// Expected behavior:
/// - the piece's type is `change` and its holder the program, and the milestone's signer is the owner;
/// - the JSON writes `type` as `change`, `holder` as `program` and `signs` as `owner`.
#[test]
fn what_a_plan_leaves_out_reads_as_its_default() {
    let text = r#"
v = 2
aim = "a"
behind = "b"
[[piece]]
id = "one"
title = "One"
[[milestone]]
id = "two"
title = "Two"
"#;

    let plan = Plan::from_toml(text).unwrap();
    let written = serde_json::to_value(&plan).unwrap();

    assert_eq!(plan.piece[0].r#type, "change".parse::<CardType>().unwrap());
    assert_eq!(plan.piece[0].holder, PieceHolder::Program);
    assert_eq!(plan.milestone[0].signs, Signer::Owner);
    assert_eq!(written["piece"][0]["type"], json!("change"));
    assert_eq!(written["piece"][0]["holder"], json!("program"));
    assert_eq!(written["milestone"][0]["signs"], json!("owner"));
}

/// A text that is no plan is refused `plan_shape`, at the line and the column where its reading stopped.
///
/// Scenario: four TOML texts are read: one that carries a card's `acceptance` block on its fifth line, one of a shape before this one, `v = 1`, one whose piece's `needs` is a text and not a list, and one whose criterion is written with the key `id` on its sixth line, where a criterion's key is `number`; then two JSON texts, one whose `on` is 0 and one whose criterion is written with `id`.
///
/// Expected behavior:
/// - each is refused `plan_shape`, of the class `invalid`, not to be retried, with its line and its column as its details: for a TOML text where the key or the value that it refuses begins, and for a JSON text where that key or value ends: line 5, column 2; line 2, column 5; line 8, column 9; line 6, column 1; line 1, column 16; line 1, column 55;
/// - each message opens with "The text does not read as a plan: ", the first names the key `acceptance`, and each criterion written with `id` names the key `id`;
/// - `contracts/plan.json` refuses the JSON criterion written with `id` too.
#[test]
fn a_text_that_is_no_plan_is_refused_plan_shape_where_it_stopped() {
    let acceptance = "\nv = 2\naim = \"a\"\nbehind = \"b\"\n[acceptance]\ncriteria = []\n";
    let first = "\nv = 1\naim = \"a\"\nbehind = \"b\"\n";
    let needs = "\nv = 2\naim = \"a\"\nbehind = \"b\"\n[[piece]]\nid = \"one\"\ntitle = \"One\"\nneeds = \"two\"\n";
    let id = "\nv = 2\naim = \"a\"\nbehind = \"b\"\n[[criterion]]\nid = 1\nsays = \"s\"\noracle = \"cases\"\n";
    let zero = r#"{"v": 2, "on": 0, "aim": "a", "behind": "b"}"#;
    let id_json = r#"{"v": 2, "aim": "a", "behind": "b", "criterion": [{"id": 1, "says": "s", "oracle": "cases"}]}"#;
    let at = |line: u32, column: u32| {
        json!({
            "code": "plan_shape",
            "class": "invalid",
            "retryable": false,
            "details": {"location": "text", "line": line, "column": column},
        })
    };

    let read = [
        refused(Plan::from_toml(acceptance)),
        refused(Plan::from_toml(first)),
        refused(Plan::from_toml(needs)),
        refused(Plan::from_toml(id)),
        refused(Plan::from_json(zero)),
        refused(Plan::from_json(id_json)),
    ];

    assert_eq!(
        read.iter()
            .map(|(written, _)| written.clone())
            .collect::<Vec<_>>(),
        [at(5, 2), at(2, 5), at(8, 9), at(6, 1), at(1, 16), at(1, 55)]
    );
    for (_, message) in &read {
        assert!(
            message.starts_with("The text does not read as a plan: "),
            "{message}"
        );
    }
    assert!(read[0].1.contains("`acceptance`"), "{}", read[0].1);
    for (_, message) in [&read[3], &read[5]] {
        assert!(message.contains("`id`"), "{message}");
    }
    let id_json: Value = serde_json::from_str(id_json).unwrap();
    assert!(!admits(&schema(PLAN), &id_json));
}

/// A plan's budget is a whole number of US dollars from 1, which the flow reads as millionths of a dollar, each amount exactly.
///
/// Scenario: a plan written as JSON with a budget of 1, and the same plan with a budget of 0; then the amounts of 0, 1 and 400 dollars, and of the greatest that a budget holds, 4 294 967 295 dollars, each read as millionths.
///
/// Expected behavior:
/// - the reader takes the budget of 1, and `contracts/plan.json` admits it;
/// - the reader refuses the budget of 0 with `plan_shape`, and the schema refuses it too;
/// - there is no amount of 0 dollars;
/// - 1 dollar is 1 000 000 millionths, 400 dollars 400 000 000, and 4 294 967 295 dollars 4 294 967 295 000 000.
#[test]
fn a_budget_is_whole_dollars_from_one_which_the_flow_reads_as_millionths_exactly() {
    let budgeted = |budget: u32| {
        json!({
            "v": 2,
            "aim": "a",
            "behind": "b",
            "budget": budget,
            "criterion": [{"number": 1, "says": "s", "oracle": "cases"}],
        })
    };
    let micros = |dollars: u32| Dollars::new(dollars).map(Dollars::micros);

    assert_eq!(
        Plan::from_json(&budgeted(1).to_string()).unwrap().budget,
        Dollars::new(1)
    );
    assert!(admits(&schema(PLAN), &budgeted(1)));
    let (written, _) = refused(Plan::from_json(&budgeted(0).to_string()));
    assert_eq!(written["code"], "plan_shape");
    assert!(!admits(&schema(PLAN), &budgeted(0)));
    assert_eq!(micros(0), None);
    assert_eq!(micros(1), UsdMicros::new(1_000_000));
    assert_eq!(micros(400), UsdMicros::new(400_000_000));
    assert_eq!(micros(u32::MAX), UsdMicros::new(4_294_967_295_000_000));
}
