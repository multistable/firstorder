// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the calls of every organisation's pools: `local` has the pool `main`, and no other organisation has a pool. It says each call that it was asked, and does with each what its test chose.

use std::future::pending;
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};

use flow_api::endpoints;
use flow_application::{Failure, PoolCalls};
use serde_json::{Value, json};
use wire::access::OrganisationId;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, Claims, NotActive, RegisterCall, RetireCall,
    ReturnAnswer, ReturnCall,
};
use wire::object::Id;

use crate::asking::served;

/// The marked words of a panic.
pub(crate) const WORDS: &str = "Tapirwords";

/// What the stand-in does with a call of a pool that is there.
#[derive(Clone)]
pub(crate) enum Does {
    /// It answers it: a `claim`, to remove each attempt that it names; a `return`, to retire; and the two others, that they were taken.
    Answers,
    /// It fails so.
    Fails(Failure),
    /// It panics, with the marked words.
    Panics,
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
            Does::Answers => Ok(Some(answer)),
            Does::Fails(failure) => Err(failure.clone()),
            Does::Panics => panic!("{WORDS}"),
            Does::Waits => {
                let _given_up = GivenUp(self.asked.clone());
                pending().await
            }
        }
    }
}

impl PoolCalls for Standing {
    async fn register(&self, id: &Id, call: RegisterCall) -> Result<Option<Acknowledged>, Failure> {
        let taken = Acknowledged::default();
        self.played("register", id, json!(call), taken).await
    }

    async fn claim(&self, id: &Id, call: &ClaimCall) -> Result<Option<ClaimAnswer>, Failure> {
        let removes = ClaimAnswer::Claims(Claims {
            claims: Vec::new(),
            stopped: call.attempts.clone().unwrap_or_default(),
            lapsed: Vec::new(),
        });
        self.played("claim", id, json!(call), removes).await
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
    let endpoints = endpoints(move |organisation: &OrganisationId| Standing {
        organisation: organisation.clone(),
        does: does.clone(),
        asked: asked.clone(),
    });
    served(endpoints, move |listen| asking(listen, &said)).await
}
