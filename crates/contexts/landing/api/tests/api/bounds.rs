// SPDX-License-Identifier: Apache-2.0
//! How many deliveries are held at once, and for how long one is, on a clock that jumps to the next end that anything waits for once nothing else is to be done.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};

use crate::asking::{Does, GITHUB, Standing, Unending, sent};

/// The status of an answer, its code where it refuses, and what became of the delivery where it does not.
type Answered = (u16, Value, Value);

/// Sends a delivery of the body `body` to `endpoint`, and returns what it is answered.
async fn delivered(endpoint: Router, body: Body) -> Answered {
    let (status, mut answer) = sent(&endpoint, GITHUB, &[], body).await;
    let code = answer["error"]["code"].take();
    (status, code, answer["result"]["outcome"].take())
}

/// Returns the answer of a delivery that is kept.
fn kept() -> Answered {
    (200, Value::Null, json!("kept"))
}

/// Returns the answer of a delivery that was held for as long as one may be.
fn busy() -> Answered {
    (503, json!("busy"), Value::Null)
}

/// Returns once everything that was begun waits for something: the clock moves on only then.
async fn settled() {
    sleep(Duration::from_millis(1)).await;
}

/// 32 deliveries are held at once, and one that comes past them waits, its body unread, until one of them is answered.
///
/// Scenario: 33 deliveries are sent at once over a stand-in that keeps each once it is let go; then one is let go; and then the others.
///
/// Expected behavior:
/// - the stand-in is handed 32 of them, and the last only once one was let go;
/// - each is answered that it was kept.
#[tokio::test(start_paused = true)]
async fn thirty_two_deliveries_are_held_at_once_and_the_next_waits() {
    let let_go = Arc::new(Semaphore::new(0));
    let standing = Standing::new(Does::Waits(Arc::clone(&let_go)));
    let endpoint = standing.endpoint();
    let mut sending = JoinSet::new();
    for _ in 0..33 {
        sending.spawn(delivered(endpoint.clone(), Body::from("{}")));
    }

    settled().await;
    assert_eq!(standing.handed().len(), 32);
    let_go.add_permits(1);
    settled().await;
    assert_eq!(standing.handed().len(), 33);
    let_go.add_permits(32);

    let answers = sending.join_all().await;
    assert_eq!(answers, [(); 33].map(|()| kept()));
}

/// A delivery is answered `busy` once it was held for 10 seconds, whatever it waited for: its body, its keeping, or a place among those that are held; and its work is given up, so that its place is free.
///
/// Scenario: a delivery of whose body nothing comes is sent, over a stand-in that keeps none until it is let go. Then 33 are sent at once, each with a body: 32 wait for their keeping, and the last for a place. Then the stand-in is let go, and one more is sent.
///
/// Expected behavior:
/// - the first is 503 `busy`, 10 seconds after it was sent;
/// - each of the 33 is too, 10 seconds after they were sent, and the 32 that the stand-in was handed are given up;
/// - the last is answered that it was kept.
#[tokio::test(start_paused = true)]
async fn a_delivery_is_held_for_ten_seconds_at_most() {
    let let_go = Arc::new(Semaphore::new(0));
    let standing = Standing::new(Does::Waits(Arc::clone(&let_go)));
    let endpoint = standing.endpoint();

    let began = Instant::now();
    let unread = delivered(endpoint.clone(), Body::new(Unending)).await;
    assert_eq!((unread, began.elapsed()), (busy(), Duration::from_secs(10)));

    let began = Instant::now();
    let mut sending = JoinSet::new();
    for _ in 0..33 {
        sending.spawn(delivered(endpoint.clone(), Body::from("{}")));
    }
    let answers = sending.join_all().await;
    assert_eq!(answers, [(); 33].map(|()| busy()));
    assert_eq!(began.elapsed(), Duration::from_secs(10));
    settled().await;
    assert_eq!((standing.handed().len(), standing.given_up()), (32, 32));

    let_go.add_permits(1);
    let after = delivered(endpoint, Body::from("{}")).await;
    assert_eq!(after, kept());
}
