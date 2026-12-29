// SPDX-License-Identifier: Apache-2.0
//! `feed`: a page of the feed, from the log's first line or after one that the line names, with where the next page begins.
//!
//! The endpoint takes no limit, and gives more items than a caller may want to read at once, so the limit is the leaf's own: the client keeps as many items as it says, and the end says after which of them the next page begins.

use client::{Client, Read, Stop};
use wire::board::{CardId, Seq};
use wire::log::{FeedEnd, FeedPage, FeedWhy};
use wire::{Effect, Envelope, Level, NextAction, Open};

use crate::answers::{Answer, Program, misread};
use crate::commands::Command;
use crate::describe::offered;
use crate::permission::limited;
use crate::words::{Flag, Form, Given, Places, Written};

/// The line of the log after which a page begins, as a word of a line, read as the endpoint reads it: [`wire::endpoints::after`].
const AFTER: Written = Written {
    how: "a line's number, from 1",
    reads: |word| wire::endpoints::after(word).is_some(),
    found: Some("as an earlier page's `end` gives it under `after`"),
};

/// How many items a page of the feed holds at the most, as a word of a line, which [`limited`] reads.
const LIMIT: Written = Written {
    how: "a whole number from 1 to 100",
    reads: |word| limited(word, FeedPage::MOST).is_some(),
    found: None,
};

/// A page of the feed.
pub(crate) const FEED: Command = Command {
    words: "feed",
    says: "Read a page of the feed, what happened on the cards and in the organisation as far as you may read it, in the order that it happened: the first items, or those after the line that `--after` names, of every card, or of the one that `--card` names by its id or its key, as many as `--limit` says, and at most 100 where it is left out; and then the page's end, which says why it ended and after which line the next page begins.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["feed", "feed --after 120 --limit 20", "feed --card ABC-1"],
    given: "and at most `--after` with a line's number, `--card` with a card's id or its key, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::written("--after", AFTER),
            Flag::valued("--card"),
            Flag::written("--limit", LIMIT),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// Answers `feed` with what its form read of the words after its own: a page of the feed, each item and its end as the server wrote them, with the line that reads the next page; or the refusal whole, of the read of the card that `--card` names by its key or of the feed's.
fn answer(
    program: &Program<'_>,
    given: &Given<'_>,
) -> Envelope<FeedPage<Read<Seq>, Read<FeedEnd>>> {
    let limit = given
        .value("--limit")
        .map_or(Some(FeedPage::MOST), |word| limited(word, FeedPage::MOST));
    let Some(limit) = limit else {
        return misread(&FEED, &LIMIT.unread("--limit"));
    };
    let after = given.value("--after").map(wire::endpoints::after);
    if after == Some(None) {
        return misread(&FEED, &AFTER.unread("--after"));
    }
    let client = Client::new(program.transport);
    let page = card(&client, given.value("--card"))
        .and_then(|card| client.feed(after.flatten(), card, limit));
    let answered = match page {
        Ok(page) => {
            let next = following(&page.end.value, given).into_iter().collect();
            Envelope::answered(&FEED.line(), page, next)
        }
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = offered(&refusal, Some(FEED.again(given)));
            Envelope::passed(&FEED.line(), refusal, fix, next)
        }
    };
    answered.with_args(FEED.args(given))
}

/// Returns the id of the card that `named`, the value of `--card`, names, where it is given: the id itself, or, for a key, the id of the card that `client` reads by it, since the feed's endpoint takes an id alone.
///
/// # Errors
///
/// As [`Client::card`].
fn card(client: &Client<'_>, named: Option<&str>) -> Result<Option<CardId>, Box<Stop>> {
    let Some(named) = named else {
        return Ok(None);
    };
    if let Ok(id) = named.parse() {
        return Ok(Some(id));
    }
    client.card(named).map(|card| Some(card.value.id))
}

/// Returns the line that reads the page after the one that ended as `end` says, of the card and with the limit that `given` gave: the lines past a limit, or, where the log held no more, those written since. None where the end names no line, or its reason is a newer server's, of which this program does not know what comes next.
fn following(end: &FeedEnd, given: &Given<'_>) -> Option<NextAction> {
    match end.why {
        Open::Known(FeedWhy::Limit | FeedWhy::Closed) => {}
        Open::Unknown(_) => return None,
    }
    let after = end.after?.get().to_string();
    Some(FEED.again(&given.clone().with("--after", &after)))
}
