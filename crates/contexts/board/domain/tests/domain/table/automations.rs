// SPDX-License-Identifier: Apache-2.0
//! What the command table gives an automation: nothing.

use firstorder_board_domain::decide;
use wire::Code;
use wire::access::Caller;
use wire::board::Command;

use super::{TABLE, card_for, command_for, given_for};
use crate::fixtures::{ada, code_of, id, now};

/// The command table gives an automation no command, not even one that it gives to every other caller, nor one that hangs on who wrote a comment or put an ask.
///
/// Scenario: each command of the table, which is every command that there is, is sent to the card that its row is sent to, by an automation with an actor of its own, and by one whose actor wrote the card's comment and put its ask.
///
/// Expected behavior:
/// - the table's commands are the published ones, each once and in their order, so that a command that is added later is sent here too;
/// - each is refused `not_yours` to both.
#[test]
fn the_tables_refuse_an_automation_every_command() {
    let names: Vec<String> = TABLE
        .iter()
        .map(|(name, _)| name.replace('_', "-"))
        .collect();
    assert_eq!(names, Command::NAMES);

    for (name, _) in TABLE {
        let (command, card, given) = (command_for(name), card_for(name), given_for(name));
        for actor in [id(80), ada()] {
            let automation = Caller::Automation { actor };
            let refused = decide(card.as_ref(), &command, &automation, &given, now()).unwrap_err();
            assert_eq!(code_of(&refused), Code::NotYours, "{name} {actor:?}");
        }
    }
}
