// SPDX-License-Identifier: Apache-2.0
//! A token ended before its time over the board's store and access's: the end and its line kept in one unit, or neither, and nothing of the token in the line or in the log lines.

use std::sync::Mutex;

use access_domain::{Bearer, Token, TokenType};
use access_ports::{KeptToken, Store as _};
use board_application::access::{Ended, NotEnded};
use board_application::{Failure, SignedIn, end_token};
use board_ports::suite::{Twist, Twisted};
use board_ports::{Busy, Fed, Store as _};
use serde_json::{Value, json};
use wire::access::TokenId;
use wire::board::ActorId;

use super::{Both, MANY, at};
use crate::captured::Captured;
use crate::policy::policy;

/// Grace, whom the policy lists as an owner, who holds `token.manage`.
const GRACE: u128 = 1;

/// Alan, whom it lists as a reporter, who does not.
const ALAN: u128 = 2;

/// Fails unless one row of the log holds the one token's id, and none the opening of a laptop's token's text or the one token's hash.
const NOTHING_OF_THE_TOKEN: &str = "DO $$ BEGIN
    ASSERT (SELECT count(*) = 1 FROM events, tokens WHERE strpos(events::text, tokens.id::text) > 0);
    ASSERT NOT EXISTS (
        SELECT FROM events, tokens
        WHERE strpos(events::text, encode(tokens.hash, 'hex')) > 0
        OR strpos(events::text, 'fo_laptop_') > 0
    );
END $$";

/// Returns the laptop's token of `local` whose 32 bytes are each `n`.
fn token(n: u8) -> Token {
    Token::made(TokenType::Laptop, &"local".parse().unwrap(), &[n; 32])
}

/// Returns whose the laptop's token of the person `id` is.
fn laptop(id: u128) -> Bearer {
    Bearer::Laptop(ActorId::numbered(id))
}

/// Returns the token that the end `answer` ended; and fails where it ended none.
fn now(answer: &Result<Ended, NotEnded>) -> KeptToken {
    match answer {
        Ok(Ended::Now { token, owed: _ }) => token.clone(),
        Ok(Ended::Before(_)) | Err(NotEnded::Refused(_) | NotEnded::NotKept) => {
            panic!("the token was not ended: {answer:?}")
        }
    }
}

impl Both {
    /// Returns the program's database, whose organisation `local` lists Grace and Alan, under the policy 2.
    async fn listed() -> Self {
        let both = Self::create().await;
        both.lists([
            ("grace@example.com", "Grace", "owner", GRACE),
            ("alan@example.com", "Alan", "reporter", ALAN),
        ])
        .await;
        both
    }

    /// Keeps a token of the hash of the token `n` for `bearer`, in a unit at 0 s, and returns the id that the store drew for it.
    async fn token_of(&self, n: u8, bearer: &Bearer) -> TokenId {
        let (board, access) = (self.board(0), self.access());
        let unit = board.begin().await.unwrap();
        let unit = access.lock_tokens(unit).await.unwrap();
        let kept = access.keep_token(unit, &token(n).hash(), bearer).await;
        let (unit, id) = kept.unwrap();
        board.finish(unit).await.unwrap();
        id
    }

    /// Ends the token named `named` by `by`, in a unit at `seconds`.
    async fn ends_token(
        &self,
        seconds: u32,
        by: SignedIn,
        named: &str,
    ) -> Result<Result<Ended, NotEnded>, Failure> {
        let (board, access) = (self.board(seconds), self.access());
        end_token(&board, &access, &self.organisation, by, named).await
    }
}

/// Each end of a token is one line of the log, kept by the unit that ended it, by whoever ended it and through their door, on no card, under the policy that judged them; and an end that is refused, or that finds the token ended, writes none.
///
/// Scenario: the organisation lists Grace as an owner and Alan as a reporter, under the policy 2. Alan has the laptop's token 1, Grace the token 2 and the pool `main` the token 3, each kept at 0 s. Alan ends his own by his laptop at 10 s, and again at 11 s; Grace ends the pool's at the page at 12 s, and again at 13 s; and Alan ends Grace's, and the id 9, which no token has, at 14 s.
///
/// Expected behavior:
/// - each first end is a new one, each second is answered with the token as the first left it, and Alan is refused twice, alike;
/// - the log holds two lines: Alan's through `laptop` at 10 s, of his own token, and Grace's through `page` at 12 s, of the pool's, each under the policy 2, with no card and no cause;
/// - one transaction wrote each end and its line.
#[tokio::test]
async fn an_end_and_its_line_are_kept_in_one_unit() {
    let both = Both::listed().await;
    let (alan, grace) = (ActorId::numbered(ALAN), ActorId::numbered(GRACE));
    let his = both.token_of(1, &laptop(ALAN)).await;
    let hers = both.token_of(2, &laptop(GRACE)).await;
    let main = Bearer::Pool("main".parse().unwrap());
    let pools = both.token_of(3, &main).await;

    let mut answers = Vec::new();
    for (seconds, by, id) in [
        (10, SignedIn::Laptop(alan), his),
        (11, SignedIn::Laptop(alan), his),
        (12, SignedIn::Page(grace), pools),
        (13, SignedIn::Page(grace), pools),
        (14, SignedIn::Laptop(alan), hers),
        (14, SignedIn::Laptop(alan), TokenId::numbered(9)),
    ] {
        answers.push(both.ends_token(seconds, by, &id.to_string()).await.unwrap());
    }
    let limit = MANY.try_into().unwrap();
    let followed = both.board(0).follow(None, limit).await.unwrap();
    let together = "DO $$ BEGIN
        ASSERT (SELECT count(*) = 2 FROM events JOIN tokens ON tokens.xmin = events.xmin);
    END $$";
    let together = both.empty.kept(together).await;
    both.remove().await;

    for (pair, id) in answers.chunks(2).zip([his, pools]) {
        let token = now(&pair[0]);
        assert_eq!(token.id, id);
        assert_eq!(pair[1], Ok(Ended::Before(token)));
    }
    assert!(
        matches!(answers[4], Err(NotEnded::Refused(_))),
        "{answers:?}"
    );
    assert_eq!(answers[4], answers[5]);
    let line = |seq: u8, at: &str, actor: ActorId, via: &str, payload: Value| {
        let line = json!({
            "seq": seq, "at": at, "actor": actor, "via": via, "kind": "token.ended",
            "payload": payload, "policy": 2,
        });
        Fed::Line(serde_json::from_value(line).unwrap())
    };
    let own = json!({"token": his, "type": "laptop", "actor": alan});
    let the_pools = json!({"token": pools, "type": "pool", "pool": "main"});
    assert_eq!(
        followed.lines,
        [
            line(1, "2027-01-01T00:00:10Z", alan, "laptop", own),
            line(2, "2027-01-01T00:00:12Z", grace, "page", the_pools),
        ]
    );
    assert_eq!(together, Ok(()));
}

/// A token is ended only with its line: where the log does not take the line, the token is not ended.
///
/// Scenario: Alan, whom the organisation lists as a reporter, has the laptop's token 1, kept at 0 s. The log is made to take no line of the kind `token.ended`, and Alan ends his token by his laptop at 10 s; the log is let take the kind again, and he ends it at 20 s.
///
/// Expected behavior:
/// - the first end fails, and the second is the one that ends the token, at 20 s.
#[tokio::test]
async fn a_token_whose_line_is_not_kept_is_not_ended() {
    let both = Both::listed().await;
    let alan = SignedIn::Laptop(ActorId::numbered(ALAN));
    let his = both.token_of(1, &laptop(ALAN)).await.to_string();
    let none = "ALTER TABLE events ADD CONSTRAINT no_end CHECK (kind <> 'token.ended')";

    both.empty.kept(none).await.unwrap();
    let failed = both.ends_token(10, alan, &his).await;
    let again = "ALTER TABLE events DROP CONSTRAINT no_end";
    both.empty.kept(again).await.unwrap();
    let ended = both.ends_token(20, alan, &his).await;
    both.remove().await;

    assert!(matches!(failed, Err(Failure::Corrupt(_))), "{failed:?}");
    assert_eq!(now(&ended.unwrap()).ends, at(20));
}

/// An end that was judged by a policy that another followed before its unit ends nothing and is busy, by the word of that and not of a lock, so that, asked again, the policy kept last judges it.
///
/// Scenario: the organisation lists Grace as an owner and Alan as a reporter, under the policy 2, and Alan has the laptop's token 1, kept at 0 s. Grace ends it at the page at 10 s, through the board's store twisted so that a third policy, which lists nobody, is kept right after the policy is read; she ends it again at 11 s, through the store as it is; and Alan ends it by his laptop at 12 s.
///
/// Expected behavior:
/// - the first end is overtaken, and the second is refused, since Grace may no longer end it;
/// - Alan's is the one that ends the token, at 12 s, so that neither before it did.
#[tokio::test]
async fn an_end_judged_by_a_policy_that_another_followed_ends_nothing_and_is_busy() {
    let both = Both::listed().await;
    let grace = SignedIn::Page(ActorId::numbered(GRACE));
    let alan = SignedIn::Laptop(ActorId::numbered(ALAN));
    let his = both.token_of(1, &laptop(ALAN)).await.to_string();
    let kept = Mutex::new([Some(policy())].into());
    let late = Twisted::new(both.board(10), Twist::KeptAfterThePolicy(kept));

    let access = both.access();
    let overtaken = end_token(&late, &access, &both.organisation, grace, &his).await;
    let refused = both.ends_token(11, grace, &his).await;
    let ended = both.ends_token(12, alan, &his).await;
    both.remove().await;

    assert_eq!(overtaken, Err(Failure::Busy(Busy::Overtaken)));
    assert!(
        matches!(refused, Ok(Err(NotEnded::Refused(_)))),
        "{refused:?}"
    );
    assert_eq!(now(&ended.unwrap()).ends, at(12));
}

/// Neither the line of a token's end nor any log line of the program holds the token's text or its hash, nor what the token was named by where that is no id, as where whoever ends it gives its text.
///
/// Scenario: Alan, whom the organisation lists as a reporter, has the laptop's token 1. While every log line is kept, he ends it by his laptop, giving its text, and then by its id. Each row of the log, whole, and each log line is then looked through.
///
/// Expected behavior:
/// - the text is refused, and the id ends the token;
/// - one row of the log holds the token's id, and no row and no log line holds its text, or its hash, in hexadecimal.
#[tokio::test]
async fn an_end_writes_no_token_and_no_hash() {
    let both = Both::listed().await;
    let alan = SignedIn::Laptop(ActorId::numbered(ALAN));
    let his = both.token_of(1, &laptop(ALAN)).await.to_string();
    let text = token(1).written().to_owned();
    let hash: String = token(1).hash().bytes()[..]
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .map(|digit| char::from_digit(digit.into(), 16).unwrap())
        .collect();
    let logged = Captured::by(|kept| {
        let logger = tracing_subscriber::fmt().with_max_level(tracing::Level::TRACE);
        logger.with_writer(kept).finish()
    });

    let by_text = both.ends_token(10, alan, &text).await.unwrap();
    let by_id = both.ends_token(11, alan, &his).await.unwrap();
    let lines = logged.lines();
    drop(logged);
    let rows = both.empty.kept(NOTHING_OF_THE_TOKEN).await;
    both.remove().await;

    assert!(matches!(by_text, Err(NotEnded::Refused(_))), "{by_text:?}");
    assert!(matches!(by_id, Ok(Ended::Now { .. })), "{by_id:?}");
    assert_eq!(rows, Ok(()));
    for secret in [text, hash] {
        assert!(
            !lines.iter().any(|line| line.contains(&secret)),
            "{lines:?}"
        );
    }
}
