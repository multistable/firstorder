// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the calls of every organisation's pools: `local` has the pool `main`, and no other organisation has a pool. It keeps a live token of `main`'s, one of a pool `other`'s, one of a pool `gone`'s, which `local` has no longer, and one of `main`'s that has ended; and it would take a laptop's token made of the same bytes as one of those for that one, so that an endpoint that handed one on would be seen. Of a text that is no token of ours it takes [`SIGNED`] as what proves `main`, and none for another pool. It says each call that it was asked, and each text that it was to judge by the word `proven`, and does with each what its test chose.

use std::future::{pending, ready};
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};

use access_domain::{TokenEnding, TokenType};
use flow_api::endpoints;
use flow_application::{Failure, NoBearer, PoolCalls, Proving, Token};
use serde_json::{Value, json};
use wire::access::OrganisationId;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, Claims, NotActive, RegisterCall, RetireCall,
    ReturnAnswer, ReturnCall,
};
use wire::object::Id;

use crate::asking::{served, time, token};

/// The pools whose live tokens the stand-in keeps, each with the byte that its token is made of.
const KEPT: [(&str, u8); 3] = [("main", 1), ("other", 2), ("gone", 3)];

/// The byte that `main`'s ended token is made of.
const ENDED: u8 = 4;

/// Returns why whoever shows that token is nobody: it was ended before its time.
fn over() -> NoBearer {
    NoBearer::Ended(TokenEnding::EndedSooner(time("2027-01-01T00:30:00Z")))
}

/// A text of the form that an issuer signs, which proves `local`'s pool `main`.
pub(crate) const SIGNED: &str = "signed.for.main";

/// A text of that form that proves nothing.
pub(crate) const BY_ANOTHER: &str = "signed.by.another";

/// A text of that form that is shown while the issuer that would say what it proves is away.
pub(crate) const WHILE_AWAY: &str = "signed.while.away";

/// Returns the text of the live token of `local`'s pool `pool`, one of [`KEPT`].
pub(crate) fn shown(pool: &str) -> String {
    let (_, byte) = KEPT.into_iter().find(|(id, _)| *id == pool).unwrap();
    token(TokenType::Pool, "local", byte).written().to_owned()
}

/// Returns the text of the token of `main`'s that has ended.
pub(crate) fn ended() -> String {
    token(TokenType::Pool, "local", ENDED).written().to_owned()
}

/// The marked words of a panic.
pub(crate) const WORDS: &str = "Tapirwords";

/// What the stand-in does with a call of a pool that is there.
#[derive(Clone)]
pub(crate) enum Does {
    /// It answers it: a `claim`, to remove each attempt that it names; a `return`, to retire; and the two others, that they were taken.
    Answers,
    /// It fails so.
    Fails(Failure),
    /// It fails so before any call, as it looks the token up.
    KnowsNobody(Failure),
    /// It panics, with the marked words.
    Panics,
    /// It finds that the pool's token that a `claim` showed has ended since, and answers any other call.
    Ends,
    /// It never ends, and says when it is given up.
    Waits,
}

/// Says, as it is dropped, that the call was given up.
struct GivenUp(Sender<Value>);

impl Drop for GivenUp {
    fn drop(&mut self) {
        // Nobody listens any longer where the test failed before.
        let _ = self.0.send(json!("given up"));
    }
}

/// The calls of one organisation's pools.
struct Standing {
    /// The organisation.
    organisation: OrganisationId,
    /// What it does with a call.
    does: Does,
    /// Where it says each call.
    asked: Sender<Value>,
}

impl Standing {
    /// Says the call `name` of the pool `id`, which takes `body`, and does what the test chose, with `answer` where it answers.
    async fn played<A: Send>(
        &self,
        name: &str,
        id: &Id,
        body: Value,
        answer: A,
    ) -> Result<Option<A>, Failure> {
        let org = &self.organisation;
        self.asked.send(json!([org, id, name, body])).unwrap();
        if (org.to_string().as_str(), id.as_str()) != ("local", "main") {
            return Ok(None);
        }
        match &self.does {
            Does::Answers | Does::Ends => Ok(Some(answer)),
            Does::Fails(failure) | Does::KnowsNobody(failure) => Err(failure.clone()),
            Does::Panics => panic!("{WORDS}"),
            Does::Waits => {
                let _given_up = GivenUp(self.asked.clone());
                pending().await
            }
        }
    }
}

impl PoolCalls for Standing {
    fn pool_of(
        &self,
        shown: &Token,
    ) -> impl Future<Output = Result<Result<Id, NoBearer>, Failure>> + Send {
        let is = |byte| {
            [TokenType::Pool, TokenType::Laptop]
                .into_iter()
                .any(|r#type| shown.hash() == token(r#type, "local", byte).hash())
        };
        let own = KEPT.into_iter().find(|(_, byte)| is(*byte));
        ready(match (&self.does, own) {
            (Does::KnowsNobody(failure), _) => Err(failure.clone()),
            (_, Some((pool, _))) => Ok(Ok(pool.parse().unwrap())),
            (_, None) if is(ENDED) => Ok(Err(over())),
            (_, None) => Ok(Err(NoBearer::Unknown)),
        })
    }

    fn proven(
        &self,
        id: &Id,
        shown: &str,
    ) -> impl Future<Output = Result<Proving, Failure>> + Send {
        let org = &self.organisation;
        self.asked.send(json!([org, id, "proven"])).unwrap();
        let mains = (org.to_string().as_str(), id.as_str()) == ("local", "main");
        ready(match &self.does {
            Does::KnowsNobody(failure) => Err(failure.clone()),
            Does::Answers | Does::Fails(_) | Does::Panics | Does::Ends | Does::Waits => {
                Ok(match shown {
                    SIGNED if mains => Proving::Proven,
                    WHILE_AWAY => Proving::Away,
                    _ => Proving::Refused,
                })
            }
        })
    }

    async fn register(&self, id: &Id, call: RegisterCall) -> Result<Option<Acknowledged>, Failure> {
        let taken = Acknowledged::default();
        self.played("register", id, json!(call), taken).await
    }

    async fn claim(
        &self,
        id: &Id,
        shown: Option<&Token>,
        call: &ClaimCall,
    ) -> Result<Result<Option<ClaimAnswer>, NoBearer>, Failure> {
        if let (Does::Ends, Some(shown)) = (&self.does, shown) {
            assert_eq!(shown.written(), self::shown("main"));
            return Ok(Err(over()));
        }
        let removes = ClaimAnswer::Claims(Claims {
            claims: Vec::new(),
            stopped: call.attempts.clone().unwrap_or_default(),
            lapsed: Vec::new(),
        });
        self.played("claim", id, json!(call), removes).await.map(Ok)
    }

    async fn take_return(
        &self,
        id: &Id,
        call: &ReturnCall,
    ) -> Result<Option<ReturnAnswer>, Failure> {
        let retires = ReturnAnswer::NotActive(NotActive::default());
        self.played("return", id, json!(call), retires).await
    }

    async fn retire(&self, id: &Id, call: &RetireCall) -> Result<Option<Acknowledged>, Failure> {
        let taken = Acknowledged::default();
        self.played("retire", id, json!(call), taken).await
    }
}

/// Serves the endpoints over a stand-in that does `does`, while `asking` asks them at the address that it is handed, with what the stand-in says as it is asked; and returns what `asking` returns.
pub(crate) async fn stood<T: Send + 'static>(
    does: Does,
    asking: impl FnOnce(SocketAddr, &Receiver<Value>) -> T + Send + 'static,
) -> T {
    let (asked, said) = channel();
    let calls = move |organisation: &OrganisationId| Standing {
        organisation: organisation.clone(),
        does: does.clone(),
        asked: asked.clone(),
    };
    served(endpoints(calls, None), move |listen| asking(listen, &said)).await
}
