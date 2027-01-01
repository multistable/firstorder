// SPDX-License-Identifier: Apache-2.0
//! Access's check, as `commit` asks it inside a command's unit: what it refuses writes nothing, on grants read in that unit; where it stands among the refusals of a command; and what its own refusal says. In `hidden`, a card and a board that are hidden from the caller are as ones that are not there; in `closed`, so are a board that the policy closes and its cards, to whoever holds nothing on it; in `placed`, a create that names no board, or a card that its caller may not read, and whoever a card may name; in `relations`, the check is told who a person is to the card, and an ask of a sort that the program does not know is answered by nobody; in `pausing`, a card is paused and resumed by an engineer and by their laptop, which resumes what its own person paused alone; and in `turns`, a turn is told first what its guard refuses.

#[cfg(test)]
mod closed;
#[cfg(test)]
mod hidden;
#[cfg(test)]
mod pausing;
#[cfg(test)]
mod placed;
#[cfg(test)]
mod relations;
#[cfg(test)]
mod turns;

use std::num::NonZeroU32;

use firstorder_board_application::{
    Addressed, Judging, Sender, Sent, Store, card_addressed, commit,
};
use serde_json::{Value, json};
use wire::access::{At, Caller, Connector, Kind, Role, Surface, Turn};
use wire::board::{ActorId, AskId, CardId, Command, CommandKey, Committed};
use wire::{Code, Refusal};

use super::code;
use crate::given::{
    Granted, ORGANISATION, caller, card, comment, create, head, judging, kept, key, person, sent,
    untaken,
};

/// Returns a person on the page, numbered `n`, with the role `role`.
fn on_page(n: u128, role: Role) -> Caller {
    Caller::Person {
        actor: ActorId::numbered(n),
        role,
        surface: Surface::Page,
    }
}

/// Returns the reporter whom [`listing`] lists.
fn reporter() -> Caller {
    on_page(0xe013, Role::Reporter)
}

/// Returns a person whom no policy lists.
fn guest() -> Caller {
    on_page(0xe014, Role::Guest)
}

/// Returns the live turn of `kind` on the card numbered `n`.
fn turn(kind: Kind, n: u8) -> Turn {
    Turn {
        actor: ActorId::numbered(0xd001),
        kind,
        card: card(n),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    }
}

/// Returns the tests' policy of the boards `boards`, which lists [`reporter`] too.
fn listing(boards: &[&str]) -> Judging {
    let mut judging = judging(boards);
    let actor = *reporter().actor();
    judging.listed.insert(actor, Role::Reporter);
    judging.roles.insert(actor, Role::Reporter);
    judging
}

/// Returns the command `name` with the arguments `args`.
fn command(name: &str, args: &Value) -> Command {
    serde_json::from_value(json!({ "command": name, "args": args })).unwrap()
}

/// Returns an edit of a card's title, which a reporter and a guest may not send.
fn edit() -> Command {
    command("edit", &json!({ "title": "The export drops a line" }))
}

/// Returns an ask numbered `n`, of the sort `kind`, put to `to`.
fn ask(n: u128, kind: &str, to: &str) -> Command {
    command(
        "ask",
        &json!({
            "ask": AskId::numbered(n),
            "kind": kind,
            "to": to,
            "question": "Does the export keep the header?",
            "options": [{ "key": "yes", "text": "Keep it" }],
            "need": "product_decision",
        }),
    )
}

/// Returns an answer to the ask numbered `n`.
fn answer(n: u128) -> Command {
    command(
        "answer",
        &json!({ "ask": AskId::numbered(n), "option": "yes" }),
    )
}

/// What the tests send commands by: the board's store, access's stand-in and the policy.
struct Door<S> {
    /// The board's store.
    store: S,
    /// Access's stand-in.
    access: Granted,
    /// The policy that judges the commands.
    judging: Judging,
}

impl<S: Store> Door<S> {
    /// Returns a door on `store`, where nobody holds a grant, under the policy of [`listing`] that states `boards`.
    fn on(store: S, boards: &[&str]) -> Self {
        Self {
            store,
            access: Granted::default(),
            judging: listing(boards),
        }
    }

    /// Commits `command` to `card` under the key `text`, by `caller`, expecting the revision `expect` where it is given.
    async fn commits(
        &self,
        caller: &Caller,
        card: CardId,
        command: &Command,
        text: &str,
        expect: Option<NonZeroU32>,
    ) -> Result<Committed, Box<Refusal>> {
        let card = Addressed::Id(card);
        self.sends(caller, &card, command, text, expect).await
    }

    /// Commits `command` to the card that `named` names, by its id or its key, under the key `text`, by `caller`, as a door does that a caller names a card to.
    async fn named(
        &self,
        caller: &Caller,
        named: &str,
        command: &Command,
        text: &str,
    ) -> Result<Committed, Box<Refusal>> {
        let sender = Sender {
            organisation: &ORGANISATION.parse().unwrap(),
            caller,
        };
        let card = card_addressed(&self.store, &self.access, &self.judging, &sender, named).await?;
        self.sends(caller, &card, command, text, None).await
    }

    /// Commits `command` to the card `card`, as its caller names it, as [`Door::commits`] says.
    async fn sends(
        &self,
        caller: &Caller,
        card: &Addressed,
        command: &Command,
        text: &str,
        expect: Option<NonZeroU32>,
    ) -> Result<Committed, Box<Refusal>> {
        let (organisation, key): (_, CommandKey) = (ORGANISATION.parse().unwrap(), key(text));
        let sender = Sender {
            organisation: &organisation,
            caller,
        };
        let sent = Sent {
            card,
            command,
            key: &key,
            expect,
        };
        commit(&self.store, &self.access, &self.judging, &sender, &sent).await
    }

    /// Commits each of `commands` to the card numbered 1, each under a key of its own that `text` begins, by `caller`, and returns what each is refused, or nothing where it commits.
    async fn each(&self, caller: &Caller, text: &str, commands: &[Command]) -> Vec<Option<Code>> {
        let mut met = Vec::new();
        for (at, command) in commands.iter().enumerate() {
            let key = format!("{text}-{at}");
            let answer = self.commits(caller, card(1), command, &key, None).await;
            met.push(code(&answer));
        }
        met
    }
}

/// Returns a refusal as it is written.
fn written(answer: Result<Committed, Box<Refusal>>) -> Value {
    json!(answer.unwrap_err())
}

/// A command that the check refuses writes no line, and its key answers the same refusal again.
///
/// Scenario: an engineer creates the card 1, and a reporter comments on it, which a reporter may; then the reporter edits it under the key `edit`, twice, and a guest, who did not report the card, comments on it, which the board's own table lets anyone do.
///
/// Expected behavior:
/// - the reporter's comment commits;
/// - the edit is refused `not_permitted`, and the same again; the guest's comment `no_card`;
/// - the log's head does not move after the reporter's comment.
#[tokio::test]
async fn a_command_that_the_check_refuses_writes_no_line() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let said = door.each(&reporter(), "said", &[comment(1, "Seen.")]).await;
    let before = head(&door.store).await;

    let edits = [
        door.commits(&reporter(), card(1), &edit(), "edit", None)
            .await,
        door.commits(&reporter(), card(1), &edit(), "edit", None)
            .await,
    ];
    let guests = door.each(&guest(), "guest", &[comment(2, "Me too.")]).await;
    let after = head(&door.store).await;
    empty.remove().await.unwrap();

    assert_eq!(said, [None]);
    assert_eq!(code(&edits[0]), Some(Code::NotPermitted));
    assert_eq!(edits[0], edits[1]);
    assert_eq!(guests, [Some(Code::NoCard)]);
    assert_eq!(after, before);
}

/// A command that the check refuses an extension or a connector is not committed, though the board's own table lets either send it.
///
/// Scenario: an engineer creates the card 1; an extension, to whom no grant is given, and a connector for a guest, who did not report the card, each comment on it, which the board's own table lets every caller do.
///
/// Expected behavior:
/// - each is refused `no_card`, since the card is hidden from both;
/// - the log's head does not move.
#[tokio::test]
async fn a_command_that_the_check_refuses_an_extension_or_a_connector_is_not_committed() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let before = head(&door.store).await;
    let extension = Caller::Extension {
        actor: ActorId::numbered(0xf001),
    };
    let connector = Caller::Connector {
        connector: Connector::Slack,
        actor: *guest().actor(),
        role: Role::Guest,
    };

    let extensions = door
        .each(&extension, "extension", &[comment(1, "Seen.")])
        .await;
    let connectors = door
        .each(&connector, "connector", &[comment(2, "Seen.")])
        .await;
    let after = head(&door.store).await;
    empty.remove().await.unwrap();

    assert_eq!(extensions, [Some(Code::NoCard)]);
    assert_eq!(connectors, [Some(Code::NoCard)]);
    assert_eq!(after, before);
}

/// A command that several rules refuse is refused by the first of them: whoever may not see the card is told that there is none, then whoever may not do this that they may not, and only then does the board say anything of the card.
///
/// Scenario: an engineer creates the card 1 on the board `side`; then, under a policy that states `main` alone, whose judgement of that card is the program's own bug, a guest, a reporter and the engineer each edit it expecting the revision 9, which it is not at, and the engineer edits it expecting none.
///
/// Expected behavior:
/// - they are refused, in turn, `no_card`, `not_permitted`, `stale` and `bug`.
#[tokio::test]
async fn a_command_is_refused_as_hidden_then_as_not_permitted_and_then_by_the_board() {
    let empty = kept(&["main", "side"]).await;
    let both = Door::on(empty.store(), &["main", "side"]);
    both.commits(&caller(), card(1), &create(1, Some("side")), "create", None)
        .await
        .unwrap();
    let door = Door::on(empty.store(), &["main"]);
    let ninth = NonZeroU32::new(9);

    let mut met = Vec::new();
    for (key, caller, expect) in [
        ("guest", guest(), ninth),
        ("reporter", reporter(), ninth),
        ("engineer", caller(), ninth),
        ("engineer-again", caller(), None),
    ] {
        met.push(code(
            &door.commits(&caller, card(1), &edit(), key, expect).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Some(Code::NoCard),
            Some(Code::NotPermitted),
            Some(Code::Stale),
            Some(Code::Bug),
        ]
    );
}

/// A grant that was revoked after the policy of a command was read, and even after its unit began, gives the command nothing: the grants are read in the unit, once its card is locked, and the policy's people alone imply one.
///
/// Scenario: Grace holds `admin` at the organisation, and no policy lists her; the policy is read, which holds her as an owner by that grant; she creates the card 1, and edits it; then a unit locks the card and holds it, and her second edit comes to wait for the lock; her grant is revoked, and the first unit is dropped.
///
/// Expected behavior:
/// - the first edit commits;
/// - the second is refused `not_permitted`.
#[tokio::test]
async fn a_grant_revoked_after_the_policy_was_read_gives_its_command_nothing() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    let grace = on_page(0xe015, Role::Owner);
    door.access.give(*grace.actor(), "admin", At::Organisation);
    door.judging.roles.insert(*grace.actor(), Role::Owner);
    door.commits(&grace, card(1), &untaken(1), "create-1", None)
        .await
        .unwrap();
    let second = command("edit", &json!({ "title": "The export is whole" }));
    let granted = door
        .commits(&grace, card(1), &edit(), "granted", None)
        .await;

    let unit = door.store.begin().await.unwrap();
    let (holding, _) = door.store.lock(unit, card(1)).await.unwrap();
    let (revoked, ()) = tokio::join!(
        door.commits(&grace, card(1), &second, "revoked", None),
        async {
            empty.waiter().await.unwrap();
            door.access.revoke(*grace.actor());
            drop(holding);
        }
    );
    empty.remove().await.unwrap();

    assert!(granted.is_ok(), "{granted:?}");
    assert_eq!(code(&revoked), Some(Code::NotPermitted), "{revoked:?}");
}

/// A laptop's session accepts and signs off by no command, though its person may, each as a person's own act.
///
/// Scenario: an engineer creates the card 1, in intake, and puts to everyone on it an ask whether to accept it and one whether to sign it off; their laptop's session accepts the card by `accept`, by a move into waiting to start and by an answer to the first ask, and signs it off by an answer to the second and by the check `signoff`.
///
/// Expected behavior:
/// - each is refused `person_only`, and its details name `card.accept` for the first three and `card.signoff` for the others.
#[tokio::test]
async fn a_laptop_accepts_and_signs_off_by_no_command() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let opened = [
        untaken(1),
        ask(1, "acceptance", "everyone"),
        ask(2, "signoff", "everyone"),
    ];
    let put = door.each(&caller(), "opened", &opened).await;
    let laptop = Caller::Laptop {
        actor: person(),
        role: Role::Engineer,
    };
    let signoff = json!({ "check": "signoff", "subject": "card", "state": "passed" });
    let mut met = Vec::new();
    for (at, command) in [
        command("accept", &json!({ "brief_revision": 1 })),
        command("move", &json!({ "to": "waiting_to_start" })),
        answer(1),
        answer(2),
        command("check", &signoff),
    ]
    .iter()
    .enumerate()
    {
        let key = format!("laptop-{at}");
        let refused = written(door.commits(&laptop, card(1), command, &key, None).await);
        met.push((
            refused["code"].clone(),
            refused["details"]["permission"].clone(),
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(put, [None, None, None]);
    let expected = [
        "card.accept",
        "card.accept",
        "card.accept",
        "card.signoff",
        "card.signoff",
    ]
    .map(|permission| (json!("person_only"), json!(permission)));
    assert_eq!(met, expected);
}

/// A refusal of the check names the permission, the step that refused, what is missing and the roles whose holders can grant it, and none where no grant would allow it.
///
/// Scenario: an engineer creates the card 1; a reporter edits it, and so does a live build's turn on it, whose kind declares no edit.
///
/// Expected behavior:
/// - the reporter is refused `not_permitted` at the step `given`, for want of a grant of `card.edit`, which a maintainer of the board or an admin can give;
/// - the turn is refused `not_permitted` at the step `ceiling`, and is told of nobody to ask.
#[tokio::test]
async fn a_refusal_names_the_permission_the_step_and_who_can_grant_it() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();

    let reporters = door
        .commits(&reporter(), card(1), &edit(), "reporter", None)
        .await;
    let build = Caller::Turn(turn(Kind::Build, 1));
    let turns = door.commits(&build, card(1), &edit(), "turn", None).await;
    empty.remove().await.unwrap();

    let (reporters, turns) = (written(reporters), written(turns));
    assert_eq!(reporters["code"], "not_permitted");
    assert_eq!(
        reporters["message"],
        "This caller may not do this: no grant or relation of theirs gives `card.edit` here."
    );
    assert_eq!(
        reporters["details"],
        json!({
            "step": "given",
            "permission": "card.edit",
            "missing": "grant",
            "ask": ["maintainer", "admin"],
        })
    );
    assert_eq!(turns["code"], "not_permitted");
    assert_eq!(
        turns["details"],
        json!({
            "step": "ceiling",
            "permission": "card.edit",
            "missing": "ceiling",
            "ask": [],
        })
    );
}
