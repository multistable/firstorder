// SPDX-License-Identifier: Apache-2.0
//! A client's write of an object: what its body takes, drops and refuses, and how it is judged against the object as held.

use firstorder_wire::object::{
    BoardSpec, Etag, Expect, Generation, Id, ManagedBy, Object, Write, judged,
};
use firstorder_wire::{Code, Refusal, Sample};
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

/// A write with no spec makes an object from its id alone, and one with no manager names none.
///
/// Scenario: the empty body is read as a write to the board `ops`.
///
/// Expected behavior:
/// - its spec is the empty one, and it hands the object to no manager.
#[test]
fn a_write_with_no_spec_makes_an_object_from_its_id_alone() {
    let write = Write::<BoardSpec>::read(&id("ops"), &json!({})).unwrap();

    assert_eq!(
        write,
        Write {
            spec: BoardSpec::default(),
            managed_by: None,
        }
    );
}

/// What a read answered is a write: the server's own fields are taken and dropped, and the id and the manager are read.
///
/// Scenario: the sample board that a Terraform workspace manages is written as a read answers it, with its etag, generation, defaults and status, and read as a write to its own address, `core`.
///
/// Expected behavior:
/// - its spec is the sample's, the prefix `CORE` and a reopen window of 7 days;
/// - it hands the object to the manager that it names, `terraform` and `infra-main`.
#[test]
fn a_read_edited_is_a_write_whose_servers_fields_are_dropped() {
    let object = Object::<BoardSpec>::samples().remove(1);
    let body = serde_json::to_value(&object).unwrap();

    let write = Write::<BoardSpec>::read(&id("core"), &body).unwrap();

    assert_eq!(
        serde_json::to_value(&write.spec).unwrap(),
        json!({"prefix": "CORE", "reopen_within_days": 7})
    );
    assert_eq!(write.managed_by, Some(manager("terraform", "infra-main")));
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
            {"location": "value", "pointer": "/kind", "message": "No field of a write has this name: it holds `spec`, and may hold `id` and `managed_by`."},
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

    let made = judged(Some(&ops), &Expect::Absent, None, None).unwrap_err();
    let gone = judged::<BoardSpec>(None, &read, None, None).unwrap_err();
    let moved = judged(Some(&ops), &read, None, None).unwrap_err();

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

    let person = judged(Some(&managed), &at, None, None).unwrap_err();
    let elsewhere = judged(Some(&managed), &at, Some(&other), None).unwrap_err();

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
        judged(Some(&managed), &at, Some(&workspace), Some(folder.clone())).unwrap(),
        Some(folder)
    );
    assert_eq!(judged(Some(&by_hand), &at, None, None).unwrap(), None);
    assert_eq!(
        judged(Some(&by_hand), &at, Some(&workspace), None).unwrap(),
        Some(workspace.clone())
    );
    assert_eq!(
        judged::<BoardSpec>(None, &Expect::Absent, Some(&workspace), None).unwrap(),
        Some(workspace)
    );
}
