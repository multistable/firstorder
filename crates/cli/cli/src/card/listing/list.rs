// SPDX-License-Identifier: Apache-2.0
//! `card list`: a page of the open cards that the caller reads, narrowed as the line says, with how many of them stand in the columns of each role.

use client::{Client, Read, Stop};
use wire::board::{ActorId, BoardId, CardFilter, CardType, CardsPage, Role, Seq, TagId};
use wire::endpoints::holder;
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, Program, misread};
use crate::card::{Unsent, an_id, id_of, refusing, roles};
use crate::commands::Command;
use crate::describe::offered;
use crate::words::{Choice, Flag, Form, Given, LIMIT, Places, Written, limit_of};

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
            Flag::written("--after", AFTER),
            LIMIT,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The roles whose columns a list may be narrowed to: each role of the published language.
const ROLE: Choice = Choice { valid: roles };

/// The id of an owner.
const OWNER: Written =
    an_id::<ActorId>("as `card show` of a card that they own gives it under `owner`");

/// Who holds a card, read as the endpoint reads it: [`wire::endpoints::holder`].
const HOLDER: Written = Written {
    how: "program, no_one or a person's UUID",
    reads: |word| holder(word).is_some(),
    found: Some("as `card show` of a card that they hold gives it under `holder`"),
};

/// The id of a tag that a card carries.
const TAG: Written = Written {
    how: "[a-z]([a-z0-9-]{0,61}[a-z0-9])?",
    reads: |word| word.parse::<TagId>().is_ok(),
    found: Some("as `card show` of a card that carries it gives it under `tags`"),
};

/// The card after which a page begins, by the number of the line that created it, as a word of a line, read as the endpoint reads it: [`wire::endpoints::after`].
const AFTER: Written = Written {
    how: "a line's number, from 1",
    reads: |word| wire::endpoints::after(word).is_some(),
    found: Some("as an earlier page gives it under `after`"),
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
    let args = CARD_LIST.args(given);
    let Asked {
        filter,
        after,
        limit,
    } = match asked(given) {
        Ok(asked) => asked,
        Err(Unsent::Unread(unread)) => return misread(&CARD_LIST, &unread),
        Err(Unsent::Refused(refused)) => return refused.envelope(&CARD_LIST, args, None),
    };
    let answered = match Client::new(program.transport).cards(&filter, after, limit) {
        Ok(page) => {
            let more = |after| CARD_LIST.again(&given.clone().with("--after", after));
            let next = page.value.page.after().map(more);
            Envelope::answered(&CARD_LIST.line(), page, next.into_iter().collect())
        }
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = offered(&refusal, Some(CARD_LIST.again(given)));
            Envelope::passed(&CARD_LIST.line(), refusal, fix, next)
        }
    };
    answered.with_args(args)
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
    let after = given.value("--after");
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
        after: after
            .map(|word| wire::endpoints::after(word).ok_or_else(|| AFTER.unread("--after")))
            .transpose()?,
        limit: limit_of(given)?,
    })
}
