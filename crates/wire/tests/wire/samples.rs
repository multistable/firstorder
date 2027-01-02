// SPDX-License-Identifier: Apache-2.0
//! The samples: each field that a case may leave out left out by one of them, and none of any published root written with null.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_wire::access::{
    AutomationMade, CallerView, ConsentArrival, Migrated, OrgCreated, OrgInvited, OrganisationId,
    Organisations, Permission, PublishedPermission, TokenView,
};
use firstorder_wire::board::plan::Plan;
use firstorder_wire::board::{
    AskView, AsksPage, CardView, CardsPage, Command, Committed, Receipt, ReplayFound, Replayed,
    TurnCard,
};
use firstorder_wire::flow::{
    Acknowledged, CardWhy, ClaimAnswer, ClaimCall, ClaimedArrival, EndCall, EndedArrival,
    GoneArrival, OrganisationState, PoolSessions, RegisterCall, ReportAnswer, ReportCall,
    RetireCall, ReturnAnswer, ReturnArrival, ReturnCall, StartedArrival, WorkOrder,
};
use firstorder_wire::landing::{DeliveryAnswer, DeliveryArrival, ForgeAnswers, Guards};
use firstorder_wire::log::{Entry, FeedLine, FeedPage};
use firstorder_wire::object::{
    BoardSpec, Object, PoolSpec, RepositorySpec, SettingsSpec, Write, Written,
};
use firstorder_wire::policy::{self, Checked, PolicyWhole, Tag};
use firstorder_wire::{
    CaseAnswer, CaseAnswers, Code, Description, Doctor, Envelope, Listing, NextAction, Outcome,
    Page, Param, PoolRan, Problems, Raised, Readiness, Refusal, Sample, Saying, Scalar, Served,
    SkillInstalled, SkillShown, Smoke, Unfinished, Up, generated,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::contracts::{COMMANDS, EVENTS, schema};

/// Returns whether `value` holds null, at any depth.
fn holds_null(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Object(fields) => fields.values().any(holds_null),
        Value::Array(items) => items.iter().any(holds_null),
        Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

/// Returns the names of the fields of the object `value`.
fn fields(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

/// Returns the fields that the definition `name` of `root` requires.
fn required<'a>(root: &'a Value, name: &str) -> BTreeSet<&'a str> {
    root["$defs"][name]["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Returns each field, as `case.field`, that the definition named for a case of `written` in `root` lets it leave out and that no sample of the case leaves out; each value of `written` names its case in its field `case` and holds it in its field `shape`.
fn never_left_out(root: &Value, written: &[Value], case: &str, shape: &str) -> Vec<String> {
    let cases: BTreeSet<&str> = written
        .iter()
        .filter_map(|value| value[case].as_str())
        .collect();
    let mut found = Vec::new();
    for name in cases {
        let optional = root["$defs"][name]["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(field, _)| field.as_str())
            .filter(|field| !required(root, name).contains(field));
        for field in optional {
            let left_out = written
                .iter()
                .filter(|value| value[case] == name)
                .any(|value| !fields(&value[shape]).contains(field));
            if !left_out {
                found.push(format!("{name}.{field}"));
            }
        }
    }
    found
}

/// Each field that a kind or a command may leave out is left out by one of its samples, and no sample writes null.
///
/// Scenario: every sample entry and command is written; each field that a kind's or a command's definition does not require is looked for in each of its samples; and every value written is searched for null.
///
/// Expected behavior:
/// - for each kind and each command, each field that its definition does not require is missing from at least one of its samples;
/// - no sample writes null, at any depth, so that a field that writes null when it is empty fails.
#[test]
fn each_optional_field_is_left_out_by_a_sample_and_none_writes_null() {
    let entries: Vec<Value> = Entry::samples()
        .iter()
        .map(|entry| serde_json::to_value(entry).unwrap())
        .collect();
    let commands: Vec<Value> = Command::samples()
        .iter()
        .map(|command| serde_json::to_value(command).unwrap())
        .collect();

    assert_eq!(
        never_left_out(&schema(EVENTS), &entries, "kind", "payload"),
        Vec::<String>::new()
    );
    assert_eq!(
        never_left_out(&schema(COMMANDS), &commands, "command", "args"),
        Vec::<String>::new()
    );
    for value in entries.iter().chain(&commands) {
        assert!(!holds_null(value), "{value}");
    }
}

/// Returns each of `values` written as JSON.
fn json_of<T: Serialize>(values: impl IntoIterator<Item = T>) -> Vec<Value> {
    values
        .into_iter()
        .map(|value| serde_json::to_value(value).unwrap())
        .collect()
}

/// Returns the next actions of a sample answer: one that runs as it is written, and one with a placeholder that leaves out its default.
fn next() -> Vec<NextAction> {
    let param = Param {
        value: Some(Scalar::Text("card".to_owned())),
        default: None,
        choices: Some(vec!["card".to_owned()]),
        description: Some("The group to list.".to_owned()),
    };
    vec![
        NextAction::literal("firstorder describe", "Describe the program."),
        NextAction {
            command: "firstorder {group}".to_owned(),
            description: "List a group.".to_owned(),
            params: Some(BTreeMap::from([("group".to_owned(), param)])),
        },
    ]
}

/// Returns each of `results` in the answer of a command, the first with the arguments that it ran with and the rest with none, and after them one refusal of each of `refusals`.
fn envelopes<R: Serialize>(results: Vec<R>, refusals: Vec<Refusal>) -> Vec<Value> {
    let args = Map::from_iter([("folder".to_owned(), json!("policy"))]);
    let answered = results.into_iter().enumerate().map(|(at, result)| {
        let envelope = Envelope::answered("firstorder sample", result, next());
        if at == 0 {
            envelope.with_args(args.clone())
        } else {
            envelope
        }
    });
    let refused = refusals.into_iter().map(|refusal| {
        Envelope::<R>::refused(
            "firstorder sample",
            refusal,
            "Give it another line.",
            next(),
        )
    });
    answered
        .chain(refused)
        .map(|envelope| json_of([envelope]).remove(0))
        .collect()
}

/// Returns the answers of two cases: one that its rule answered, and one that its rule raised.
fn case_answers() -> CaseAnswers {
    CaseAnswers(vec![
        CaseAnswer {
            rule: "diffs.patch_ids".to_owned(),
            outcome: Outcome::Ok(json!(["a"])),
        },
        CaseAnswer {
            rule: "diffs.patch_ids".to_owned(),
            outcome: Outcome::Raised(Raised {
                error: "ValueError".to_owned(),
                message: "No patch.".to_owned(),
            }),
        },
    ])
}

/// Returns the refusal of a line that names no command.
fn usage() -> Refusal {
    Refusal::new(Code::Usage, "This line names no command.")
}

/// Returns, for the file at `path`, whose root is the envelope of `R`, each sample of `R` in an answer, beside a refusal that holds no details.
fn plain<R: Sample + Serialize>(path: &'static str) -> (&'static str, Vec<Value>) {
    (path, envelopes(R::samples(), vec![usage()]))
}

/// Returns what `serve` answers once it has stopped: where it listened, and nothing where it ran the engine alone.
fn served() -> Vec<Served> {
    [Some("127.0.0.1:7171".to_owned()), None]
        .map(|listened| Served { listened })
        .to_vec()
}

/// Returns what `smoke` answers: each sample of a whole walk, and the refusal of each that failed.
fn smoked() -> Vec<Value> {
    let failed = Unfinished::samples();
    let failed = failed
        .iter()
        .map(|walk| Refusal::new(Code::SmokeFailed, "It is not whole.").with_shape(walk));
    envelopes(Smoke::samples(), failed.collect())
}

/// Returns what `doctor` answers: each sample of what it found, as its result and as the details of its refusal.
fn looked() -> Vec<Value> {
    let found = Doctor::samples();
    let refused = found
        .iter()
        .map(|found| Refusal::new(Code::NotWell, "A fault was found.").with_shape(found))
        .collect();
    envelopes(found, refused)
}

/// Returns what `dev guards` answers: each sample of what it found, as its result and as the details of its refusal.
fn guarded() -> Vec<Value> {
    let found = Guards::samples();
    let refused = found
        .iter()
        .map(|found| Refusal::new(Code::Away, "None was read.").with_shape(found))
        .collect();
    envelopes(found, refused)
}

/// Returns each sample line of the feed, beside a refusal.
fn feed() -> Vec<Value> {
    [
        json_of(FeedLine::samples()),
        envelopes(Vec::<FeedLine>::new(), vec![usage()]),
    ]
    .concat()
}

/// Returns each sample of what a pool's four calls take and answer, and of each of the calls' whole answers.
fn pool_calls() -> Vec<Value> {
    [
        json_of(RegisterCall::samples()),
        json_of(ClaimCall::samples()),
        json_of(ClaimAnswer::samples()),
        json_of(ReturnCall::samples()),
        json_of(ReturnAnswer::samples()),
        json_of(RetireCall::samples()),
        json_of(Acknowledged::samples()),
        envelopes(Acknowledged::samples(), vec![usage()]),
        envelopes(ClaimAnswer::samples(), Vec::new()),
        envelopes(ReturnAnswer::samples(), Vec::new()),
    ]
    .concat()
}

/// Returns each sample of what a turn host says, and of the whole answer to each: the card of its turn, beside a refusal, that to a report and that to an end.
fn turn_hosts() -> Vec<Value> {
    [
        envelopes(TurnCard::samples(), vec![usage()]),
        json_of(ReportCall::samples()),
        json_of(ReportAnswer::samples()),
        envelopes(ReportAnswer::samples(), Vec::new()),
        json_of(EndCall::samples()),
        envelopes(Acknowledged::samples(), Vec::new()),
    ]
    .concat()
}

/// Returns what each read of a collection of the spec `S` that is listed answers: a page of the samples, beside a refusal, and each of them.
fn listed<S>() -> Vec<Value>
where
    Object<S>: Sample + Serialize,
    Page<Object<S>>: Sample + Serialize,
{
    [
        envelopes(Page::<Object<S>>::samples(), vec![usage()]),
        envelopes(Object::<S>::samples(), Vec::new()),
    ]
    .concat()
}

/// Returns each sample of what the two endpoints of the tokens answer: a page of them, beside a refusal, and one that was ended.
fn tokens() -> Vec<Value> {
    [
        envelopes(Page::<TokenView>::samples(), vec![usage()]),
        envelopes(TokenView::samples(), Vec::new()),
    ]
    .concat()
}

/// Returns each sample of what a write of a pool takes, and of its whole answer.
fn pools() -> Vec<Value> {
    [
        json_of(Write::<PoolSpec>::samples()),
        envelopes(Written::<PoolSpec>::samples(), vec![usage()]),
    ]
    .concat()
}

/// Returns each sample of the bodies of an attempt's arrivals.
fn arrivals() -> Vec<Value> {
    [
        json_of(ClaimedArrival::samples()),
        json_of(StartedArrival::samples()),
        json_of(EndedArrival::samples()),
        json_of(GoneArrival::samples()),
        json_of(ReturnArrival::samples()),
    ]
    .concat()
}

/// Returns each sample of what the check of a policy answers, beside each refusal of one.
fn checked() -> Vec<Value> {
    let refusals = Problems::samples()
        .iter()
        .filter_map(|problems| policy::refusal(&problems.problems))
        .collect();
    envelopes(Checked::samples(), refusals)
}

/// Returns each sample of what a replay of the log answers, beside each refusal of one.
fn replayed() -> Vec<Value> {
    let refusals = ReplayFound::samples()
        .iter()
        .filter_map(ReplayFound::refusal)
        .collect();
    envelopes(Replayed::samples(), refusals)
}

/// Returns, for each file that the crate generates but the API's document, by its path, what the program writes of the file's root: each sample of the root, or of the result of its envelope, in an answer beside a refusal that holds the details that the contract states.
fn written_roots() -> Vec<(&'static str, Vec<Value>)> {
    let details = Map::from_iter([("closest".to_owned(), json!(["describe"]))]);
    let organisation: OrganisationId = "organisation".parse().unwrap();
    vec![
        (
            "contracts/describe.json",
            envelopes(Description::samples(), vec![usage()]),
        ),
        plain::<Listing>("contracts/listing.json"),
        plain::<SkillShown>("contracts/skill-show.json"),
        plain::<SkillInstalled>("contracts/skill-install.json"),
        (
            "contracts/dev-cases.json",
            envelopes(vec![case_answers()], vec![usage()]),
        ),
        plain::<ForgeAnswers>("contracts/dev-read.json"),
        ("contracts/dev-guards.json", guarded()),
        ("contracts/events.json", json_of(Entry::samples())),
        ("contracts/commands.json", json_of(Command::samples())),
        ("contracts/policy-check.json", checked()),
        ("contracts/receipt.json", json_of(Receipt::samples())),
        ("contracts/serve.json", envelopes(served(), vec![usage()])),
        ("contracts/serve-sayings.json", json_of(Saying::samples())),
        plain::<Up>("contracts/up.json"),
        ("contracts/smoke.json", smoked()),
        plain::<PoolRan>("contracts/pool-run.json"),
        ("contracts/doctor.json", looked()),
        ("contracts/ready.json", json_of(Readiness::samples())),
        plain::<CardView>("contracts/card-view.json"),
        plain::<CardWhy>("contracts/card-why.json"),
        plain::<CardsPage>("contracts/cards-page.json"),
        plain::<AsksPage>("contracts/asks-page.json"),
        plain::<AskView>("contracts/ask-view.json"),
        plain::<Committed>("contracts/committed.json"),
        ("contracts/feed.json", feed()),
        plain::<FeedPage>("contracts/feed-page.json"),
        ("contracts/dev-replay.json", replayed()),
        plain::<Migrated>("contracts/migrate.json"),
        plain::<OrgCreated>("contracts/org-create.json"),
        plain::<OrgInvited>("contracts/org-invite.json"),
        plain::<Organisations>("contracts/org-list.json"),
        plain::<AutomationMade>("contracts/automation-create.json"),
        ("contracts/organisation-id.json", json_of([organisation])),
        plain::<CallerView>("contracts/caller.json"),
        ("contracts/permissions.json", json_of(Permission::ALL)),
        plain::<Page<PublishedPermission>>("contracts/permission-list.json"),
        plain::<PolicyWhole>("contracts/policy.json"),
        plain::<OrganisationState>("contracts/organisation-state.json"),
        ("contracts/boards.json", listed::<BoardSpec>()),
        plain::<Object<SettingsSpec>>("contracts/settings.json"),
        ("contracts/tags.json", listed::<Tag>()),
        ("contracts/repositories.json", listed::<RepositorySpec>()),
        ("contracts/pools.json", pools()),
        ("contracts/plan.json", json_of(Plan::samples())),
        ("contracts/work-order.json", json_of(WorkOrder::samples())),
        ("contracts/pool-runner.json", pool_calls()),
        ("contracts/turn-host.json", turn_hosts()),
        ("contracts/attempt-arrivals.json", arrivals()),
        (
            "contracts/pool-sessions.json",
            json_of(PoolSessions::samples()),
        ),
        ("contracts/tokens.json", tokens()),
        (
            "contracts/delivery-arrival.json",
            json_of(DeliveryArrival::samples()),
        ),
        (
            "contracts/consent-arrival.json",
            json_of(ConsentArrival::samples()),
        ),
        plain::<DeliveryAnswer>("contracts/deliveries.json"),
        (
            "contracts/refusal.json",
            json_of([usage(), usage().with_details(details)]),
        ),
    ]
}

/// What the program writes of every published root is written with no null: a field that a shape may leave out is absent.
///
/// Scenario: for each file that the crate generates, each sample of its root is written, or each sample of its envelope's result, in an answer that gives its arguments and in one that gives none, each with a next action that leaves out a placeholder's default, beside a refusal of the envelope that holds the details that the contract states, or none; then every value written is searched for null.
///
/// Expected behavior:
/// - the files are those that the crate generates, in its order, but the API's document, which is no shape and so has no value, so that a new root is written here or this fails;
/// - each root has a value written;
/// - no value written holds null, at any depth.
#[test]
fn every_published_root_writes_no_null() {
    let roots = written_roots();
    let generated: Vec<&str> = generated()
        .iter()
        .map(|file| file.path)
        .filter(|path| *path != "contracts/api.json")
        .collect();

    assert_eq!(
        roots.iter().map(|(path, _)| *path).collect::<Vec<_>>(),
        generated
    );
    for (path, values) in &roots {
        assert!(!values.is_empty(), "{path}");
        for value in values {
            assert!(!holds_null(value), "{path}: {value}");
        }
    }
}
