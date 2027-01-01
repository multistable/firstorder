// SPDX-License-Identifier: Apache-2.0
//! What is told of a card while its attempt is waited for to be gone, from when the attempt's pool falls silent until it lets the attempt go, as the store keeps when the pool last called, when the attempt was last heard of and when its claim lapsed.

use wire::flow::{Since, StateCode};

use super::{AN_ADMIN, THE_PROGRAM, known};
use crate::engine::arrivals::reference;
use crate::engine::at;
use crate::engine::claims::begun;
use crate::engine::offers::LAPSES_AFTER;

/// A card whose agent went down with its pool waits on an admin, since the pool last called, before the engine lapsed the attempt's claim and after; once the pool calls, the program waits the attempt out, as gone quiet for as long as nobody hears of it, and as asked to go, since the lapse, once the pool names it.
///
/// Scenario: a card's build is claimed, and its pool calls no more. Grace asks why the card waits fifteen minutes after the claim, before the engine looks at the card and after it, which lapses the claim. The pool's runner (of a pool) then calls as one that could not read what the pool holds, and she asks; it calls again, naming the attempt, and she asks once more.
///
/// Expected behavior:
/// - the first two times the place where agents run is offline, since the claim, which was its last call, and the card waits on an admin;
/// - then the agent has gone quiet, since the claim, and the card waits on the program; and then the agent has to stop, since the lapse, and it waits on the program still.
#[tokio::test]
async fn an_agent_that_went_down_with_its_pool_is_an_admins_until_the_pool_calls() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let card = program.waiting().await;
    program.advances(card).await;

    program.claims(&[]).await;
    let called = program.seconds;
    program.takes(card).await;
    program.seconds = called + LAPSES_AFTER;
    let mut seen = vec![program.why(card).await];
    program.advances(card).await;
    let lapsed = program.seconds;
    seen.push(program.why(card).await);
    program.calls(None).await;
    seen.push(program.why(card).await);
    program.claims(&[reference(1, 1)]).await;
    seen.push(program.why(card).await);
    program.both.remove().await;

    let since = |seconds| Since {
        at: at(seconds),
        line: None,
    };
    let told = seen.into_iter();
    let told: Vec<_> = told
        .map(|why| (known(why.code), why.waits_on.map(known), why.since))
        .collect();
    assert_eq!(
        told,
        [
            (StateCode::Offline, AN_ADMIN, since(called)),
            (StateCode::Offline, AN_ADMIN, since(called)),
            (StateCode::GoneQuiet, THE_PROGRAM, since(called)),
            (StateCode::Stopping, THE_PROGRAM, since(lapsed)),
        ]
    );
}
