// SPDX-License-Identifier: Apache-2.0
//! What whoever reads a card may do there, as its view tells them: each permission that access says they hold on it, asked as the check would be asked of their command, and each open ask that both the board's own rule and that permission let them answer.

use std::iter::once;

use access_application::{Holding, Resource};
use board_domain::{Asked, Card, answerable, asked, of_a_card};
use wire::access::Permission;
use wire::board::{ActorId, Answer, AskId, Command, MayView};

use crate::act::permitted::{addressee, as_asked, signs_off};
use crate::commit::Sender;
use crate::judging::Judging;

/// Returns what `sender`, who reads `card` and holds `holding`, may do on it under `judging`. It asks nothing of the store, and logs nothing of what they may not.
pub(super) fn of_card(
    card: &Card,
    judging: &Judging,
    sender: &Sender<'_>,
    holding: &Holding,
) -> MayView {
    let (caller, actor) = (sender.caller, *sender.caller.actor());
    let on = |put_to: Option<ActorId>| Resource {
        organisation: sender.organisation.clone(),
        target: as_asked(card, judging, put_to),
    };
    let (put_to_nobody, signed) = (on(None), on(signs_off(card, actor)));
    // Of the commands but an answer, the check `signoff` alone answers what was put to somebody.
    let holds = |permission: &Permission| {
        let signs = *permission == Permission::CardSignoff;
        let on = if signs { &signed } else { &put_to_nobody };
        holding.holds(*permission, on)
    };
    let answers = |ask: &AskId| {
        let answer = Command::Answer(Answer {
            ask: *ask,
            option: None,
            words: None,
        });
        match asked(&answer, Some(card), caller, &judging.tags) {
            Asked::Permissions { first, also } => {
                let on = on(addressee(card, &answer, actor));
                once(first)
                    .chain(also)
                    .all(|permission| holding.holds(permission, &on))
            }
            Asked::Connector | Asked::Unknown => false,
        }
    };
    let asks = card.asks.keys().copied();
    MayView {
        // The id of each default role reads as a role's, so that none is left out here.
        role: holding
            .role(&put_to_nobody)
            .and_then(|role| role.id().parse().ok()),
        holds: of_a_card()
            .into_iter()
            .filter(holds)
            .map(Into::into)
            .collect(),
        answers: asks
            .filter(|ask| answerable(card, *ask, caller) && answers(ask))
            .collect(),
    }
}
