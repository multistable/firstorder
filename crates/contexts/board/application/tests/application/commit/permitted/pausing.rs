// SPDX-License-Identifier: Apache-2.0
//! Who pauses a card and resumes it, as the check says it and the store keeps it: a person whose role holds `card.pause`, by a session of their own, and no agent, whatever its person holds.

use board_domain::Setter;
use firstorder_board_application::Declared;
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Role};
use wire::board::ActorId;
use wire::policy::{Hold, Stops};

use super::{Door, command, reporter, turn, written};
use crate::given::{caller, card, head, kept, person, untaken};

/// Returns what the policy declares of the tag `paused`: a hold of turns, and that the actor `setter` sets it.
fn holding(setter: ActorId) -> Declared {
    Declared {
        group: None,
        setters: vec![Setter::Actor(setter)],
        route: None,
        card_type: None,
        acceptance: None,
        hold: Some(Hold { what: Stops::Turns }),
        runner: None,
        requires: Vec::new(),
    }
}

/// An engineer pauses a card and resumes it by a session of their own, and by nothing else: their laptop's token does neither, nor does whoever's role holds no `card.pause`, nor a turn, nor an automation, though the policy names it among those who set the tag; and what is refused writes nothing.
///
/// Scenario: an engineer creates the card 1, under a policy whose `paused` holds turns and is set by an automation; their laptop, a reporter, a build's turn on the card and that automation each pause it; the engineer pauses it, with a reason, and again under another key; the first four each resume it; and the engineer resumes it, and again under another key.
///
/// Expected behavior:
/// - the laptop is refused `person_only` for the permission `card.pause`, and to resume too; the reporter, the turn and the automation `not_permitted`, each time;
/// - the engineer's first pause and first resume commit; the second pause is refused `already_paused`, and the second resume `not_paused`;
/// - the log holds two lines more than before the first pause.
#[tokio::test]
async fn an_engineer_pauses_and_resumes_a_card_and_no_agent_does() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    let automation = ActorId::numbered(0xf002);
    door.judging.tags = [("paused".parse().unwrap(), holding(automation))].into();
    door.each(&caller(), "created", &[untaken(1)]).await;
    let laptop = Caller::Laptop {
        actor: person(),
        role: Role::Engineer,
    };
    let others = [
        reporter(),
        Caller::Turn(turn(Kind::Build, 1)),
        Caller::Automation { actor: automation },
    ];
    let before = head(&door.store).await.unwrap().get().get();

    let (mut laptops, mut refused, mut engineers) = (Vec::new(), Vec::new(), Vec::new());
    for (act, args) in [
        ("pause", json!({ "reason": "The brief is wrong." })),
        ("resume", json!({})),
    ] {
        let sent = command(act, &args);
        let key = format!("{act}-laptop");
        let answer = written(door.commits(&laptop, card(1), &sent, &key, None).await);
        laptops.push([
            answer["code"].clone(),
            answer["details"]["permission"].clone(),
        ]);
        let twice = [sent.clone(), sent];
        for (at, other) in others.iter().enumerate() {
            let key = format!("{act}-{at}");
            refused.extend(door.each(other, &key, &twice[..1]).await);
        }
        let key = format!("{act}-engineer");
        engineers.extend(door.each(&caller(), &key, &twice).await);
    }
    let after = head(&door.store).await.unwrap().get().get();
    empty.remove().await.unwrap();

    let own = [json!("person_only"), json!("card.pause")];
    assert_eq!(laptops, [own.clone(), own]);
    assert_eq!(refused, [Some(Code::NotPermitted); 6]);
    assert_eq!(
        engineers,
        [None, Some(Code::AlreadyPaused), None, Some(Code::NotPaused)]
    );
    assert_eq!(after, before + 2);
}
