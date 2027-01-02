// SPDX-License-Identifier: Apache-2.0
//! A program that answers the calls of a pool over HTTP in the place of this one, so that a test reads which runner made each, with which token and over which connection, and has a runner end that would go round without end.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::Router;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};
use wire::flow::{Acknowledged, ClaimAnswer, Claims, HandedClaim, NotActive, ReturnAnswer};
use wire::{Code, Envelope, Refusal};

/// How many claims it answers. The next is refused, so that a runner which a signal should have ended ends all the same, and its test says why.
const MOST: usize = 4;

/// The program that stands in. It serves until it is dropped.
pub(super) struct StandIn {
    /// The address that it is called at.
    pub(super) address: String,
    /// What it keeps.
    kept: Arc<Mutex<Kept>>,
    /// What it serves on.
    _serves: Runtime,
}

/// What a program that stands in keeps.
#[derive(Default)]
struct Kept {
    /// Each call that it was made, in order.
    heard: Vec<Heard>,
    /// The id of its pool's active runner (of a pool).
    active: Value,
    /// What it hands each claim, in order; nothing once they are handed.
    hands: VecDeque<Vec<HandedClaim>>,
    /// The call that it refuses, and with which code.
    refuses: Option<(&'static str, Code)>,
}

/// One call that it was made.
#[derive(Clone, Debug)]
pub(super) struct Heard {
    /// The call, by its name.
    pub(super) call: String,
    /// The token that it showed.
    pub(super) token: String,
    /// The address that it came from, by which two calls of one connection are told.
    pub(super) from: SocketAddr,
    /// What it held.
    pub(super) body: Value,
}

impl StandIn {
    /// Starts one that hands each claim what `hands` says, in order, and then nothing.
    pub(super) fn handing(hands: Vec<Vec<HandedClaim>>) -> Self {
        let kept = Arc::new(Mutex::new(Kept {
            hands: hands.into(),
            ..Kept::default()
        }));
        let serves = Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let keeps = Arc::clone(&kept);
        let answers = move |ConnectInfo(from): ConnectInfo<SocketAddr>,
                            uri: Uri,
                            headers: HeaderMap,
                            body: String| async move {
            let shown = headers[header::AUTHORIZATION].to_str().unwrap();
            let heard = Heard {
                call: uri.path().rsplit('/').next().unwrap().to_owned(),
                token: shown.strip_prefix("Bearer ").unwrap().to_owned(),
                from,
                body: serde_json::from_str(&body).unwrap(),
            };
            let (status, answer) = keeps.lock().unwrap().answer(heard);
            (
                status,
                [(header::CONTENT_TYPE, "application/json")],
                answer.to_string(),
            )
        };
        let router = Router::new().fallback(answers);
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0");
        let socket = serves.block_on(socket).unwrap();
        let address = format!("http://{}", socket.local_addr().unwrap());
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        serves.spawn(async move { axum::serve(socket, service).await });
        Self {
            address,
            kept,
            _serves: serves,
        }
    }

    /// Returns what it keeps, to be read or changed.
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap()
    }

    /// Has it refuse `call` with `code` from now on.
    pub(super) fn refuses(&self, call: &'static str, code: Code) {
        self.kept().refuses = Some((call, code));
    }

    /// Makes the runner `runner` its pool's active one, as its `register` does.
    pub(super) fn is_taken_by(&self, runner: &str) {
        self.kept().active = json!(runner);
    }

    /// Returns each call that it was made, in order.
    pub(super) fn heard(&self) -> Vec<Heard> {
        self.kept().heard.clone()
    }

    /// Returns the name of each call that it was made, in order.
    pub(super) fn calls(&self) -> Vec<String> {
        self.heard().into_iter().map(|heard| heard.call).collect()
    }
}

impl Kept {
    /// Keeps `heard`, and returns the status and the body that answer it, as the program does by who its pool's active runner is.
    fn answer(&mut self, heard: Heard) -> (StatusCode, Value) {
        let (call, runner) = (heard.call.clone(), heard.body["runner"].clone());
        self.heard.push(heard);
        let claims = self.heard.iter().filter(|one| one.call == "claim").count();
        let refuses = self.refuses.filter(|(refused, _)| *refused == call);
        if let Some((_, code)) = refuses {
            return refused(code);
        }
        let active = self.active == runner;
        match call.as_str() {
            "register" => {
                self.active = runner;
                said(Acknowledged::default())
            }
            "claim" if !active => said(ClaimAnswer::NotActive(NotActive::default())),
            "claim" if claims > MOST => refused(Code::BadRequest),
            "claim" => said(ClaimAnswer::Claims(Claims {
                claims: self.hands.pop_front().unwrap_or_default(),
                stopped: Vec::new(),
                lapsed: Vec::new(),
            })),
            "return" if active => said(ReturnAnswer::Acknowledged(Acknowledged::default())),
            "return" => said(ReturnAnswer::NotActive(NotActive::default())),
            "retire" => {
                self.active = Value::Null;
                said(Acknowledged::default())
            }
            other => panic!("no call of a pool's: {other}"),
        }
    }
}

/// Returns the answer that holds `result`.
fn said(result: impl Serialize) -> (StatusCode, Value) {
    let answer = Envelope::answered("pool", result, Vec::new());
    (StatusCode::OK, serde_json::to_value(answer).unwrap())
}

/// Returns the refusal of `code`.
fn refused(code: Code) -> (StatusCode, Value) {
    let refusal = Refusal::new(code, "The program's sentence.");
    let answer = Envelope::<()>::refused("pool", refusal, "The program's fix.", Vec::new());
    (
        StatusCode::BAD_REQUEST,
        serde_json::to_value(answer).unwrap(),
    )
}
