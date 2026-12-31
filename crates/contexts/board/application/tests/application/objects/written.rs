// SPDX-License-Identifier: Apache-2.0
//! A write of an organisation's settings that is kept, or asked about: the policy's next number, the settings that it leaves, and the one line that tells it; and two writes at once.

use std::num::NonZeroU16;

use board_infrastructure::testing::{Empty, keep_main};
use board_ports::{KeptObject, Store};
use firstorder_board_application::{
    Fed, Judging, Sender, SentWrite, Then, follow, replay, write_settings,
};
use serde_json::{Value, json};
use wire::access::{Caller, OrganisationId, Role, Surface};
use wire::board::ActorId;
use wire::log::{Entry, Event};
use wire::object::{Etag, Expect, Generation, Id, ManagedBy, Object, SettingsSpec};
use wire::policy::PolicyChanged;
use wire::{Code, Open, Refusal};

use crate::given::{Granted, ORGANISATION, first_owner, judging};
use crate::objects::reading::settings_of;

/// Returns an empty database whose store keeps the default policy, which holds and lists nobody, as its first.
pub(crate) async fn holding() -> Empty {
    let empty = Empty::create().await.unwrap();
    keep_main(&empty.store()).await.unwrap();
    empty
}

/// Returns the organisation of the tests.
pub(crate) fn organisation() -> OrganisationId {
    ORGANISATION.parse().unwrap()
}

/// Returns the first owner, who may change the settings, on the page.
pub(crate) fn owner() -> Caller {
    Caller::Person {
        actor: first_owner(),
        role: Role::Owner,
        surface: Surface::Page,
    }
}

/// Returns the Terraform workspace `infra`, as a manager.
pub(crate) fn workspace() -> ManagedBy {
    serde_json::from_value(json!({"manager": "terraform", "id": "infra"})).unwrap()
}

/// What a store holds that a write of the settings may change: the settings as a door reads them, the number of the policy kept last, and the log's lines.
#[derive(Debug, PartialEq)]
pub(crate) struct Held {
    /// The settings.
    pub(crate) settings: Object<SettingsSpec>,
    /// The policy's number.
    pub(crate) number: u32,
    /// The lines.
    pub(crate) lines: Vec<Entry>,
}

/// Returns what the store of `empty` holds.
pub(crate) async fn held(empty: &Empty) -> Held {
    let store = empty.store();
    let unit = store.begin().await.unwrap();
    let (unit, policy) = store.policy(unit).await.unwrap();
    drop(unit);
    let most = NonZeroU16::new(100).unwrap();
    let fed = follow(&store, None, most).await.unwrap().lines;
    Held {
        settings: settings_of(&store).await.unwrap(),
        number: policy.unwrap().number.get().get(),
        lines: fed
            .into_iter()
            .map(|line| match line {
                Fed::Line(entry) => *entry,
                Fed::Newer {
                    seq,
                    card: _,
                    kind,
                    v,
                } => panic!("the line {seq:?} is of a newer program: {kind} {v}"),
                Fed::Unread { seq, card: _, kind } => {
                    panic!("the line {seq:?} does not read: {kind}")
                }
            })
            .collect(),
    }
}

/// Sends the write of `body` at `etag`, by `writer` or by hand, to `store`, by the first owner under a policy that lists nobody else.
pub(crate) async fn written<S: Store>(
    store: &S,
    body: Value,
    etag: &Etag,
    writer: Option<&ManagedBy>,
    then: Then,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    let sent = SentWrite {
        body: &body,
        expect: &Expect::At(etag.clone()),
        writer,
        hands_to: None,
        then,
    };
    write_as(store, &judging(&["main"]), &owner(), &sent).await
}

/// Sends `sent` to `store` by `caller`, as `judging` lists the policy's people, where nobody holds a grant but the ones that the policy implies.
pub(crate) async fn write_as<S: Store>(
    store: &S,
    judging: &Judging,
    caller: &Caller,
    sent: &SentWrite<'_>,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    let sender = Sender {
        organisation: &organisation(),
        caller,
    };
    write_settings(store, &Granted::default(), judging, &sender, sent).await
}

/// Returns what the line `entry` says of the policy's change.
fn change(entry: &Entry) -> PolicyChanged {
    serde_json::from_value(serde_json::to_value(entry).unwrap()["payload"].take()).unwrap()
}

/// A write of the settings that is kept makes the policy's next number, the settings' next generation and etag, and one line that tells the whole of it.
///
/// Scenario: the first owner writes, on the page, a name and the hours of an unseen ask, at the etag that they read; and then, at the etag that this answered, the name alone.
///
/// Expected behavior:
/// - each is answered with the settings as a read gives them after it: the spec as written, generation 2 and then 3, no manager, and an etag that no earlier one is;
/// - the policy is at 3, and the log holds two lines, which name no card, by the owner through the page, the first judged by the policy 1 and the second by the policy 2;
/// - each line's payload is what this test writes out: the number that it made, and the settings with their spec whole;
/// - the cards replay as they are kept.
#[tokio::test]
async fn a_write_of_the_settings_makes_the_policys_next_number_with_its_line() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;

    let body = json!({"spec": {"name": "Acme", "unseen_ask_after_hours": 4}});
    let first = written(&store, body, &before.settings.etag, None, Then::Keep).await;
    let after_first = held(&empty).await;
    let first = first.unwrap();
    let body = json!({"spec": {"name": "Acme"}});
    let second = written(&store, body, &first.etag, None, Then::Keep).await;
    let after = held(&empty).await;
    let drifted = replay(&store).await.unwrap().drifted;
    empty.remove().await.unwrap();

    let second = second.unwrap();
    assert_eq!([&first, &second], [&after_first.settings, &after.settings]);
    let said = |object: &Object<SettingsSpec>| {
        let object = serde_json::to_value(object).unwrap();
        json!([object["spec"], object["generation"], object["managed_by"]])
    };
    assert_eq!(
        [said(&first), said(&second)],
        [
            json!([{"name": "Acme", "unseen_ask_after_hours": 4}, 2, null]),
            json!([{"name": "Acme"}, 3, null]),
        ]
    );
    assert_ne!(&first.etag, &before.settings.etag);
    assert_ne!(&second.etag, &first.etag);
    assert_eq!([before.number, after_first.number, after.number], [1, 2, 3]);
    let lines: Vec<Value> = after
        .lines
        .iter()
        .map(|entry| {
            let line = serde_json::to_value(entry).unwrap();
            json!([
                line["card"],
                line["actor"],
                line["via"],
                line["kind"],
                line["policy"],
                line["payload"]
            ])
        })
        .collect();
    let line = |policy: u32, number: u32, spec: Value| {
        let changed = json!([{"collection": "settings", "id": "settings", "written": spec}]);
        let payload = json!({"number": number, "changed": changed});
        json!([
            null,
            first_owner(),
            "page",
            "policy.changed",
            policy,
            payload
        ])
    };
    assert_eq!(
        lines,
        [
            line(1, 2, json!({"name": "Acme", "unseen_ask_after_hours": 4})),
            line(2, 3, json!({"name": "Acme"})),
        ]
    );
    assert_eq!(drifted, []);
}

/// An automation writes the settings, by the one grant that it holds by being one, and the line says that it was an automation that wrote.
///
/// Scenario: an automation, whom the policy does not list and to whom no grant is kept, writes a name at the etag that was read.
///
/// Expected behavior:
/// - it is answered with the settings as a read gives them after it, so named, at generation 2;
/// - the log holds one line, `policy.changed`, by the automation's own actor, through `automation`.
#[tokio::test]
async fn an_automation_writes_the_settings_and_its_line_says_so() {
    let empty = holding().await;
    let before = held(&empty).await;
    let actor = ActorId::numbered(0xa001);
    let sent = SentWrite {
        body: &json!({"spec": {"name": "Acme"}}),
        expect: &Expect::At(before.settings.etag),
        writer: None,
        hands_to: None,
        then: Then::Keep,
    };

    let automation = Caller::Automation { actor };
    let written = write_as(&empty.store(), &judging(&["main"]), &automation, &sent).await;
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(written.as_ref(), Ok(&after.settings));
    let settings = serde_json::to_value(&after.settings).unwrap();
    assert_eq!(
        [&settings["spec"], &settings["generation"]],
        [&json!({"name": "Acme"}), &json!(2)]
    );
    assert_eq!(after.lines.len(), 1);
    let line = serde_json::to_value(&after.lines[0]).unwrap();
    assert_eq!(
        [&line["kind"], &line["actor"], &line["via"]],
        [
            &json!("policy.changed"),
            &json!(actor),
            &json!("automation")
        ]
    );
}

/// The first write by a manager makes it the settings' manager, and that manager may hand them to another; each is a change of the policy that its line tells, though the spec stays, and raises no generation.
///
/// Scenario: the Terraform workspace `infra` writes the settings with the empty spec that they have, and then writes them again and hands them to the applier of the folder `policy`.
///
/// Expected behavior:
/// - the settings are managed by the workspace, and then by the applier, at generation 1 both times, each time under another etag;
/// - the policy is at 3, and each line gives the workspace as the manager that wrote, and as `managed_by` who manages the settings from then.
#[tokio::test]
async fn a_managers_first_write_manages_the_settings_and_it_may_hand_them_on() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await.settings;
    let infra = workspace();
    let applier: ManagedBy =
        serde_json::from_value(json!({"manager": "files", "id": "policy"})).unwrap();

    let taken = written(
        &store,
        json!({"spec": {}}),
        &before.etag,
        Some(&infra),
        Then::Keep,
    )
    .await
    .unwrap();
    let handing = SentWrite {
        body: &json!({"spec": {}}),
        expect: &Expect::At(taken.etag.clone()),
        writer: Some(&infra),
        hands_to: Some(&applier),
        then: Then::Keep,
    };
    let handed = write_as(&store, &judging(&["main"]), &owner(), &handing).await;
    let handed = handed.unwrap();
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    let managed = |object: &Object<SettingsSpec>| {
        let object = serde_json::to_value(object).unwrap();
        json!([object["managed_by"], object["generation"]])
    };
    assert_eq!(
        [managed(&taken), managed(&handed)],
        [json!([infra, 1]), json!([applier, 1])]
    );
    assert_ne!(&taken.etag, &before.etag);
    assert_ne!(&handed.etag, &taken.etag);
    assert_eq!(after.settings, handed);
    assert_eq!(after.number, 3);
    let told: Vec<_> = after
        .lines
        .iter()
        .map(change)
        .map(|change| (change.manager, change.changed[0].managed_by.clone()))
        .collect();
    assert_eq!(
        told,
        [
            (Some(infra.clone()), Some(infra.clone())),
            (Some(infra), Some(applier)),
        ]
    );
}

/// A write that is asked about answers what it would make, and a write that changes nothing answers the settings as they are; neither keeps anything.
///
/// Scenario: a write of a name is sent to keep nothing, then to be kept; then the settings, as that answered them, are sent back whole to be kept.
///
/// Expected behavior:
/// - after the first, the store holds what it held, and the second is answered the same object as the first was;
/// - the third is answered the settings as they are, and the policy stays at 2 with one line.
#[tokio::test]
async fn a_write_that_is_asked_about_or_changes_nothing_keeps_nothing() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;
    let body = json!({"spec": {"name": "Acme"}});

    let etag = &before.settings.etag;
    let asked = written(&store, body.clone(), etag, None, Then::KeepNothing).await;
    let after_asked = held(&empty).await;
    let kept = written(&store, body, etag, None, Then::Keep).await.unwrap();
    let after_kept = held(&empty).await;
    let same = serde_json::to_value(&kept).unwrap();
    let again = written(&store, same, &kept.etag, None, Then::Keep).await;
    let after_again = held(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(after_asked, before);
    assert_eq!(asked.as_ref(), Ok(&kept));
    assert_eq!(again.as_ref(), Ok(&kept));
    assert_eq!((after_kept.number, after_kept.lines.len()), (2, 1));
    assert_eq!(after_again, after_kept);
}

/// Two writes to two objects at once each make a number of the policy, and neither is refused.
///
/// Scenario: a unit holds the policy's lock and writes the board `core`, as the policy's 2; the settings are written meanwhile, at the etag that was read before, by a caller read under the policy 1; and the unit finishes once that write waits for it.
///
/// Expected behavior:
/// - the write of the settings is kept, as the policy's 3, which holds the board's change too;
/// - its line says that the policy 2 judged it.
#[tokio::test]
async fn two_writes_to_two_objects_at_once_each_make_a_number() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;
    let unit = store.lock_policy(store.begin().await.unwrap()).await;
    let (unit, policy) = store.policy(unit.unwrap()).await.unwrap();
    let mut files = policy.unwrap().files;
    let boards = files.get_mut("board.toml").unwrap();
    boards.push_str("\n# The board's change.\n");
    let boards = boards.clone();
    let (unit, _) = store.keep_policy(unit, &files).await.unwrap();
    let core: Id = serde_json::from_value(json!("core")).unwrap();
    let object = KeptObject {
        generation: Generation::FIRST.next().unwrap(),
        manager: None,
    };
    let holding = store.keep_object(unit, "boards", &core, &object).await;
    let holding = holding.unwrap();

    let body = json!({"spec": {"name": "Acme"}});
    let (written, finished) = tokio::join!(
        written(&store, body, &before.settings.etag, None, Then::Keep),
        async {
            empty.waiter().await.unwrap();
            store.finish(holding).await
        }
    );
    let after = held(&empty).await;
    let unit = store.begin().await.unwrap();
    let (unit, policy) = store.policy(unit).await.unwrap();
    drop(unit);
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(written, Ok(after.settings));
    assert_eq!(after.number, 3);
    assert_eq!(policy.unwrap().files["board.toml"], boards);
    assert_eq!(after.lines.len(), 1);
    assert_eq!(after.lines[0].policy.get().get(), 2);
}

/// Of two writes to the settings at once, at one etag, one is kept and the other is refused `stale`.
///
/// Scenario: a unit holds the policy's lock while two writes of the settings are sent at the etag that both read, each with another name, and lets it go once one waits.
///
/// Expected behavior:
/// - one is answered with its settings, which are those kept, and the other is refused `stale`;
/// - the policy is at 2, with one line.
#[tokio::test]
async fn of_two_writes_to_the_settings_at_once_one_is_stale() {
    let empty = holding().await;
    let store = empty.store();
    let before = held(&empty).await;
    let etag = &before.settings.etag;
    let unit = store.lock_policy(store.begin().await.unwrap()).await;
    let unit = unit.unwrap();
    let named = |name: &str| json!({"spec": {"name": name}});

    let (one, other, waited) = tokio::join!(
        written(&store, named("One"), etag, None, Then::Keep),
        written(&store, named("Other"), etag, None, Then::Keep),
        async {
            let waited = empty.waiter().await;
            drop(unit);
            waited
        }
    );
    let after = held(&empty).await;
    empty.remove().await.unwrap();

    waited.unwrap();
    let (kept, refused): (Vec<_>, Vec<_>) = [one, other].into_iter().partition(Result::is_ok);
    assert_eq!(kept, [Ok(after.settings)]);
    let codes: Vec<_> = refused
        .into_iter()
        .map(|refused| refused.unwrap_err().code())
        .collect();
    assert_eq!(codes, [Open::Known(Code::Stale)]);
    assert_eq!((after.number, after.lines.len()), (2, 1));
    assert!(matches!(after.lines[0].event, Event::PolicyChanged(_)));
}
