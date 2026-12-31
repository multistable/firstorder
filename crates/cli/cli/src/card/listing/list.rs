// SPDX-License-Identifier: Apache-2.0
//! `card list`: a page of the open cards that the caller reads, narrowed as the line says, with how many of them stand in the columns of each role.

use client::{Client, Read};
use wire::board::{BoardId, CardFilter, CardType, CardsPage, Role, Seq, TagId};
use wire::endpoints::holder;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, ended, misread};
use crate::card::{OWNER, Unsent, id_of, marks, refusing, roles};
use crate::commands::Command;
use crate::words::{AFTER, Choice, Flag, Form, Given, LIMIT, Places, Written, after_of, limit_of};

/// The open cards that the caller reads, a page at a time.
pub(crate) const CARD_LIST: Command = Command {
    words: "card list",
    says: "List the open cards that you may read, the newest first, those after the card that `--after` names where it is given, as many as `--limit` says, and at most 100 where it is left out; and beside them how many stand in the columns of each role, over every page, and since when the oldest does. Each of `--board`, `--role`, `--owner`, `--holder`, `--tag` and `--type` that is given narrows the list further, and the counts too, but for `--role`. The cards of a board that the policy hides are listed and counted only where `--board` names that board.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &[
        "card list",
        "card list --board ABC --role needs_person",
        "card list --type bug --limit 20 --after 120",
    ],
    given: "and at most `--board` with a board's id, `--role` with a role, `--owner` with a person's id, `--holder` with `program`, `no_one` or a person's id, `--tag` with a tag's id, `--type` with a type's name, `--after` with a line's number, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::valued("--board"),
            Flag::one_of("--role", ROLE),
            Flag::written("--owner", OWNER),
            Flag::written("--holder", HOLDER),
            Flag::written("--tag", TAG),
            Flag::valued("--type"),
            AFTER,
            LIMIT,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The roles whose columns a list may be narrowed to: each role of the published language.
const ROLE: Choice = Choice { valid: roles };

/// Who holds a card, read as the endpoint reads it: [`wire::endpoints::holder`].
const HOLDER: Written = Written {
    how: "program, no_one or a person's UUID",
    reads: |word| holder(word).is_some(),
    found: Some("as `card show` of a card that they hold gives it under `holder`"),
};

/// The id of a tag that a card carries, written as every tag's that a line gives, with where to find one.
const TAG: Written = Written {
    found: Some("as `card show` of a card that carries it gives it under `tags`"),
    ..marks::TAG
};

/// What a line asks for: what narrows the list, the card after which the page begins, and how many it lists at the most.
struct Asked {
    /// What narrows it.
    filter: CardFilter,
    /// The card after which it begins; none where it begins at the newest.
    after: Option<Seq>,
    /// How many cards it lists at the most.
    limit: usize,
}

/// Answers `card list` with what its form read of the words after its own: a page of the open cards, whole as the server wrote it, with the counts beside it, and the line that lists the next where more follow; or the refusal whole. A line whose board or whose type is empty is refused before the call.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<CardsPage>> {
    let Asked {
        filter,
        after,
        limit,
    } = match asked(given) {
        Ok(asked) => asked,
        Err(Unsent::Unread(unread)) => return misread(&CARD_LIST, &unread),
        Err(Unsent::Refused(refused)) => {
            return refused.envelope(&CARD_LIST, CARD_LIST.args(given), None);
        }
    };
    let page = Client::new(program.transport).cards(&filter, after, limit);
    ended(&CARD_LIST, given, page, |page| {
        let more = |after| CARD_LIST.again(&given.clone().with(AFTER.name, after));
        page.value.page.after().map(more)
    })
}

/// Returns what `given` asks for.
///
/// # Errors
///
/// Why the form does not take a value, which the program said before the leaf ran; or `usage`, with what to do about it, where the board's id or the type's name is empty.
fn asked(given: &Given<'_>) -> Result<Asked, Unsent> {
    let board = given.value("--board").map(str::parse::<BoardId>);
    let named = given.value("--type").map(str::parse::<CardType>);
    let role = given.value("--role").map(str::parse::<Role>);
    let owner = given.value("--owner");
    let held = given.value("--holder");
    let tag = given.value("--tag").map(str::parse::<TagId>);
    Ok(Asked {
        filter: CardFilter {
            board: board
                .transpose()
                .map_err(refusing("Give `--board` a board's id, or leave it out."))?,
            role: role.transpose().map_err(|_| ROLE.unread("--role"))?,
            owner: owner
                .map(|word| id_of("--owner", word, OWNER))
                .transpose()?,
            holder: held
                .map(|word| holder(word).ok_or_else(|| HOLDER.unread("--holder")))
                .transpose()?,
            tag: tag.transpose().map_err(|_| TAG.unread("--tag"))?,
            r#type: named
                .transpose()
                .map_err(refusing("Give `--type` a type's name, or leave it out."))?,
        },
        after: after_of(given)?,
        limit: limit_of(given)?,
    })
}
