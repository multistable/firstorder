// SPDX-License-Identifier: Apache-2.0
//! Which of its board's channels a new card comes through, and who owns the card, as the channel's rule says, or as the own card of the turn that creates it does.

use wire::Code;
use wire::board::{ActorId, ChannelId, Create};

use super::who::{Refused, refuse};
use crate::given::{Channel, Given, OwnedBy};

/// Returns the channel that `command` comes through: the one that it names, or `direct` where it names none; refused `bad_ref` where the board has no such channel.
pub(super) fn through<'given>(
    command: &Create,
    given: &'given Given,
) -> Result<&'given Channel, Refused> {
    let named = command.channel.clone().unwrap_or_else(ChannelId::direct);
    given
        .channels
        .iter()
        .find(|channel| channel.id == named)
        .ok_or_else(|| {
            let has: Vec<String> = given
                .channels
                .iter()
                .map(|channel| format!("`{}`", channel.id))
                .collect();
            refuse(
                Code::BadRef,
                &format!(
                    "The board `{}` has no channel `{named}`: name one that it has, of {}, or name none, and the card comes through `direct`.",
                    given.board.id,
                    has.join(", ")
                ),
            )
        })
}

/// Returns who owns a new card that `reporter` asked for and that comes through `channel`: where a turn creates it, the owner of the turn's own card, whatever the channel; and else the reporter, where the channel's rule gives them the card and they may own one on the board, and else the channel's owner; refused `bug` where the channel has none.
pub(super) fn owner_of(
    channel: &Channel,
    reporter: ActorId,
    given: &Given,
) -> Result<ActorId, Refused> {
    if let Some(own) = given.turns_card {
        return Ok(own.owner);
    }
    let to_reporter = match channel.owned_by {
        OwnedBy::Reporter => given.may_own.contains(&reporter),
        OwnedBy::Channel => false,
    };
    if to_reporter {
        return Ok(reporter);
    }
    channel.owner.ok_or_else(|| {
        refuse(
            Code::Bug,
            &format!(
                "No one can own the card: its reporter does not, and the channel `{}` of the board `{}` has no owner. It has one once a person whom the policy lists with the role `owner` has an actor, or a member holds `admin` at the organisation: create the card again then.",
                channel.id, given.board.id
            ),
        )
    })
}
