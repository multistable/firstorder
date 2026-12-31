// SPDX-License-Identifier: Apache-2.0
//! A client's write of an object: what its body takes, drops and refuses, and how it is judged against the object as held.

use firstorder_wire::object::{
    BoardSpec, Etag, Expect, Generation, Id, ManagedBy, Object, SettingsSpec, Write, judged,
};
use firstorder_wire::policy::{Boards, Tag};
use firstorder_wire::{Code, Location, Problem, Refusal, Sample};
use serde_json::{Value, json};

/// Returns the id `text`.
fn id(text: &str) -> Id {
    Id::try_from(text.to_owned()).unwrap()
}

/// Returns the manager `manager` of the id `id`.
fn manager(manager: &str, id: &str) -> ManagedBy {
    serde_json::from_value(json!({"manager": manager, "id": id})).unwrap()
}

/// Returns `refusal` as it is written.
fn written(refusal: &Refusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// Returns a board as held: by hand, or managed by `managed_by`, at the etag `held`.
fn held(managed_by: Option<ManagedBy>) -> Object<BoardSpec> {
    Object::new(
        id("ops"),
        Etag::new("held"),
        Generation::FIRST,
        managed_by,
        BoardSpec::default(),
        std::collections::BTreeMap::new(),
    )
}

/// Returns a write of an empty spec.
fn empty() -> Write<BoardSpec> {
    Write {
        spec: BoardSpec::default(),
    }
}

/// A write with no spec makes an object from its id alone.
///
/// Scenario: the empty body is read as a write to the board `ops`.
///
/// Expected behavior:
/// - its spec is the empty one.
#[test]
fn a_write_with_no_spec_makes_an_object_from_its_id_alone() {
    let write = Write::<BoardSpec>::read(&id("ops"), &json!({})).unwrap();

    assert_eq!(write, empty());
}

/// What a read answered of an object that nobody manages is a write: the server's own fields are taken and dropped, and the id is read.
///
/// Scenario: the sample board `core`, managed by hand here, is written as a read answers it, with its etag, generation, defaults and status, and read as a write to its own address.
///
/// Expected behavior:
/// - its spec is the sample's, the prefix `CORE` and a reopen window of 7 days.
#[test]
fn a_read_edited_is_a_write_whose_servers_fields_are_dropped() {
    let object = Object {
        managed_by: None,
        ..Object::<BoardSpec>::samples().remove(1)
    };
    let body = serde_json::to_value(&object).unwrap();

    let write = Write::<BoardSpec>::read(&id("core"), &body).unwrap();

    assert_eq!(
        serde_json::to_value(&write.spec).unwrap(),
        json!({"prefix": "CORE", "reopen_within_days": 7})
    );
}

/// A body names no manager, in any collection, since no request says which manager it comes from, and an object that a body handed over could be written over HTTP by nobody again.
///
/// Scenario: a write to the board `ops`, one to the settings and one to the tag `late` each name a Terraform workspace as the object's manager, beside a spec that reads; then the first names one that does not read.
///
/// Expected behavior:
/// - each is refused `invalid`, with one problem, at `/managed_by`, in the words that this test writes out.
#[test]
fn a_write_names_no_manager_whatever_its_collection() {
    let named = |spec: Value| {
        let workspace = manager("terraform", "infra-main");
        json!({"spec": spec, "managed_by": workspace})
    };
    let means = json!({"means": "It is late."});

    let refused = [
        Write::<BoardSpec>::read(&id("ops"), &named(json!({}))).map(|_| ()),
        Write::<SettingsSpec>::read(&id("settings"), &named(json!({}))).map(|_| ()),
        Write::<Tag>::read(&id("late"), &named(means)).map(|_| ()),
        Write::<BoardSpec>::read(&id("ops"), &json!({"managed_by": "terraform"})).map(|_| ()),
    ];

    for refused in refused {
        let refused = refused.unwrap_err();
        assert_eq!(refused.code(), Code::Invalid);
        assert_eq!(
            written(&refused)["details"],
            json!({"problems": [{
                "location": "value",
                "pointer": "/managed_by",
                "message": "No request says yet which manager it comes from, so a write names none.",
            }]})
        );
    }
}

/// A field that is the server's own is dropped whatever it holds, since a client may send back one that it could not read.
///
/// Scenario: a write to `ops` gives a reopen window of 7 days, and beside its spec an etag that is a number, a generation that is a text, defaults that are a list and a status that is a text.
///
/// Expected behavior:
/// - it is read, with the reopen window alone in its spec.
#[test]
fn a_servers_field_of_the_wrong_type_is_dropped() {
    let body = json!({
        "etag": 7,
        "generation": "first",
        "defaults": [],
        "status": "ready",
        "spec": {"reopen_within_days": 7},
    });

    let write = Write::<BoardSpec>::read(&id("ops"), &body).unwrap();

    let spec = BoardSpec {
        reopen_within_days: Some(7),
        ..BoardSpec::default()
    };
    assert_eq!(write, Write { spec });
}

/// What a judge of the spec finds is said with what does not read, in one refusal, and the judge is given what does read.
///
/// Scenario: a write to `ops` gives a reopen window of −1, `hidden` and a field `colour`, and its judge finds a problem at `/spec/hidden`; then a write with `hidden` alone, to the same judge.
///
/// Expected behavior:
/// - the first is refused `invalid` with three problems: the two that do not read, in the order of the spec's fields, and then the judge's, which was given `hidden` alone;
/// - the second is refused with the judge's alone.
#[test]
fn what_a_judge_finds_is_said_with_what_does_not_read() {
    let judge = |spec: &BoardSpec| {
        assert_eq!(serde_json::to_value(spec).unwrap(), json!({"hidden": true}));
        vec![Problem::at(
            Location::value(&["spec", "hidden"]),
            "Not here.",
        )]
    };
    let pointers = |spec: Value| -> Value {
        let body = json!({"spec": spec});
        let refused = Write::read_and_judge(&id("ops"), &body, judge).unwrap_err();
        assert_eq!(refused.code(), Code::Invalid);
        let problems = written(&refused)["details"]["problems"].take();
        problems
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["pointer"].clone())
            .collect()
    };

    let both = pointers(json!({"reopen_within_days": -1, "hidden": true, "colour": "red"}));
    let alone = pointers(json!({"hidden": true}));

    assert_eq!(
        both,
        json!(["/spec/reopen_within_days", "/spec/colour", "/spec/hidden"])
    );
    assert_eq!(alone, json!(["/spec/hidden"]));
}

/// A write refuses, each at its path, an id that is not its address's, a field that it does not know at its top or in its spec, and a value of its spec that does not read.
///
/// Scenario: a write to `ops` gives the id `other`, a field `kind`, an etag that it drops, and a spec with a prefix in small letters, a field `colour` and a reopen window of −1.
///
/// Expected behavior:
/// - it is refused `invalid`, of the class of invalid requests, with the HTTP status 422;
/// - its five problems are the id's and `kind`'s, then the prefix's, `colour`'s and the reopen window's, in that order, each with its sentence;
/// - its message says how many there are, and the first.
#[test]
fn a_write_refuses_each_field_that_it_does_not_know_at_its_path() {
    let body = json!({
        "id": "other",
        "kind": "Board",
        "etag": "dropped",
        "spec": {"prefix": "ops", "colour": "red", "reopen_within_days": -1},
    });

    let refused = Write::<BoardSpec>::read(&id("ops"), &body).unwrap_err();

    assert_eq!(
        (
            written(&refused)["code"].clone(),
            written(&refused)["class"].clone(),
            refused.status()
        ),
        (json!("invalid"), json!("invalid"), 422)
    );
    assert_eq!(
        written(&refused)["details"],
        json!({"problems": [
            {"location": "value", "pointer": "/id", "message": "The id is the address's, `ops`, where the write gives one."},
            {"location": "value", "pointer": "/kind", "message": "No field of a write has this name: it holds `spec`, and may hold `id`."},
            {"location": "value", "pointer": "/spec/prefix", "message": "A board's prefix is one or more capitals from A to Z."},
            {"location": "value", "pointer": "/spec/colour", "message": "No field of this spec has this name."},
            {"location": "value", "pointer": "/spec/reopen_within_days", "message": "The value does not read: invalid value: integer `-1`, expected u32."},
        ]})
    );
    assert_eq!(
        written(&refused)["message"],
        "The write has 5 problems, each in `details`; the first is at `/id`: The id is the address's, `ops`, where the write gives one."
    );
}

/// A body or a spec that is no JSON object is refused as a whole.
///
/// Scenario: a list is read as a write; then a write whose spec is a text.
///
/// Expected behavior:
/// - the first is refused `invalid`, with one problem of the body as a whole, whose message says no place;
/// - the second is refused `invalid`, with one problem at `/spec`, whose message says that pointer.
#[test]
fn a_body_or_a_spec_that_is_no_object_is_refused_whole() {
    let list = Write::<BoardSpec>::read(&id("ops"), &json!([])).unwrap_err();
    let text = Write::<BoardSpec>::read(&id("ops"), &json!({"spec": "ops"})).unwrap_err();

    assert_eq!(
        written(&list)["details"],
        json!({"problems": [{"location": "whole", "message": "A write is a JSON object."}]})
    );
    assert_eq!(
        written(&list)["message"],
        "The write has a problem: A write is a JSON object."
    );
    assert_eq!(
        written(&text)["details"],
        json!({"problems": [{"location": "value", "pointer": "/spec", "message": "A spec is a JSON object."}]})
    );
    assert_eq!(
        written(&text)["message"],
        "The write has a problem at `/spec`: A spec is a JSON object."
    );
}

/// A write that makes an object is refused where one is held, and a write that replaces one is refused where the object is not at the etag that it read.
///
/// Scenario: a write that makes `ops` is judged where `ops` is held; writes that replace it are judged where none is held, and where it is held at another etag.
///
/// Expected behavior:
/// - the first is refused `already_exists`, of the class of conflicts, with the HTTP status 409;
/// - the other two are refused `stale`, with the HTTP status 409.
#[test]
fn a_write_is_refused_where_what_it_expects_does_not_hold() {
    let ops = held(None);
    let read = Expect::At(Etag::new("read"));

    let write = empty();
    let made = judged(Some(&ops), &Expect::Absent, None, None, &write).unwrap_err();
    let gone = judged(None, &read, None, None, &write).unwrap_err();
    let moved = judged(Some(&ops), &read, None, None, &write).unwrap_err();

    assert_eq!(
        (made.code() == Code::AlreadyExists, made.status()),
        (true, 409)
    );
    assert_eq!((gone.code() == Code::Stale, gone.status()), (true, 409));
    assert_eq!((moved.code() == Code::Stale, moved.status()), (true, 409));
}

/// Only an object's manager writes it, and a manager that first writes an object that nobody manages takes it.
///
/// Scenario: an object that `terraform` `infra-main` manages is written by a person, by another workspace, and by its manager, which hands it to a folder's applier; an object that nobody manages is written by a person and by `terraform` `infra-main`; and an object is made by that workspace.
///
/// Expected behavior:
/// - the person's and the other workspace's writes are refused `managed_elsewhere`, of the class of refusals of rights, with the HTTP status 403, naming the manager in `details`;
/// - the manager's write hands the object to the folder's applier;
/// - the person's write to the object that nobody manages leaves it so, and the workspace's takes it;
/// - the object that the workspace makes is its own.
#[test]
fn only_the_manager_writes_an_object_that_one_manages() {
    let workspace = manager("terraform", "infra-main");
    let other = manager("terraform", "infra-other");
    let folder = manager("files", "policy");
    let managed = held(Some(workspace.clone()));
    let by_hand = held(None);
    let at = Expect::At(Etag::new("held"));

    let write = empty();
    let person = judged(Some(&managed), &at, None, None, &write).unwrap_err();
    let elsewhere = judged(Some(&managed), &at, Some(&other), None, &write).unwrap_err();

    for refused in [&person, &elsewhere] {
        assert_eq!(
            (refused.code() == Code::ManagedElsewhere, refused.status()),
            (true, 403)
        );
        assert_eq!(
            written(refused)["details"],
            json!({"manager": "terraform", "id": "infra-main"})
        );
    }
    assert_eq!(
        judged(Some(&managed), &at, Some(&workspace), Some(&folder), &write).unwrap(),
        Some(folder)
    );
    assert_eq!(
        judged(Some(&by_hand), &at, None, None, &write).unwrap(),
        None
    );
    assert_eq!(
        judged(Some(&by_hand), &at, Some(&workspace), None, &write).unwrap(),
        Some(workspace.clone())
    );
    assert_eq!(
        judged(None, &Expect::Absent, Some(&workspace), None, &write).unwrap(),
        Some(workspace)
    );
}

/// A field that is fixed when the object is made is carried by a write only as it stands, and one that a write changes is refused at the field.
///
/// Scenario: the board `ops` is held, once with the prefix `OPS` written in its spec, and once with it left out, so that `OPS`, its id's letters, is in force. Each is written with the prefix `OPS`, with the prefix `WEB`, and with none.
///
/// Expected behavior:
/// - the prefix `OPS` is taken of both, and none of the board that leaves it out;
/// - the prefix `WEB` is refused of both, and none of the board that gives one: each `invalid`, with one problem at `/spec/prefix`;
/// - a write at another etag that changes the prefix is refused `stale`.
#[test]
fn a_write_that_changes_a_fixed_field_is_refused_at_the_field() {
    let spec = |prefix: Option<&str>| -> BoardSpec {
        let given = prefix.map_or_else(|| json!({}), |prefix| json!({"prefix": prefix}));
        serde_json::from_value(given).unwrap()
    };
    let default = Boards::samples().remove(0).board.remove(0);
    let board = |prefix: Option<&str>| {
        let spec = spec(prefix);
        let (_, defaults) = spec.in_force(&id("ops"), &default);
        Object::new(
            id("ops"),
            Etag::new("held"),
            Generation::FIRST,
            None,
            spec,
            defaults,
        )
    };
    let write = |held: &Object<BoardSpec>, etag: &str, prefix: Option<&str>| {
        let write = Write { spec: spec(prefix) };
        judged(Some(held), &Expect::At(Etag::new(etag)), None, None, &write)
    };
    let (gives, leaves_out) = (board(Some("OPS")), board(None));

    assert_eq!(write(&gives, "held", Some("OPS")), Ok(None));
    assert_eq!(write(&leaves_out, "held", Some("OPS")), Ok(None));
    assert_eq!(write(&leaves_out, "held", None), Ok(None));
    for (held, prefix) in [
        (&gives, Some("WEB")),
        (&gives, None),
        (&leaves_out, Some("WEB")),
    ] {
        let refused = write(held, "held", prefix).unwrap_err();
        assert_eq!(refused.code(), Code::Invalid, "{prefix:?}");
        assert_eq!(
            written(&refused)["details"],
            json!({"problems": [{
                "location": "value",
                "pointer": "/spec/prefix",
                "message": "The field is set when the object is made, and never changed: a write gives it as it stands.",
            }]}),
            "{prefix:?}"
        );
    }
    let stale = write(&gives, "older", Some("WEB")).unwrap_err();
    assert_eq!(stale.code(), Code::Stale);
}
