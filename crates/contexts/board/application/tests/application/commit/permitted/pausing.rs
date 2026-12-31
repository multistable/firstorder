// SPDX-License-Identifier: Apache-2.0
//! Who pauses a card and resumes it, as the check and then the board say it and the store keeps it: whoever's role holds `card.pause`, by a page or by an agent on their laptop, which resumes what its own person paused alone; and no turn and no automation.

use board_domain::Setter;
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Role};
use wire::board::ActorId;

use super::{Door, command, on_page, reporter, turn, written};
use crate::given::{caller, card, head, kept, paused_tag, person, untaken};

/// An engineer pauses a card and resumes it, by a page or by their laptop, and their laptop is refused the resume of what another engineer paused, who resumes it at their page; whoever's role holds no `card.pause` does neither, by a page or a laptop, nor does a turn, nor an automation, though the policy names it among those who set the tag; and what is refused writes nothing.
///
/// Scenario: an engineer creates the card 1, under a policy whose `paused` holds turns and is set by an automation. A reporter, their laptop, a build's turn on the card and that automation each pause it; the engineer's laptop pauses it, with a reason, and again under another key; the first four each resume it; and the laptop resumes it, and again under another key. Then another engineer pauses it at their page, the first one's laptop resumes it, and then the first one, at a page of their own.
///
/// Expected behavior:
/// - the reporter, their laptop, the turn and the automation are refused `not_permitted`, each time;
/// - the laptop's first pause and first resume commit; its second pause is refused `already_paused`, and its second resume `not_paused`;
/// - the other engineer's pause commits; the laptop's resume of it is refused `person_only`, by the board's sentence that it is somebody else's; and its person's own resume commits;
/// - the log holds four lines more than before the first pause.
#[tokio::test]
async fn an_engineers_laptop_resumes_what_its_engineer_paused_and_nothing_else() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    let automation = ActorId::numbered(0xf002);
    let (tag, mut declared) = paused_tag();
    declared.setters = vec![Setter::Actor(automation)];
    door.judging.tags = [(tag, declared)].into();
    let grace = on_page(0xe015, Role::Engineer);
    door.judging.listed.insert(*grace.actor(), Role::Engineer);
    door.each(&caller(), "created", &[untaken(1)]).await;
    let laptop = |actor, role| Caller::Laptop { actor, role };
    let engineers = laptop(person(), Role::Engineer);
    let others = [
        reporter(),
        laptop(*reporter().actor(), Role::Reporter),
        Caller::Turn(turn(Kind::Build, 1)),
        Caller::Automation { actor: automation },
    ];
    let before = head(&door.store).await.unwrap().get().get();

    let (pause, resume) = (
        command("pause", &json!({ "reason": "The brief is wrong." })),
        command("resume", &json!({})),
    );
    let (mut refused, mut met) = (Vec::new(), Vec::new());
    for (act, sent) in [("pause", &pause), ("resume", &resume)] {
        for (at, other) in others.iter().enumerate() {
            let once = std::slice::from_ref(sent);
            refused.extend(door.each(other, &format!("{act}-{at}"), once).await);
        }
        let twice = [sent.clone(), sent.clone()];
        met.extend(door.each(&engineers, act, &twice).await);
    }
    let by_grace = door.each(&grace, "graces", &[pause]).await;
    let left = door
        .commits(&engineers, card(1), &resume, "graces-by-laptop", None)
        .await;
    let left = written(left);
    let own = door.each(&caller(), "own", &[resume]).await;
    let after = head(&door.store).await.unwrap().get().get();
    empty.remove().await.unwrap();

    assert_eq!(refused, [Some(Code::NotPermitted); 8]);
    assert_eq!(
        met,
        [None, Some(Code::AlreadyPaused), None, Some(Code::NotPaused)]
    );
    assert_eq!((by_grace, own), (vec![None], vec![None]));
    assert_eq!(
        (&left["code"], &left["message"]),
        (
            &json!("person_only"),
            &json!(
                "The pause is somebody else's, and an agent lets a card's work go on only where its own person stopped it."
            )
        )
    );
    assert_eq!(after, before + 4);
}
