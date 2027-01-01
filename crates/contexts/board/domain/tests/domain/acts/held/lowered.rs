// SPDX-License-Identifier: Apache-2.0
//! What becomes of a turn's words once the policy lets its kind read less than it did: a card on which a turn began while its kind might read private data keeps the words of every later one of that kind held.

use firstorder_board_domain::{Attempt, Card, Given, TurnsCard};
use serde_json::json;
use wire::access::{Classification, Kind};
use wire::flow::TurnStarted;
use wire::log::Event;
use wire::{Open, Sample as _};

use super::commands::{facts, named, rows, told, worked};
use super::{comment, folded, investigation, met, team};
use crate::fixtures::{INTERNAL_ALONE, turn};

/// Returns the card of the table of commands, worked on, once an investigation began on it under `class`, and after it one under internal data.
fn begun(class: Option<Open<Classification>>) -> Card {
    let internal = Some(Classification::Internal.into());
    let starts = [class, internal].map(|may_read| {
        Event::TurnStarted(TurnStarted {
            kind: Kind::Investigate.into(),
            may_read,
            ..TurnStarted::samples().swap_remove(0)
        })
    });
    folded(worked(), &starts)
}

/// A policy that is lowered opens no word of a card whose turns began under the higher: an investigation may still repeat what an earlier one read there, so its words are held on that card; on a card whose investigations all began under the lower they are not, and a build's are held on neither.
///
/// Scenario: the policy in force lets an investigation read internal data alone. An investigation sends each command that it may, in each way that it may hold words, on a card on which two began, the last under internal data: and the first under restricted data; under confidential data; by a line of an older release, which says nothing of it; by one of a newer release, whose classification this one does not know; and under internal data. It creates a card from each too, and a build comments on each.
///
/// Expected behavior:
/// - on each of the first four, each command of the investigation writes what its row says where its kind may read private data;
/// - on the last, what its row says where its kind reads internal data alone;
/// - the build's comment is written as it was sent, on each.
#[test]
fn a_policy_that_is_lowered_opens_no_word_of_a_card_whose_turns_began_under_the_higher() {
    let known = |class: Classification| Some(Open::Known(class));
    let build = turn(Kind::Build, Attempt::Live);

    for (class, column) in [
        (known(Classification::Restricted), 1),
        (known(Classification::Confidential), 1),
        (None, 1),
        (Some(Open::Unknown(json!("secret"))), 1),
        (known(Classification::Internal), 0),
    ] {
        let card = begun(class.clone());
        for (command, open, held) in rows() {
            let creates = named(&command) == "create";
            let given = Given {
                turns_card: creates.then_some(TurnsCard {
                    reporter: card.reporter,
                    owner: card.owner,
                    began_under: card.began_under,
                }),
                ..facts(&command, INTERNAL_ALONE)
            };

            let on = (!creates).then_some(&card);

            let met = met(on, &command, &investigation(), &given);

            let row = [open, held][column];
            assert_eq!(told(met), row, "{class:?}: {command:?}");
        }
        let builds = met(
            Some(&card),
            &comment(63, None, None),
            &build,
            &team(INTERNAL_ALONE),
        );
        assert_eq!(told(builds), "comment.added", "{class:?}");
    }
}
