// SPDX-License-Identifier: Apache-2.0
//! The read of the feed: a page's lines, one JSON object each, put together as one page that holds as many items as its caller asks for, or the refusal whole.
//!
//! The client reads of an item its number alone, which is all that it needs to say where a page that it cut goes on, and of the end what the end says. It keeps each as the server wrote it, so an item of a kind, or with a field, that this program does not know is handed on whole.

use serde::Deserialize;
use serde_json::{Map, Value};
use wire::board::{CardId, Seq};
use wire::log::{FeedEnd, FeedPage, FeedWhy};
use wire::{Envelope, Open};

use crate::call::{Call, Response, Stop};
use crate::client::{Client, Read};

impl Client<'_> {
    /// Returns a page of the feed as the caller may read it, `limit` items at the most: the lines after `after`, or from the log's first where it is absent, of `card` alone where it is given.
    ///
    /// Where the server gives more items than `limit` before its end, the page holds the first `limit` of them, and its end is the client's own: for `limit`, after the last item that it holds. Where the server's end comes first, the page has that end, as it came, whatever its reason.
    ///
    /// # Errors
    ///
    /// The server's refusal, whole; or what the transport says of a call that nothing answered, or of an answer that is not the server's: one that is neither a page's lines nor a refusal, and one that breaks off before its end and before `limit` items, which is no page, since nothing would say how much of it is missing.
    pub fn feed(
        &self,
        after: Option<Seq>,
        card: Option<CardId>,
        limit: usize,
    ) -> Result<FeedPage<Read<Seq>, Read<FeedEnd>>, Box<Stop>> {
        let Response {
            status: _,
            body,
            unread,
        } = self.transport.call(&Call::Feed { after, card })?;
        if let Ok(envelope) = serde_json::from_slice::<Envelope<Value>>(&body) {
            let stop = match envelope.into_result() {
                Err((refusal, fix)) => Stop { refusal, fix },
                Ok(_) => unread,
            };
            return Err(Box::new(stop));
        }
        page(&body, limit).ok_or_else(|| Box::new(unread))
    }
}

/// A line of a page, as the client reads it.
enum Line {
    /// An item, read for its number.
    Item(Read<Seq>),
    /// The page's end.
    End(Read<FeedEnd>),
    /// A line of a case that a newer server wrote and this program does not know: neither an item nor the page's end.
    Newer,
}

/// Returns the page that the lines of `body` make, `limit` items at the most; none where they break off, or one does not read, before the page's end and before `limit` items.
fn page(body: &[u8], limit: usize) -> Option<FeedPage<Read<Seq>, Read<FeedEnd>>> {
    let mut items = Vec::new();
    for line in body.split(|byte| *byte == b'\n') {
        match read(line) {
            Some(Line::Item(item)) if items.len() < limit => items.push(item),
            Some(Line::End(end)) => return Some(FeedPage { items, end }),
            Some(Line::Newer) => {}
            Some(Line::Item(_)) | None => break,
        }
    }
    if items.len() < limit {
        return None;
    }
    let value = FeedEnd {
        why: Open::Known(FeedWhy::Limit),
        after: items.last().map(|item| item.value),
    };
    let written = serde_json::to_value(&value).ok()?;
    let end = Read { value, written };
    Some(FeedPage { items, end })
}

/// Returns what `line` holds, one object of one field named for its case; none where it is no such object, or its item gives no number or its end no reason.
fn read(line: &[u8]) -> Option<Line> {
    let fields: Map<String, Value> = serde_json::from_slice(line).ok()?;
    let mut fields = fields.into_iter();
    let (Some((case, written)), None) = (fields.next(), fields.next()) else {
        return None;
    };
    match case.as_str() {
        "item" => {
            let value = Seq::deserialize(written.get("seq")?).ok()?;
            Some(Line::Item(Read { value, written }))
        }
        "end" => {
            let value = FeedEnd::deserialize(&written).ok()?;
            Some(Line::End(Read { value, written }))
        }
        _ => Some(Line::Newer),
    }
}
