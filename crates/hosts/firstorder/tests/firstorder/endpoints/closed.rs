// SPDX-License-Identifier: Apache-2.0
//! What a member who holds nothing on a board that the policy closes is told of its card, over HTTP: as of a card that is not there, or nothing.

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
use crate::calls::{by, cards_of, create, feed_of, http, kept_token, pairs, read, served};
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

    /// Creates a card on `fo` by Rosa, and returns who she is, as its reporter.
    fn rosas_actor(&self) -> ActorId {
        let answer = create(self.listen, &self.rosa, "create-3", &id(3), "fo", "Mine");
        assert_eq!(answer.0, 200, "{}", answer.1);
        let card = read(self.listen, &self.rosa, &id(3)).1;
        serde_json::from_value(card["result"]["reporter"].clone()).unwrap()
    }

    /// Holds that Rosa is answered of the card that `named` names as of the one that `missing` names, which is not there: as she reads it, and as she comments on it.
    fn hides(&self, named: &str, missing: &str) {
        let comment = json!({ "comment": id(90), "body": "Seen." });
        let asked = [named, missing].map(|card| {
            let (key, path) = (format!("on-{card}"), format!("/{card}/comment"));
            [
                read(self.listen, &self.rosa, card),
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

/// Returns the folder of a policy whose board `fo` is open, and whose board `ops`, of the prefix `OPS`, is closed.
fn closed_policy() -> PathBuf {
    let policy = folder("endpoints closed", "OPS", "grace@example.com");
    let boards = fs::read_to_string(policy.join("board.toml")).unwrap();
    let prefix = "prefix = \"OPS\"\n";
    assert_eq!(boards.matches(prefix).count(), 1);
    let boards = boards.replace(prefix, &format!("{prefix}open = false\n"));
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

/// A card of a board that the policy closes is hidden from a member who holds nothing on it: it is as one that is not there, by its id and by its key, for a read and for a command; the feed leaves its lines out; a create on it is as one on a board that the policy does not state; and the member is named neither the card's owner nor its engineer. An id of its card on an open card says that a card exists, and nothing more.
///
/// Scenario: the program serves the organisation `local`, whose policy closes the board `ops` and leaves `fo` open. Its first admin creates a card on `ops`, whose key is `OPS-1`, and another on `fo`, which grows out of it. Rosa, whom the policy does not list, creates a card on `fo`, and is then given the role `member`. She reads the first card, and comments on it, by its id and by its key; reads the second; reads the feed, whole and of the first card; and creates a card on `ops`; and the admin gives her the first card as its owner and as its engineer.
///
/// Expected behavior:
/// - each read of the first card, and each comment, is 404 `no_card`, in the words of a card that is not there;
/// - the second is read, and holds the first's id as what it grew out of; the feed holds lines of the second card and none of the first, and of the first alone no line; and none of the three holds the first's key or its title;
/// - the create on `ops` is refused `bad_ref`, in the words of a board that the policy does not state;
/// - she is refused as the first's owner, `not_an_owner`, and as its engineer, `not_an_engineer`.
#[tokio::test]
async fn a_closed_boards_card_is_not_there_to_a_member_who_holds_nothing_on_it() {
    let test = fresh().await;
    let server = served(&test, &closed_policy(), "closed", &[]);
    let doors = Doors {
        listen: server.listen,
        admin: server.token.clone(),
        rosa: kept_token(&local(&test), LOCAL, "rosa@example.com").await,
    };
    let first = create(doors.listen, &doors.admin, "create-1", CARD, "ops", TITLE);
    assert_eq!(first.0, 200, "{}", first.1);
    let second = json!({ "id": OTHER, "title": "Say it", "board": "fo", "tags": [], "from": CARD });
    let second = doors.sent(&doors.admin, "create-2", "", &second);
    assert_eq!(second.0, 200, "{}", second.1);
    let rosa = doors.rosas_actor();
    made_member(&test, rosa).await;

    doors.hides(CARD, &id(80));
    doors.hides("OPS-1", "OPS-9");
    doors.tells_an_id_alone();
    doors.refuses_a_create_on_the_closed_board();
    let named = doors.named(rosa);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(named, [json!("not_an_owner"), json!("not_an_engineer")]);
}
