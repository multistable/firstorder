// SPDX-License-Identifier: Apache-2.0
//! What `card why` offers of a card that waits, run by the built program against a served one: the board takes each line of an engineer's laptop.

use std::collections::BTreeSet;
use std::fs;
use std::mem::replace;
use std::net::SocketAddr;

use board_application::{Addressed, Doing, Sender, Sent, commit, judging};
use cli::Program;
use cli::testing::{answered, filled, program};
use client::testing::{Answering, response};
use pg::Bound;
use serde_json::{Value, json};
use wire::Sample;
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Command};
use wire::flow::{CardWhy, StateCode};

use crate::calls::{CARD, by, create, http, kept_token, pairs, served};
use crate::cards::served::commanded;
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// The contract of why a card waits, as the repository holds it, which lists the code of each state (of a card).
const CARD_WHY: &str = include_str!("../../../../../../../contracts/card-why.json");

/// Returns each line that `card why` offers for the card [`CARD`] once a server answers that `code` holds of it, each placeholder filled with each value that it takes.
fn offered(code: StateCode) -> Vec<String> {
    let why = CardWhy {
        code: code.into(),
        ..CardWhy::samples().remove(0)
    };
    let answer = json!({ "ok": true, "command": "why", "result": why, "next_actions": [] });
    let server = Answering::new(vec![Ok(response(answer.to_string().into_bytes()))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let line = format!("card why {CARD}");
    let (_, line) = answered(&program, &line, std::io::empty()).unwrap();
    let said: Value = serde_json::from_str(&line).unwrap();
    let actions = said["next_actions"].as_array().unwrap();
    actions.iter().flat_map(filled).collect()
}

/// Returns the commands, each with its arguments, that bring a new card as far as people can to where `code` says that one stands: into a column of its role, into the hands or under the tag that holds it, or to what it asks. No agent works on it, and it is of no type and has no yes but where the code says that it has, so that the program would tell some of them otherwise. None of a state for which nothing is offered, so that one which comes to be offered a line is asked about on a new card. It names each code, so that one that is added stops the build here.
fn brought(code: StateCode) -> Vec<(&'static str, Value)> {
    let into = |role: &str| ("move", json!({ "to": role }));
    match code {
        StateCode::Calling
        | StateCode::Gathering
        | StateCode::NowhereToRun
        | StateCode::LastNotGone
        | StateCode::InLine
        | StateCode::Offline
        | StateCode::NoRoom
        | StateCode::AnotherCalled
        | StateCode::GoneQuiet
        | StateCode::Stopping
        | StateCode::OrganisationPaused
        | StateCode::DeclineUntold
        | StateCode::Late
        | StateCode::StoodStill
        | StateCode::NextStepOwed => Vec::new(),
        StateCode::Taken => vec![("take", json!({}))],
        StateCode::Paused => vec![("pause", json!({}))],
        StateCode::HeldByTag => vec![("tag", json!({ "tag": "frozen" }))],
        StateCode::AwaitsYes => vec![into("waiting_for_yes")],
        StateCode::NobodyAccepts => {
            vec![("tag", json!({ "tag": "barred" })), into("waiting_for_yes")]
        }
        StateCode::HasItsYes => vec![("accept", json!({ "brief_revision": 1 }))],
        // No person's command makes an agent's answer: its card waits in working.
        StateCode::AtWork
        | StateCode::NoYes
        | StateCode::AnswerHeld
        | StateCode::HandedOn
        | StateCode::NothingNew => {
            vec![into("working")]
        }
        StateCode::PutToAPerson => vec![into("needs_person")],
        StateCode::Asked => {
            let question = json!({
                "ask": "00000000-0000-4000-8000-0000000000a5",
                "kind": "question",
                "to": "reporter",
                "private": false,
                "question": "Does the export keep the header?",
                "options": [],
                "reversible": true,
                "blocking": false,
                "need": "product_decision",
            });
            vec![into("working"), ("ask", question)]
        }
        StateCode::AwaitsSignoff => vec![into("awaiting_signoff")],
        StateCode::Landing => vec![into("landing")],
        StateCode::Closed => vec![("close", json!({ "how": "answer" }))],
    }
}

/// Returns the actor of the person whose token is `token`, as the program that listens at `listen` tells them.
fn actor(listen: SocketAddr, token: &str) -> ActorId {
    let (_, told) = http(listen, "GET", "/v1/caller", &pairs(&by(token, None)), "");
    serde_json::from_value(told["result"]["actor"].clone()).unwrap()
}

/// Creates the card `card` of `local`, of no type, by `token`, asked of `listen`, and has `admin` bring it to where `code` says that it stands, as [`brought`] does, at a page: so whoever's laptop runs an offered line afterwards reported the card, and made none of its stops. Each command is done on the database that `bound` is bound on as the program's own are, since a laptop's token puts no tag on a card that the policy declares.
async fn stands(
    listen: SocketAddr,
    token: &str,
    admin: ActorId,
    bound: &Bound,
    card: &str,
    code: StateCode,
) {
    let key = format!("create-{card}");
    let (status, answer) = create(listen, token, &key, card, "fo", "Export the log");
    assert_eq!(status, 200, "{answer}");
    let caller = Caller::Person {
        actor: admin,
        role: Role::Owner,
        surface: Surface::Page,
    };
    let sender = Sender {
        organisation: &LOCAL.parse().unwrap(),
        caller: &caller,
    };
    let store = board_infrastructure::PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let judging = judging(&store, &access, Doing::Sending).await.unwrap();
    for (name, args) in brought(code) {
        let command: Command =
            serde_json::from_value(json!({ "command": name, "args": args })).unwrap();
        let sent = Sent {
            card: &Addressed::Id(card.parse().unwrap()),
            command: &command,
            key: &format!("{name}-{card}").parse().unwrap(),
            expect: None,
        };
        let done = commit(&store, &access, &judging, &sender, &sent).await;
        assert!(done.is_ok(), "{code:?}, {name}: {done:?}");
    }
}

/// The board takes each line that `card why` offers, as it stands once its placeholder is filled by any value that it lists, of the laptop of an engineer who reported the card and made none of its stops, on a card that stands in the column, in the hands or under the tag that its state names: so whoever runs what is offered is not refused for it.
///
/// Scenario: the program's front serves the organisation `local`, made on an empty test database with a policy that lists Alan as an engineer, and in which a tag says that nobody accepts its card. Grace is its first admin. For each code that the contract publishes, `card why` is answered with it by a stand-in server; for each line that it offers then, by each value that the line's placeholder takes, Alan's laptop creates a card, and Grace brings it at a page to where the code says that it stands; and the line is run on that card by the built program, by the token of that laptop.
///
/// Expected behavior:
/// - each line is done, and none is refused;
/// - the lines are of six commands, `ask list`, `card close`, `card comment`, `card move`, `card show` and `card take`, so that each command that is offered at all was run.
#[tokio::test]
async fn each_line_that_is_offered_is_one_that_the_board_takes_of_an_engineers_laptop() {
    let test = fresh().await;
    let policy = folder("offers why", "OPS", "grace@example.com");
    let people = policy.join("people.toml");
    let listed = fs::read_to_string(&people).unwrap();
    fs::write(&people, listed.replace("reporter", "engineer")).unwrap();
    let tags = policy.join("tags.toml");
    let barred =
        "\n[tag.barred]\nmeans = \"Waits for the next year.\"\naccept = { by = \"nobody\" }\n";
    let declared = fs::read_to_string(&tags).unwrap();
    fs::write(&tags, declared + barred).unwrap();
    let mut server = served(&test, &policy, "offers why", &[]);
    let bound = local(&test);
    let laptop = kept_token(&bound, LOCAL, "alan@example.com").await;
    let admin = actor(server.listen, &replace(&mut server.token, laptop));
    let contract: Value = serde_json::from_str(CARD_WHY).unwrap();
    let codes = contract["$defs"]["StateCode"]["examples"].clone();
    let codes: Vec<StateCode> = serde_json::from_value(codes).unwrap();

    let (mut commands, mut refused) = (BTreeSet::new(), Vec::new());
    let lines = codes
        .into_iter()
        .flat_map(|code| offered(code).into_iter().map(move |line| (code, line)));
    for (n, (code, line)) in lines.enumerate() {
        let card = format!("00000000-0000-4000-8000-{n:012}");
        stands(server.listen, &server.token, admin, &bound, &card, code).await;
        let line = line.replace(CARD, &card);
        let words: Vec<&str> = line.split(' ').skip(1).collect();
        let (exit, said) = commanded(&server, &words);
        commands.insert(words[..2].join(" "));
        if exit != Some(0) {
            refused.push(format!("{code:?}: `{line}`: {}", said["error"]));
        }
    }
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(refused, [""; 0]);
    let each = [
        "ask list",
        "card close",
        "card comment",
        "card move",
        "card show",
        "card take",
    ];
    assert_eq!(commands, each.map(str::to_owned).into());
}
