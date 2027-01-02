// SPDX-License-Identifier: Apache-2.0
//! What a board that the policy closes tells a member who holds nothing on it, by each of the program's endpoints that could: as of a card that is not there, or nothing.

use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;

use access_application::Store as _;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::Open;
use wire::access::{At, GrantGiven, GrantId, To};
use wire::board::ActorId;

use crate::calls::{CARD, OTHER};
use crate::calls::{
    boards_of, by, cards_of, create, feed_of, http, kept_token, pairs, policy_of, read, served, why,
};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// The title of the card on the closed board.
const TITLE: &str = "The vault is open";

/// A program that serves, with its two callers.
struct Doors {
    /// Where it listens.
    listen: SocketAddr,
    /// The token of the first admin of `local`.
    admin: String,
    /// The token of Rosa, whom the policy does not list.
    rosa: String,
}

impl Doors {
    /// Sends `body` to `path` under the cards of `local`, by `token` under the key `key`, and returns what it answers.
    fn sent(&self, token: &str, key: &str, path: &str, body: &Value) -> (u16, Value) {
        let path = format!("{}{path}", cards_of(LOCAL));
        let headers = by(token, Some(key));
        let headers = pairs(&headers);
        http(self.listen, "POST", &path, &headers, &body.to_string())
    }

    /// Creates the card `id` by Rosa, with the fields `more` besides, under a key of its own, and returns the card as she then reads it.
    fn rosas(&self, id: &str, more: &Value) -> Value {
        let mut body = json!({ "id": id, "title": "Rosa's", "tags": [] });
        let fields = more.as_object().unwrap().clone();
        body.as_object_mut().unwrap().extend(fields);
        let (status, answer) = self.sent(&self.rosa, &format!("create-{id}"), "", &body);
        assert_eq!(status, 200, "{answer}");
        let (status, card) = read(self.listen, &self.rosa, id);
        assert_eq!(status, 200, "{card}");
        card["result"].clone()
    }

    /// Holds that Rosa is answered of the card that `named` names as of the one that `missing` names, which is not there: as she reads it, as she asks why it waits, and as she comments on it.
    fn hides(&self, named: &str, missing: &str) {
        let comment = json!({ "comment": id(90), "body": "Seen." });
        let asked = [named, missing].map(|card| {
            let (key, path) = (format!("on-{card}"), format!("/{card}/comment"));
            [
                read(self.listen, &self.rosa, card),
                why(self.listen, &self.rosa, card),
                self.sent(&self.rosa, &key, &path, &comment),
            ]
        });
        for (told, of_missing) in asked[0].iter().zip(&asked[1]) {
            assert_eq!(told.0, 404, "{}", told.1);
            assert_eq!(told.1["error"]["code"], "no_card", "{}", told.1);
            let of_missing = (of_missing.0, of_missing.1.to_string());
            let of_missing = (of_missing.0, of_missing.1.replace(missing, named));
            assert_eq!((told.0, told.1.to_string()), of_missing);
        }
    }

    /// Holds that Rosa reads the card [`OTHER`] with the id of the first as what it grew out of, and lines of it in the feed and none of the first, and that nothing of these says the first's key or its title.
    fn tells_an_id_alone(&self) {
        let open = read(self.listen, &self.rosa, OTHER);
        let feed = feed_of(LOCAL, self.listen, &self.rosa, "");
        let of_card = feed_of(LOCAL, self.listen, &self.rosa, &format!("?card={CARD}"));
        let of = |page: &Value, card: &str| {
            let lines = page.as_array().unwrap().iter();
            lines.filter(|line| line["item"]["card"] == card).count()
        };

        for (status, page) in [&open, &feed, &of_card] {
            assert_eq!(*status, 200, "{page}");
            let page = page.to_string();
            assert!(!page.contains("OPS-1") && !page.contains(TITLE), "{page}");
        }
        assert_eq!(open.1["result"]["from"], CARD);
        assert!(of(&feed.1, OTHER) > 0, "{}", feed.1);
        assert_eq!(of(&feed.1, CARD), 0, "{}", feed.1);
        assert_eq!(of_card.1.as_array().map(Vec::len), Some(1), "{}", of_card.1);
    }

    /// Holds that Rosa is listed the two cards of `fo`, hers and [`OTHER`], and counted them, and that she is listed `ops` as `attic`, which the policy does not state.
    fn lists_the_open_boards_cards_alone(&self) {
        let [whole, closed, unstated] = ["", "?board=ops", "?board=attic"].map(|query| {
            let path = format!("{}{query}", cards_of(LOCAL));
            let headers = by(&self.rosa, None);
            http(self.listen, "GET", &path, &pairs(&headers), "")
        });

        assert_eq!(whole.0, 200, "{}", whole.1);
        let page = &whole.1["result"];
        let ids: Vec<&Value> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|card| &card["id"])
            .collect();
        assert_eq!(ids, [&json!(id(3)), &json!(OTHER)]);
        assert_eq!(
            (&page["total"], &page["columns"][0]["cards"]),
            (&json!(2), &json!(2))
        );
        assert_eq!(closed.1["result"]["columns"], json!([]), "{}", closed.1);
        assert_eq!(closed, unstated);
    }

    /// Holds that Rosa is listed no ask, though the first card holds one for everyone: neither among those that wait for her nor of that card, of which she is answered as of the one that is not there.
    fn lists_no_ask_of_the_closed_board(&self) {
        let card = format!("?card={CARD}");
        let missing = format!("?card={}", id(80));
        let listed = ["", &card, &missing].map(|query| {
            let path = format!("/v1/orgs/{LOCAL}/asks{query}");
            http(self.listen, "GET", &path, &pairs(&by(&self.rosa, None)), "")
        });

        for (status, page) in &listed {
            assert_eq!(*status, 200, "{page}");
            let page = &page["result"];
            assert_eq!(
                (&page["items"], &page["total"], &page["boards"]),
                (&json!([]), &json!(0), &json!([])),
                "{page}"
            );
        }
        assert_eq!(listed[1], listed[2]);
    }

    /// Holds that Rosa is listed the board `fo` alone, of one in all, in an answer that says neither the id nor the prefix of `ops`, and that a read of `ops` is answered as one of `attic`, which the policy does not state.
    fn lists_the_open_board_alone(&self) {
        let [all, closed, unstated] =
            ["", "/ops", "/attic"].map(|rest| boards_of(LOCAL, self.listen, &self.rosa, rest));

        assert_eq!(all.0, 200, "{}", all.1);
        let page = &all.1["result"];
        assert_eq!(
            [&page["count"], &page["total"], &page["items"][0]["id"]],
            [&json!(1), &json!(1), &json!("fo")]
        );
        let said = all.1.to_string();
        assert!(!said.contains("ops") && !said.contains("OPS"), "{said}");
        assert_eq!(
            (closed.0, &closed.1["error"]["code"]),
            (404, &json!("no_object"))
        );
        assert_eq!(closed, unstated);
    }

    /// Holds that a create of Rosa's on `ops` is answered as one on `attic`, which the policy does not state.
    fn refuses_a_create_on_the_closed_board(&self) {
        let [closed, unstated] = ["ops", "attic"].map(|board| {
            let body = json!({ "id": id(5), "title": "There", "board": board, "tags": [] });
            self.sent(&self.rosa, &format!("on-{board}"), "", &body)
        });

        assert_eq!(closed.1["error"]["code"], "bad_ref", "{}", closed.1);
        let unstated = (unstated.0, unstated.1.to_string().replace("attic", "ops"));
        assert_eq!((closed.0, closed.1.to_string()), unstated);
    }

    /// Holds that Rosa, once she is a member, is refused the whole policy, which states `ops`, and how the organisation stands, which says whether a turn was ever begun on any board, each for the first permission of its read that she lacks, and that nothing of either refusal says the board's id or its prefix; and that the admin is told the second whole.
    fn refuses_what_is_of_every_board(&self) {
        let path = format!("/v1/orgs/{LOCAL}/state");
        let [hers, told] = [&self.rosa, &self.admin]
            .map(|token| http(self.listen, "GET", &path, &pairs(&by(token, None)), ""));
        let refusals = [
            (policy_of(LOCAL, self.listen, &self.rosa), "member.read"),
            (hers, "board.read"),
        ];

        for ((status, refused), lacks) in refusals {
            let said = refused.to_string();
            assert!(!said.contains("ops") && !said.contains("OPS"), "{said}");
            let error = &refused["error"];
            assert_eq!(
                (status, &error["code"], &error["details"]["permission"]),
                (403, &json!("not_permitted"), &json!(lacks))
            );
            assert_eq!(refused.get("result"), None, "{refused}");
        }
        let stands = json!({
            "ok": true,
            "command": "state",
            "result": { "has_repository": false, "had_turn": false },
            "next_actions": [],
        });
        assert_eq!(told, (200, stands));
    }

    /// Returns the codes of what the admin is refused as they give the first card to `actor`, as its owner and as its engineer.
    fn named(&self, actor: ActorId) -> [Value; 2] {
        [("set-owner", "owner"), ("assign", "engineer")].map(|(name, field)| {
            let body = json!({ field: actor });
            let answer = self.sent(&self.admin, name, &format!("/{CARD}/{name}"), &body);
            answer.1["error"]["code"].clone()
        })
    }
}

/// Returns the id of the card, or of the comment, numbered `n`, made by its caller.
fn id(n: u8) -> String {
    format!("00000000-0000-4000-8000-0000000000{n:02}")
}

/// Returns the folder `name` of a policy that states the board `fo`, and the board `ops`, of the prefix `OPS`, whose entry holds the line `more` besides.
pub(super) fn stating(name: &str, more: &str) -> PathBuf {
    let policy = folder(name, "OPS", "grace@example.com");
    let boards = fs::read_to_string(policy.join("board.toml")).unwrap();
    let prefix = "prefix = \"OPS\"\n";
    assert_eq!(boards.matches(prefix).count(), 1);
    let boards = boards.replace(prefix, &format!("{prefix}{more}\n"));
    fs::write(policy.join("board.toml"), boards).unwrap();
    policy
}

/// Keeps `member` as a member of the organisation `local`, with the role `member` there, by a grant kept by hand, since no endpoint gives one yet.
async fn made_member(test: &TestDatabase, member: ActorId) {
    let bound = local(test);
    let store = access_infrastructure::PostgresStore::new(bound.clone());
    let given = GrantGiven {
        grant: GrantId::numbered(0xa2),
        to: Open::Known(To::Member(member)),
        role: "member".parse().unwrap(),
        at: Open::Known(At::Organisation),
    };
    let unit = bound.begin().await.unwrap();
    let unit = store.member(unit, member).await.unwrap();
    let unit = store.lock_grants(unit).await.unwrap();
    let unit = store.keep_grant(unit, &given, member).await.unwrap();
    unit.finish().await.unwrap();
}

/// A board that the policy closes tells a member who holds nothing on it nothing, by any endpoint: its card is as one that is not there, by its id and by its key, for a read, for why it waits and for a command; the feed leaves its lines out; the list of the cards leaves it out, and its count too; the list of the boards leaves it out, and out of their count, and a read of it is as one of a board that is not there; the list of the asks leaves out one that it holds for everyone; a create that names no board does not count it; a create that grows out of its card takes nothing from it; the whole policy, which states the board, is refused, and so is how the organisation stands, which tells of every board; and the member is named neither the card's owner nor its engineer. An id of its card on an open card says that a card exists, and nothing more.
///
/// Scenario: the program serves the organisation `local`, whose policy closes the board `ops` and leaves `fo` open. Its first admin creates a card on `ops`, whose key is `OPS-1`, puts an ask for everyone on it, and creates another on `fo`, which grows out of it. Rosa, whom the policy does not list, creates a card that names no board, and is then given the role `member`. She reads the first card, asks why it waits, and comments on it, by its id and by its key; reads the second; reads the feed, whole and of the first card; is listed the cards, whole, on `ops`, and on `attic`, a board that the policy does not state; is listed the boards, and reads `ops` and `attic`; is listed the asks, whole, of the first card, and of one that is not there; reads the whole policy, and how the organisation stands, which the admin reads too; creates a card that names no board, one on `ops`, and one that grows out of the first card; and the admin gives her the first card as its owner and as its engineer.
///
/// Expected behavior:
/// - each read of the first card, each answer to why it waits, and each comment, is 404 `no_card`, in the words of a card that is not there;
/// - the second is read, and holds the first's id as what it grew out of; the feed holds lines of the second card and none of the first, and of the first alone no line; and none of the three holds the first's key or its title;
/// - the whole list holds the second card and her own, and counts two; and the list of `ops` is that of `attic`, word for word, which holds no card and no count;
/// - the list of the boards holds `fo` alone, of one in all, and neither the id nor the prefix of `ops`; and the read of `ops` is 404 `no_object`, as that of `attic` is, word for word;
/// - each list of the asks holds none, of none, on no board; and that of the first card is that of a card that is not there, word for word;
/// - each create that names no board makes its card on `fo`, before she is a member and after; and the one on `ops` is refused `bad_ref`, in the words of a board that the policy does not state;
/// - the read of the whole policy is 403 `not_permitted`, whose details name `member.read`, and holds no policy, and neither the id nor the prefix of `ops`;
/// - the read of how the organisation stands is 403 `not_permitted`, whose details name `board.read`, and says nothing of how it stands, and neither the id nor the prefix of `ops`; and the admin is told that its policy names no repository and that no turn was ever begun, and nothing more;
/// - the card that grows out of the first holds its id, and is reported by Rosa, not by the first's reporter;
/// - she is refused as the first's owner, `not_an_owner`, and as its engineer, `not_an_engineer`.
#[tokio::test]
async fn a_closed_board_tells_a_member_without_a_grant_nothing_by_any_endpoint() {
    let test = fresh().await;
    let policy = stating("endpoints closed", "open = false");
    let server = served(&test, &policy, "closed", &[]);
    let doors = Doors {
        listen: server.listen,
        admin: server.token.clone(),
        rosa: kept_token(&local(&test), LOCAL, "rosa@example.com").await,
    };
    let first = create(doors.listen, &doors.admin, "create-1", CARD, "ops", TITLE);
    assert_eq!(first.0, 200, "{}", first.1);
    let ask = json!({
        "ask": id(70),
        "kind": "question",
        "to": "everyone",
        "private": false,
        "question": "Who opened it?",
        "options": [],
        "reversible": true,
        "blocking": false,
        "need": "product_decision",
    });
    let asked = doors.sent(&doors.admin, "ask-1", &format!("/{CARD}/ask"), &ask);
    assert_eq!(asked.0, 200, "{}", asked.1);
    let second = json!({ "id": OTHER, "title": "Say it", "board": "fo", "tags": [], "from": CARD });
    let second = doors.sent(&doors.admin, "create-2", "", &second);
    assert_eq!(second.0, 200, "{}", second.1);
    let as_guest = doors.rosas(&id(3), &json!({}));
    let rosa: ActorId = serde_json::from_value(as_guest["reporter"].clone()).unwrap();
    made_member(&test, rosa).await;

    doors.hides(CARD, &id(80));
    doors.hides("OPS-1", "OPS-9");
    doors.tells_an_id_alone();
    doors.lists_the_open_boards_cards_alone();
    doors.lists_the_open_board_alone();
    doors.lists_no_ask_of_the_closed_board();
    doors.refuses_a_create_on_the_closed_board();
    doors.refuses_what_is_of_every_board();
    let as_member = doors.rosas(&id(4), &json!({}));
    let grown = doors.rosas(&id(6), &json!({ "board": "fo", "from": CARD }));
    let named = doors.named(rosa);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(
        (&as_guest["board"], &as_member["board"]),
        (&json!("fo"), &json!("fo"))
    );
    assert_eq!(
        (&grown["from"], &grown["reporter"]),
        (&json!(CARD), &json!(rosa))
    );
    assert_eq!(named, [json!("not_an_owner"), json!("not_an_engineer")]);
}
