// SPDX-License-Identifier: Apache-2.0
//! A write of an organisation's settings that is refused, or that the store fails: what it is answered, and that nothing of it is kept.

use board_infrastructure::testing::Empty;
use board_ports::Failure;
use firstorder_board_application::{
    Judging, Sender, SentWrite, Then, keep_policy_files, write_settings,
};
use serde_json::{Value, json};
use wire::Refusal;
use wire::access::{At, Caller, Role};
use wire::object::{Etag, Expect, Object, SettingsSpec};
use wire::policy::default_policy;

use crate::given::{Granted, caller, first_owner, judging, kept, person};
use crate::objects::written::{held, holding, organisation, owner, workspace, write_as, written};
use crate::twisted::{Twist, Twisted};

/// Returns the refusal of `answer` as JSON writes it.
fn refusal(answer: Result<Object<SettingsSpec>, Box<Refusal>>) -> Value {
    serde_json::to_value(answer.unwrap_err()).unwrap()
}

/// A write at an etag that the settings are no longer at is refused, and one by another than their manager is, and neither writes anything, kept or asked about.
///
/// Scenario: the workspace `infra` writes a name, which it manages from then; then it writes at the etag that stood before, and a person writes at the etag that stands, each once to be kept and once to keep nothing.
///
/// Expected behavior:
/// - the first is refused `stale` both times;
/// - the second is refused `managed_elsewhere` both times, with the workspace as its details;
/// - the store holds what it held after the workspace's first write.
#[tokio::test]
async fn a_write_at_an_old_etag_or_by_another_than_the_manager_writes_nothing() {
    let empty = holding().await;
    let store = empty.store();
    let old = held(&empty).await.settings;
    let infra = workspace();
    let body = |name: &str| json!({"spec": {"name": name}});
    written(&store, body("Acme"), &old.etag, Some(&infra), Then::Keep)
        .await
        .unwrap();
    let before = held(&empty).await;

    let mut stale = Vec::new();
    let mut elsewhere = Vec::new();
    for then in [Then::Keep, Then::KeepNothing] {
        let late = written(&store, body("Late"), &old.etag, Some(&infra), then).await;
        stale.push(refusal(late));
        let by_hand = written(&store, body("Hand"), &before.settings.etag, None, then).await;
        elsewhere.push(refusal(by_hand));
    }
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    for refused in &stale {
        assert_eq!(refused["code"], "stale", "{refused}");
    }
    for refused in &elsewhere {
        assert_eq!(refused["code"], "managed_elsewhere", "{refused}");
        assert_eq!(refused["details"], json!(infra));
    }
    assert_eq!(after, before);
}

/// A write that does not read, or whose policy would not hold, is refused once with each problem at its place in the body, and writes nothing.
///
/// Scenario: a write gives an ask that is passed on after no hour, a field `colour`, and a zone that is none; it is sent to be kept, and then to keep nothing.
///
/// Expected behavior:
/// - both are refused `invalid` with the same three problems, in no file: at `/spec/unseen_ask_after_hours`, at `/spec/colour` and at `/spec/zone`;
/// - the store holds what it held.
#[tokio::test]
async fn a_write_that_would_leave_a_policy_that_does_not_hold_says_each_problem_at_its_place() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;
    let body =
        json!({"spec": {"unseen_ask_after_hours": 0, "colour": "red", "zone": "Europe/Atlantis"}});

    let mut refused = Vec::new();
    for then in [Then::Keep, Then::KeepNothing] {
        let answer = written(&store, body.clone(), &before.settings.etag, None, then).await;
        refused.push(refusal(answer));
    }
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(refused[0], refused[1]);
    assert_eq!(refused[0]["code"], "invalid");
    let problems = refused[0]["details"]["problems"].as_array().unwrap();
    let places: Vec<Value> = problems
        .iter()
        .map(|problem| json!([problem["file"], problem["pointer"]]))
        .collect();
    assert_eq!(
        places,
        [
            json!([null, "/spec/unseen_ask_after_hours"]),
            json!([null, "/spec/colour"]),
            json!([null, "/spec/zone"]),
        ]
    );
    assert_eq!(after, before);
}

/// A write is judged with the whole policy that it would leave, so that a policy which does not hold for another reason takes no write, and says why in its own file.
///
/// Scenario: the policy kept last declares neither `paused` nor `quarantined`, which the board asks of every policy, and a name is written to the settings.
///
/// Expected behavior:
/// - the write is refused `invalid`, with one problem in `tags.toml` for each of the two tags;
/// - the store holds what it held.
#[tokio::test]
async fn a_write_beside_a_policy_that_does_not_hold_is_told_the_other_files_problems() {
    let empty = kept(&["main"]).await;
    let before = held(&empty).await;

    let body = json!({"spec": {"name": "Acme"}});
    let etag = &before.settings.etag;
    let refused = refusal(written(&empty.store(), body, etag, None, Then::Keep).await);
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(refused["code"], "invalid");
    let problems = refused["details"]["problems"].as_array().unwrap();
    let files: Vec<&Value> = problems.iter().map(|problem| &problem["file"]).collect();
    assert_eq!(files, ["tags.toml", "tags.toml"]);
    assert_eq!(after, before);
}

/// Only who holds the permission `settings.manage` writes the settings, and a caller without it is told so before anything of the write is judged; an agent on an admin's laptop never holds it.
///
/// Scenario: an engineer of the policy with no grant writes a body that is no object, at an etag that never stood; an agent on the owner's laptop writes a name; then the engineer is granted `admin` and writes a name.
///
/// Expected behavior:
/// - the engineer is refused `not_permitted`, for want of a grant, which an `admin` can give, and the laptop so for its credential's ceiling;
/// - neither writes anything, and the admin's write is kept.
#[tokio::test]
async fn a_caller_without_the_permission_is_refused_before_the_write_is_judged() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;
    let listed = judging(&["main"]);
    let laptop = Caller::Laptop {
        actor: first_owner(),
        role: Role::Owner,
    };
    let body = json!({"spec": {"name": "Acme"}});
    let expect = Expect::At(before.settings.etag.clone());
    let sent = SentWrite {
        body: &body,
        expect: &expect,
        writer: None,
        hands_to: None,
        then: Then::Keep,
    };
    let broken = SentWrite {
        body: &json!(7),
        expect: &Expect::At(Etag::new("never")),
        ..sent
    };

    let engineers = refusal(write_as(&store, &listed, &caller(), &broken).await);
    let laptops = refusal(write_as(&store, &listed, &laptop, &sent).await);
    let after = held(&empty).await;
    let granted = Granted::default();
    granted.give(person(), "admin", At::Organisation);
    let sender = Sender {
        organisation: &organisation(),
        caller: &caller(),
    };
    let admins = write_settings(&store, &granted, &listed, &sender, &sent).await;
    let at_last = held(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(
        [&engineers["code"], &laptops["code"]],
        ["not_permitted", "not_permitted"]
    );
    assert_eq!(
        engineers["details"],
        json!({"step": "given", "permission": "settings.manage", "missing": "grant", "ask": ["admin"]})
    );
    assert_eq!(laptops["details"]["step"], "ceiling");
    assert_eq!(laptops["details"]["missing"], "ceiling");
    assert_eq!(after, before);
    assert_eq!(admins, Ok(at_last.settings));
    assert_eq!(at_last.number, 2);
}

/// A write whose caller was read under other people than the policy's is judged by nobody's old role: it is refused `busy`, to be sent again.
///
/// Scenario: a policy that lists a person is kept, and the owner writes a name, read as one of a policy that lists nobody; and then as one of the policy that is kept.
///
/// Expected behavior:
/// - the first is refused `busy`, and nothing is written;
/// - the second is kept.
#[tokio::test]
async fn a_caller_read_under_other_people_is_told_to_send_the_write_again() {
    let empty = holding().await;
    let store = empty.store();
    let mut files = default_policy();
    let people = "[[person]]\nemail = \"ada@example.com\"\nname = \"Ada\"\nrole = \"engineer\"\n";
    files.insert("people.toml".to_owned(), people.to_owned());
    keep_policy_files(&store, &files).await.unwrap();
    let before = held(&empty).await;
    let old = judging(&["main"]);
    let now = Judging {
        people: wire::policy::Policy::read(&files).unwrap().people,
        ..old.clone()
    };
    let body = json!({"spec": {"name": "Acme"}});
    let sent = SentWrite {
        body: &body,
        expect: &Expect::At(before.settings.etag.clone()),
        writer: None,
        hands_to: None,
        then: Then::Keep,
    };

    let refused = refusal(write_as(&store, &old, &owner(), &sent).await);
    let after = held(&empty).await;
    let kept = write_as(&store, &now, &owner(), &sent).await;
    empty.remove().await.unwrap();

    assert_eq!(refused["code"], "busy");
    assert_eq!(after, before);
    assert!(kept.is_ok(), "{kept:?}");
}

/// A store that fails keeps the whole of a write or none of it: its policy, its settings and its line together.
///
/// Scenario: a write of a name meets a connection that goes as the unit reads its time, after the policy and the settings were written in it; then a time that does not read; then a connection that goes as the unit finishes, which keeps nothing; and then one that goes once the unit is kept. The same write is sent again after that.
///
/// Expected behavior:
/// - the four are refused `busy`, `bug`, `busy` and `busy`, and no answer speaks of a key, which a write has none of;
/// - after each of the first three the store holds what it held, and after the fourth the policy is at 2 with its line;
/// - the write sent again is refused `stale`, so that it is kept once.
#[tokio::test]
async fn a_failure_of_the_store_keeps_the_whole_write_or_none_of_it() {
    let empty = holding().await;
    let before = held(&empty).await;
    let body = json!({"spec": {"name": "Acme"}});
    let etag = &before.settings.etag;
    let through = async |empty: &Empty, twist: Twist| {
        let store = Twisted::new(empty.store(), twist);
        refusal(written(&store, body.clone(), etag, None, Then::Keep).await)
    };

    let mut refused = Vec::new();
    for twist in [
        Twist::FailedAtNow(Failure::Lost),
        Twist::FailedAtNow(Failure::Corrupt("The head does not read.".to_owned())),
        Twist::DroppedThenLost,
    ] {
        refused.push(through(&empty, twist).await);
        assert_eq!(held(&empty).await, before);
    }
    refused.push(through(&empty, Twist::KeptThenLost).await);
    let after = held(&empty).await;
    let again = refusal(written(&empty.store(), body.clone(), etag, None, Then::Keep).await);
    let at_last = held(&empty).await;
    empty.remove().await.unwrap();

    let codes: Vec<&Value> = refused.iter().map(|refused| &refused["code"]).collect();
    assert_eq!(codes, ["busy", "bug", "busy", "busy"]);
    for refused in &refused {
        let message = refused["message"].as_str().unwrap();
        assert!(!message.contains("key"), "{message}");
    }
    assert_eq!((after.number, after.lines.len()), (2, 1));
    assert_eq!(again["code"], "stale");
    assert_eq!(at_last, after);
}
