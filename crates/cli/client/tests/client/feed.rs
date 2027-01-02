// SPDX-License-Identifier: Apache-2.0
//! The read of the feed: how many items a page holds and what its end says, what is kept of a newer server's lines, and an answer that is no whole page.

use firstorder_client::testing::{Answering, response};
use firstorder_client::{Client, Stop};
use serde_json::{Value, json};
use wire::board::{ActorId, CardId, CardView, Seq};
use wire::{Code, Envelope, Refusal, Sample};

/// Returns the line of the feed that holds the item of the number `seq`.
fn item(seq: u64) -> Value {
    json!({"item": {"seq": seq, "kind": "card.moved"}})
}

/// Returns the body whose lines are `lines`, each ended as the endpoint ends it.
fn body(lines: &[Value]) -> Vec<u8> {
    let lines: Vec<String> = lines.iter().map(|line| format!("{line}\n")).collect();
    lines.concat().into_bytes()
}

/// Returns the page of at most `limit` items that the client makes of `body`, as it is written, or its refusal.
fn read(body: Vec<u8>, limit: usize) -> Result<Value, Stop> {
    let server = Answering::new(vec![Ok(response(body))]);
    let page = Client::new(&server).feed(None, None, limit);
    page.map(|page| serde_json::to_value(page).unwrap())
        .map_err(|stop| *stop)
}

/// A page holds as many items as its caller asks for, and says where the next goes on: after its last item where the client cut it, and as the server says where the server's end came first.
///
/// Scenario: the server gives the items 3, 5 and 9 and then an end for `closed` after 12; the feed is read with a limit of 1, 2, 3 and 4.
///
/// Expected behavior:
/// - with 1 and with 2 the page holds that many, and ends for `limit` after its last, 3 and 5;
/// - with 3, as many as the server gave, and with 4, it holds all three, and ends as the server's page does.
#[test]
fn a_page_holds_its_limit_and_goes_on_after_its_last_item() {
    let closed = json!({"why": "closed", "after": 12});
    let lines = [item(3), item(5), item(9), json!({"end": closed})];
    let expected = [
        (1, json!({"why": "limit", "after": 3})),
        (2, json!({"why": "limit", "after": 5})),
        (3, closed.clone()),
        (4, closed),
    ];

    for (limit, end) in expected {
        let page = read(body(&lines), limit).unwrap();

        let items: Vec<&Value> = lines[..limit.min(3)]
            .iter()
            .map(|line| &line["item"])
            .collect();
        assert_eq!(page, json!({"items": items, "end": end}), "{limit}");
    }
}

/// A page that the client cut names whoever acted in an item that it holds, where the server's end names them, and nobody of an item past the cut.
///
/// Scenario: the server gives three items, in which Ada, somebody without a name and Grace acted, and an end that names Ada and Grace; the feed is read with a limit of 2 and of 3, and with a limit of 2 once more from a server whose answer breaks off before its end.
///
/// Expected behavior:
/// - with 2, the page's end names Ada alone; with 3, it is the server's own;
/// - where no end comes, it names nobody.
#[test]
fn a_page_that_was_cut_names_whoever_acted_in_what_it_holds() {
    let acted = |seq: u64, n: u128| json!({"item": {"seq": seq, "kind": "card.moved", "actor": ActorId::numbered(n)}});
    let named = |n: u128, name: &str| json!({"actor": ActorId::numbered(n), "name": name});
    let (ada, grace) = (named(1, "Ada"), named(3, "Grace"));
    let whole = json!({"why": "closed", "after": 9, "people": [ada, grace]});
    let lines = [acted(3, 1), acted(5, 2), acted(9, 3), json!({"end": whole})];
    let end = |lines: &[Value], limit| read(body(lines), limit).unwrap()["end"].clone();

    assert_eq!(
        end(&lines, 2),
        json!({"why": "limit", "after": 5, "people": [ada]})
    );
    assert_eq!(end(&lines, 3), whole);
    assert_eq!(end(&lines[..3], 2), json!({"why": "limit", "after": 5}));
}

/// What a newer server wrote in a page is kept as it came: an item of a kind and with a field that this program does not know, and an end for a reason, and with a field, that it does not know; and a line that is neither an item nor an end leaves the page as it is.
///
/// Scenario: the server gives an item of the kind `card.painted` with a field `colour`, a line `heartbeat`, and an end for `rested` with a field `until`.
///
/// Expected behavior:
/// - the page holds the item and the end, each with every field as it was written, and nothing of `heartbeat`.
#[test]
fn what_a_newer_server_wrote_in_a_page_is_kept_as_it_came() {
    let painted = json!({"seq": 7, "kind": "card.painted", "colour": {"name": "red"}});
    let rested = json!({"why": "rested", "after": 8, "until": "morning"});
    let lines = [
        json!({"item": painted}),
        json!({"heartbeat": {}}),
        json!({"end": rested}),
    ];

    let page = read(body(&lines), 100).unwrap();

    assert_eq!(page, json!({"items": [painted], "end": rested}));
}

/// An answer that breaks off before its end is no page, and is what the transport says of an answer that is not the server's; but where the limit was reached before, the page is whole without the rest.
///
/// Scenario: the feed is read with a limit of 3 from a server whose answer is two items and no end; two items and half of a third; nothing at all; an item with no number; an end with no reason; a line of two fields; and a card in an envelope, which is no page. Then two items and half of a third are read with a limit of 2.
///
/// Expected behavior:
/// - each of the first is refused with the transport's own refusal, and no item of it is answered;
/// - the last is a page of the two, which ends for `limit` after the second.
#[test]
fn an_answer_that_breaks_off_before_its_end_is_no_page() {
    let mut torn = body(&[item(1), item(2)]);
    torn.extend(br#"{"item":{"seq":3,"ki"#);
    let card = Envelope::answered("card", CardView::sample(), Vec::new());
    let end = json!({"end": {"why": "closed"}});
    let double = json!({"item": {"seq": 1, "kind": "card.moved"}, "end": {"why": "closed"}});
    let broken = [
        body(&[item(1), item(2)]),
        torn.clone(),
        Vec::new(),
        body(&[json!({"item": {"kind": "card.moved"}}), end.clone()]),
        body(&[item(1), json!({"end": {"after": 1}})]),
        body(&[double, end]),
        serde_json::to_vec(&card).unwrap(),
    ];

    for answer in broken {
        let said = String::from_utf8_lossy(&answer).into_owned();
        assert_eq!(read(answer, 3), Err(response(Vec::new()).unread), "{said}");
    }
    assert_eq!(
        read(torn, 2),
        Ok(json!({
            "items": [item(1)["item"], item(2)["item"]],
            "end": {"why": "limit", "after": 2},
        }))
    );
}

/// The feed is read by one call, which names the line and the card that its caller gave, and a refusal of it is handed on whole.
///
/// Scenario: the feed is read after the line 120, of the card numbered 1, from a server that refuses it `not_permitted`.
///
/// Expected behavior:
/// - the one call names both;
/// - the refusal and its fix are the server's.
#[test]
fn a_refused_read_of_the_feed_is_handed_on_whole() {
    let refusal = Refusal::new(Code::NotPermitted, "The server's own sentence.");
    let refused =
        Envelope::<()>::refused("feed", refusal.clone(), "The server's own fix.", Vec::new());
    let server = Answering::new(vec![Ok(response(serde_json::to_vec(&refused).unwrap()))]);
    let card = CardId::numbered(1);

    let stop = Client::new(&server)
        .feed(Seq::new(120), Some(card), 100)
        .unwrap_err();

    assert_eq!(*stop, Stop::of(refusal, "The server's own fix."));
    assert_eq!(
        server.calls(),
        [json!({"feed": {"after": 120, "card": card}})]
    );
}
