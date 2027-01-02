// SPDX-License-Identifier: Apache-2.0
//! The codes and the classes of a refusal against the brief's table of them, and a refusal read back, a newer program's among them.

#[cfg(test)]
mod drifted;
#[cfg(test)]
mod not_well;
#[cfg(test)]
mod problems;
#[cfg(test)]
mod receipts;

use firstorder_wire::{Class, Code, Envelope, Open, Refusal, Sample, Smoke, Unfinished, generated};
use serde_json::{Map, Value, json};

use crate::contracts::{REFUSAL, SMOKE, admits, schema};

/// Each code, as it is written, with the class that the brief's table gives it.
const CODES: &[(Code, &str, &str)] = &[
    (Code::NoCard, "no_card", "not_found"),
    (Code::NoComment, "no_comment", "not_found"),
    (Code::NoAsk, "no_ask", "not_found"),
    (Code::NoLink, "no_link", "not_found"),
    (Code::NoCheck, "no_check", "not_found"),
    (Code::NoTag, "no_tag", "not_found"),
    (Code::NoOrganisation, "no_organisation", "not_found"),
    (Code::NoPool, "no_pool", "not_found"),
    (Code::NoTurn, "no_turn", "not_found"),
    (Code::NoObject, "no_object", "not_found"),
    (Code::TagConflict, "tag_conflict", "conflict"),
    (Code::Held, "held", "conflict"),
    (Code::AlreadySettled, "already_settled", "conflict"),
    (Code::AlreadyPaused, "already_paused", "conflict"),
    (Code::NotPaused, "not_paused", "conflict"),
    (Code::Duplicate, "duplicate", "conflict"),
    (Code::OverCap, "over_cap", "conflict"),
    (Code::NotLive, "not_live", "conflict"),
    (Code::Taken, "taken", "conflict"),
    (Code::NoBrief, "no_brief", "conflict"),
    (Code::PersonSignoff, "person_signoff", "conflict"),
    (Code::ReopenWindow, "reopen_window", "conflict"),
    (Code::PersonColumn, "person_column", "conflict"),
    (Code::PersonAcceptance, "person_acceptance", "conflict"),
    (Code::PlatformColumn, "platform_column", "conflict"),
    (Code::BeforeAcceptance, "before_acceptance", "conflict"),
    (Code::NoSuchMove, "no_such_move", "conflict"),
    (Code::Stale, "stale", "conflict"),
    (Code::KeyReused, "key_reused", "conflict"),
    (Code::AddressTaken, "address_taken", "conflict"),
    (Code::DatabaseDown, "database_down", "conflict"),
    (Code::NotYours, "not_yours", "forbidden"),
    (Code::PersonOnly, "person_only", "forbidden"),
    (Code::NotPermitted, "not_permitted", "forbidden"),
    (Code::NeverWaivable, "never_waivable", "forbidden"),
    (Code::NotAnEngineer, "not_an_engineer", "forbidden"),
    (Code::NotAnOwner, "not_an_owner", "forbidden"),
    (Code::NotTheReporter, "not_the_reporter", "forbidden"),
    (Code::ReservedTag, "reserved_tag", "invalid"),
    (Code::NotCitable, "not_citable", "invalid"),
    (Code::NotOnCard, "not_on_card", "invalid"),
    (Code::NotAPerson, "not_a_person", "invalid"),
    (Code::BeforeBrief, "before_brief", "invalid"),
    (Code::EmptyWords, "empty_words", "invalid"),
    (Code::TooLong, "too_long", "invalid"),
    (Code::BadRef, "bad_ref", "invalid"),
    (Code::BadRequest, "bad_request", "invalid"),
    (Code::HoldsNul, "holds_nul", "invalid"),
    (Code::Leak, "leak", "invalid"),
    (Code::BadKey, "bad_key", "invalid"),
    (Code::NewerCard, "newer_card", "conflict"),
    (Code::NotSignedIn, "not_signed_in", "unauthenticated"),
    (Code::TokenEnded, "token_ended", "unauthenticated"),
    (Code::NotACase, "not_a_case", "invalid"),
    (Code::UnknownRule, "unknown_rule", "invalid"),
    (Code::BadPolicy, "bad_policy", "invalid"),
    (Code::Drifted, "drifted", "invalid"),
    (Code::SmokeFailed, "smoke_failed", "invalid"),
    (Code::NotWell, "not_well", "invalid"),
    (Code::PlanShape, "plan_shape", "invalid"),
    (Code::PlanWithoutAim, "plan_without_aim", "invalid"),
    (Code::PlanWithoutProof, "plan_without_proof", "invalid"),
    (Code::PlanWithoutBehind, "plan_without_behind", "invalid"),
    (Code::CriterionUnknown, "criterion_unknown", "invalid"),
    (Code::PieceWithoutProof, "piece_without_proof", "invalid"),
    (Code::PieceNeedsUnknown, "piece_needs_unknown", "invalid"),
    (Code::PieceCycle, "piece_cycle", "invalid"),
    (
        Code::MilestoneFollowsUnknown,
        "milestone_follows_unknown",
        "invalid",
    ),
    (Code::SignerUnknown, "signer_unknown", "invalid"),
    (Code::PieceIdReused, "piece_id_reused", "conflict"),
    (
        Code::CriterionNumberReused,
        "criterion_number_reused",
        "conflict",
    ),
    (Code::TypeUnknown, "type_unknown", "invalid"),
    (Code::DecisionUnknown, "decision_unknown", "invalid"),
    (Code::BudgetOverCeiling, "budget_over_ceiling", "invalid"),
    (Code::PieceAlreadyCut, "piece_already_cut", "conflict"),
    (Code::AlreadyExists, "already_exists", "conflict"),
    (Code::AnswerLost, "answer_lost", "conflict"),
    (Code::ManagedElsewhere, "managed_elsewhere", "forbidden"),
    (Code::Invalid, "invalid", "invalid"),
    (Code::Busy, "busy", "transient"),
    (Code::NoRoute, "no_route", "transient"),
    (Code::Away, "away", "transient"),
    (Code::Bug, "bug", "bug"),
    (Code::Usage, "usage", "usage"),
];

/// Each class, as it is written, with the exit status, the HTTP status and whether to retry that the brief's table gives it.
const CLASSES: &[(Class, &str, u8, u16, bool)] = &[
    (Class::NotFound, "not_found", 3, 404, false),
    (Class::Conflict, "conflict", 4, 409, false),
    (Class::Forbidden, "forbidden", 4, 403, false),
    (Class::Unauthenticated, "unauthenticated", 5, 401, false),
    (Class::Invalid, "invalid", 6, 422, false),
    (Class::Transient, "transient", 7, 503, true),
    (Class::Bug, "bug", 1, 500, false),
    (Class::Usage, "usage", 2, 400, false),
];

/// Each code is written as the brief writes it, a refusal of it says the class that the brief gives it, and the schema knows each code and no other.
///
/// Scenario: a refusal of each code of the brief's table is written; the codes that the contract of a refusal knows are read.
///
/// Expected behavior:
/// - each refusal is written with its code and its class;
/// - the schema knows the table's codes, and no other.
#[test]
fn each_code_says_the_class_that_the_brief_gives_it() {
    let root = schema(REFUSAL);
    let mut known: Vec<&str> = root["$defs"]["Code"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut codes: Vec<&str> = CODES.iter().map(|(_, code, _)| *code).collect();
    known.sort_unstable();
    codes.sort_unstable();

    for &(code, written, class) in CODES {
        let refusal = serde_json::to_value(Refusal::new(code, "Refused.")).unwrap();

        assert_eq!(refusal["code"], written, "{written}");
        assert_eq!(refusal["class"], class, "{written}");
    }
    assert_eq!(known, codes);
}

/// The program's list of codes names each code that the schema knows, once, and no other, but for the five that only a command which cited a person's words met: nothing is refused with them any longer, and the schema keeps them because they were published.
///
/// Scenario: each code of `Code::ALL`, and each of the five, is printed; the codes that the contract of a refusal knows are read.
///
/// Expected behavior:
/// - no code is listed twice, and none of the five is listed;
/// - the list and the five are the schema's codes, and no other.
#[test]
fn the_list_of_codes_names_each_known_code_once() {
    let root = schema(REFUSAL);
    let mut known: Vec<&str> = root["$defs"]["Code"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let retired = [
        Code::NotTheReporter,
        Code::NotCitable,
        Code::NotOnCard,
        Code::NotAPerson,
        Code::BeforeBrief,
    ];
    let codes = Code::ALL.iter().chain(&retired);
    let mut listed: Vec<String> = codes
        .map(|code| Refusal::new(*code, "m").code().to_string())
        .collect();
    known.sort_unstable();
    listed.sort_unstable();
    let written = listed.len();
    listed.dedup();

    assert_eq!(listed.len(), written);
    assert_eq!(listed, known);
}

/// Each class gives the exit status, the HTTP status and the answer to whether to retry that the brief gives it, and so does each code of it.
///
/// Scenario: each class of the brief's table is asked for its exit, its HTTP status and whether to retry; each code is asked the same; the classes that the contract of a refusal lists are read.
///
/// Expected behavior:
/// - each class answers as the table says, and is written as it says;
/// - each code exits and retries as its class does, and a refusal of it answers its class's HTTP status;
/// - the schema knows the table's classes, in its order.
#[test]
fn each_class_gives_its_exit_its_status_and_whether_to_retry() {
    let root = schema(REFUSAL);
    let listed: Vec<&str> = root["$defs"]["Class"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();

    for &(class, written, exit, status, retryable) in CLASSES {
        assert_eq!(serde_json::to_value(class).unwrap(), written);
        assert_eq!(
            (class.exit(), class.status(), class.retryable()),
            (exit, status, retryable),
            "{written}"
        );
    }
    for &(code, written, _) in CODES {
        let class = code.class();
        assert_eq!(
            (
                code.exit(),
                code.retryable(),
                Refusal::new(code, "Refused.").status()
            ),
            (class.exit(), class.retryable(), class.status()),
            "{written}"
        );
    }
    let names: Vec<&str> = CLASSES.iter().map(|(_, name, ..)| *name).collect();
    assert_eq!(listed, names);
}

/// A refusal leaves its class out of what it requires, so that an older program's refusal is still one.
///
/// Scenario: the contract of a refusal is read for what a refusal requires.
///
/// Expected behavior:
/// - it requires its code, its message and whether to retry, and not its class.
#[test]
fn a_refusal_does_not_require_its_class() {
    let root = schema(REFUSAL);

    assert_eq!(
        root["required"],
        Value::from(vec!["code", "message", "retryable"])
    );
}

/// A refusal's details are written under `details` as they were given, and the last that were given are kept.
///
/// Scenario: a refusal is given details twice, the second time a file and a line.
///
/// Expected behavior:
/// - it is written with the second details whole under `details`, after whether to retry.
#[test]
fn a_refusal_writes_the_details_that_it_was_given() {
    let details = |pairs: &[(&str, Value)]| {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect()
    };
    let refusal = Refusal::new(Code::BadPolicy, "Refused.")
        .with_details(details(&[("first", Value::from(true))]))
        .with_details(details(&[
            ("file", Value::from("board.toml")),
            ("line", Value::from(3)),
        ]));

    assert_eq!(
        serde_json::to_string(&refusal).unwrap(),
        r#"{"code":"bad_policy","class":"invalid","message":"Refused.","retryable":false,"details":{"file":"board.toml","line":3}}"#
    );
}

/// The finer cause that a refusal is given is the one that its reader reads: it is written under `reason`, apart from the details, and the last that was given is kept.
///
/// Scenario: a refusal is given a cause, then details, and then another cause; it is written, and what was written is read, and written again.
///
/// Expected behavior:
/// - it is written with the second cause under `reason`, after whether to retry, and then with the details as they were given;
/// - it reads as the refusal that was written, and is written again as it came;
/// - asked for its cause, it gives the second, and a refusal that was given none gives none.
#[test]
fn the_cause_that_a_refusal_is_given_is_the_cause_that_is_read() {
    let details = Map::from_iter([("folder".to_owned(), Value::from("/f"))]);
    let given = Refusal::new(Code::DatabaseDown, "Refused.")
        .with_reason("root")
        .with_details(details)
        .with_reason("in_use");
    let line = r#"{"code":"database_down","class":"conflict","message":"Refused.","retryable":false,"reason":"in_use","details":{"folder":"/f"}}"#;

    let written = serde_json::to_string(&given).unwrap();
    let read: Refusal = serde_json::from_str(line).unwrap();

    assert_eq!(written, line);
    assert_eq!(read, given);
    assert_eq!(serde_json::to_string(&read).unwrap(), line);
    assert_eq!(read.reason(), Some("in_use"));
    assert_eq!(Refusal::new(Code::Bug, "Refused.").reason(), None);
}

/// A refusal reads back as it was written, and one that says its class or whether to retry apart from its code does not read; an older program's, which says no class, reads.
///
/// Scenario: a refusal with details is written and read again; then its written form is read with its class changed, with whether to retry changed, and with no class.
///
/// Expected behavior:
/// - the written refusal reads as the one that was written;
/// - the one with another class, and the one with another answer to whether to retry, are refused;
/// - the one with no class reads, with its code's class.
#[test]
fn a_refusal_reads_back_and_never_apart_from_its_code() {
    let refusal = Refusal::new(Code::Stale, "Refused.").with_details(
        [("revision".to_owned(), Value::from(3))]
            .into_iter()
            .collect(),
    );
    let written = serde_json::to_value(&refusal).unwrap();
    let changed = |field: &str, value: Option<Value>| {
        let mut changed = written.clone();
        let fields = changed.as_object_mut().unwrap();
        match value {
            Some(value) => fields.insert(field.to_owned(), value),
            None => fields.remove(field),
        };
        serde_json::from_value::<Refusal>(changed)
    };

    assert_eq!(
        serde_json::from_value::<Refusal>(written.clone()).unwrap(),
        refusal
    );
    assert!(changed("class", Some(Value::from("transient"))).is_err());
    assert!(changed("retryable", Some(Value::from(true))).is_err());
    assert_eq!(changed("class", None).unwrap(), refusal);
}

/// A refusal of a code that a newer program wrote reads, keeping that code, its class, known or not, and whether to retry as they were written, and is written back as it came.
///
/// Scenario: three refusals of the code `overdrawn`, which this program does not know, are read and written again: one of the class `conflict`, one of the class `overdue`, which it does not know either, and one worth trying again that says no class.
///
/// Expected behavior:
/// - each reads with a code that equals none that this program knows, and whether to retry as it was written;
/// - the first exits as a conflict does, and the others 1, as for a bug;
/// - each is written back as it came.
#[test]
fn a_refusal_of_a_newer_code_reads_and_is_written_back_as_it_came() {
    let written = [
        json!({"code": "overdrawn", "class": "conflict", "message": "m", "retryable": false}),
        json!({"code": "overdrawn", "class": "overdue", "message": "m", "retryable": false}),
        json!({"code": "overdrawn", "message": "m", "retryable": true}),
    ];

    let read: Vec<Refusal> = written
        .iter()
        .map(|written| serde_json::from_value(written.clone()).unwrap())
        .collect();

    assert_eq!(
        read.iter()
            .map(|refusal| (
                refusal.code() == Open::Unknown(Value::from("overdrawn")),
                refusal.exit(),
                refusal.retryable()
            ))
            .collect::<Vec<_>>(),
        [(true, 4, false), (true, 1, false), (true, 1, true)]
    );
    assert_eq!(
        read.iter()
            .map(|refusal| serde_json::to_value(refusal).unwrap())
            .collect::<Vec<_>>(),
        written
    );
}

/// A refusal's code is printed as it is published, so that a log line says it as a caller reads it.
///
/// Scenario: the code of a refusal of each code, and of one of the code `overdrawn`, which this program does not know, is printed.
///
/// Expected behavior:
/// - each is the text that the table gives it, and the last is `overdrawn`.
#[test]
fn a_code_is_printed_as_it_is_published() {
    for (code, written, _) in CODES {
        assert_eq!(Refusal::new(*code, "m").code().to_string(), *written);
    }
    let newer = json!({"code": "overdrawn", "message": "m", "retryable": true});
    let newer = serde_json::from_value::<Refusal>(newer).unwrap();

    assert_eq!(newer.code().to_string(), "overdrawn");
}

/// A walk that failed says how far it came, as its contract states it: the card, the steps that were seen, and the line that closed the card, where one did.
///
/// Scenario: the refusal `smoke_failed` of a sample walk is written in the envelope of `smoke`; then with the line that closed its card left out; then with no details, with no card, and with no steps.
///
/// Expected behavior:
/// - the contract admits the first two, and refuses each of the others.
#[test]
fn a_walk_that_failed_says_how_far_it_came() {
    let contract = schema(SMOKE);
    let refusal = Refusal::new(Code::SmokeFailed, "Refused.").with_shape(&Unfinished::sample());
    let envelope = Envelope::<Smoke>::refused("firstorder smoke", refusal, "Ask.", Vec::new());
    let written = serde_json::to_value(envelope).unwrap();

    let without = |parent: &str, name: &str| {
        let mut without = written.clone();
        let fields = without.pointer_mut(parent).unwrap();
        fields.as_object_mut().unwrap().remove(name).unwrap();
        without
    };

    assert!(admits(&contract, &written), "{written}");
    assert!(admits(&contract, &without("/error/details", "closed")));
    assert!(!admits(&contract, &without("/error", "details")));
    for name in ["card", "steps"] {
        assert!(!admits(&contract, &without("/error/details", name)));
    }
}

/// Each contract that holds a refusal refers to the contract of a refusal for the refusal, its code and its class, and holds none of the three itself, so that a code is written in one contract.
///
/// Scenario: the definitions `Refusal`, `Code` and `Class` of each contract that the crate writes, but the refusal's own, are read.
///
/// Expected behavior:
/// - the contracts that hold a refusal are those that this test lists, and hold all three, each a reference to the contract of a refusal, with no more beside the refusal's than its `if` and its `then`;
/// - no other contract holds any of the three.
#[test]
fn each_contract_refers_to_the_one_refusal() {
    let shared = [
        ("Refusal", json!({"$ref": "refusal.json"})),
        ("Code", json!({"$ref": "refusal.json#/$defs/Code"})),
        ("Class", json!({"$ref": "refusal.json#/$defs/Class"})),
    ];
    let mut holding = Vec::new();

    for file in generated() {
        let root = schema(&file.text);
        let held: Vec<Value> = shared
            .iter()
            .filter_map(|(name, _)| root["$defs"].get(*name).cloned())
            .map(|mut definition| {
                if let Some(definition) = definition.as_object_mut() {
                    definition.retain(|key, _| key != "if" && key != "then");
                }
                definition
            })
            .collect();
        if held.is_empty() || file.path == "contracts/refusal.json" {
            continue;
        }

        let referred: Vec<Value> = shared.iter().map(|(_, to)| to.clone()).collect();
        assert_eq!(held, referred, "{}", file.path);
        holding.push(file.path);
    }
    assert_eq!(
        holding,
        [
            "contracts/describe.json",
            "contracts/listing.json",
            "contracts/skill-show.json",
            "contracts/skill-install.json",
            "contracts/dev-cases.json",
            "contracts/dev-read.json",
            "contracts/policy-check.json",
            "contracts/receipt.json",
            "contracts/serve.json",
            "contracts/up.json",
            "contracts/smoke.json",
            "contracts/doctor.json",
            "contracts/card-view.json",
            "contracts/card-why.json",
            "contracts/cards-page.json",
            "contracts/asks-page.json",
            "contracts/ask-view.json",
            "contracts/committed.json",
            "contracts/feed.json",
            "contracts/feed-page.json",
            "contracts/dev-replay.json",
            "contracts/migrate.json",
            "contracts/org-create.json",
            "contracts/org-invite.json",
            "contracts/org-list.json",
            "contracts/automation-create.json",
            "contracts/caller.json",
            "contracts/permission-list.json",
            "contracts/policy.json",
            "contracts/organisation-state.json",
            "contracts/boards.json",
            "contracts/settings.json",
            "contracts/tags.json",
            "contracts/repositories.json",
            "contracts/pools.json",
            "contracts/pool-runner.json",
            "contracts/turn-host.json",
            "contracts/deliveries.json",
        ]
    );
}
