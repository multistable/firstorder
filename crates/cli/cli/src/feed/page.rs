// SPDX-License-Identifier: Apache-2.0
//! `feed`: a page of the feed, from the log's first line or after one that the line names, with where the next page begins.
//!
//! The endpoint takes no limit, and gives more items than a caller may want to read at once, so the limit is the leaf's own: the client keeps as many items as it says, and the end says after which of them the next page begins.

use client::{Client, Read};
use wire::board::Seq;
use wire::log::{FeedEnd, FeedPage, FeedWhy};
use wire::{Effect, Envelope, Level, NextAction, Open};

use crate::answers::{Answer, Program, ended, misread};
use crate::card::by_id;
use crate::commands::Command;
use crate::words::{Flag, Form, Given, LIMIT, Places, Written, limit_of};

/// A page of the feed.
pub(crate) const FEED: Command = Command {
    words: "feed",
    says: "Read a page of the feed, what happened on the cards and in the organisation as far as you may read it, in the order that it happened: the first items, or those after the line that `--after` names, of every card, or of the one that `--card` names by its id or its key, as many as `--limit` says, and at most 100 where it is left out; and then the page's end, which says why it ended and after which line the next page begins.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Two,
    examples: &["feed", "feed --after 120 --limit 20", "feed --card ABC-1"],
    given: "and at most `--after` with a line's number, `--card` with a card's id or its key, and `--limit` with a whole number from 1 to 100",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::written("--after", AFTER),
            Flag::valued("--card"),
            LIMIT,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// The line of the log after which a page begins, as a word of a line, read as the endpoint reads it: [`wire::endpoints::after`].
const AFTER: Written = Written {
    how: "a line's number, from 1",
    reads: |word| wire::endpoints::after(word).is_some(),
    found: Some("as an earlier page's `end` gives it under `after`"),
};

/// Answers `feed` with what its form read of the words after its own: a page of the feed, each item and its end as the server wrote them, with the line that reads the next page; or the refusal whole, of the read of the card that `--card` names by its key or of the feed's.
fn answer(
    program: &Program<'_>,
    given: &Given<'_>,
) -> Envelope<FeedPage<Read<Seq>, Read<FeedEnd>>> {
    let limit = match limit_of(given) {
        Ok(limit) => limit,
        Err(unread) => return misread(&FEED, &unread),
    };
    let after = given.value("--after").map(wire::endpoints::after);
    if after == Some(None) {
        return misread(&FEED, &AFTER.unread("--after"));
    }
    let client = Client::new(program.transport);
    let page = by_id(&client, given.value("--card"))
        .and_then(|card| client.feed(after.flatten(), card, limit));
    ended(&FEED, given, page, |page| following(&page.end.value, given))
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
