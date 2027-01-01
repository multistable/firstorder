// SPDX-License-Identifier: Apache-2.0
//! The board's commands as a turn sends them over HTTP, by the token of its attempt: which are taken of a turn of each kind (of session), against the golden file `sent.txt`; whose the lines are that they write, and what they name; and what is refused before the board is asked. What the endpoint reads of a request, and what each refusal says to do, is in the test target's own `endpoints/turns/commands.rs`.

use std::collections::BTreeMap;
use std::convert::identity;

use board_application::read_card;
use board_ports::Line;
use flow_application::Turned;
use serde_json::{Value, json};
use wire::Open;
use wire::board::{ActorId, CardId, CardTaken, Command, Holder, Via};
use wire::flow::HandedClaim;
use wire::log::Event;

use super::super::offers::stopped;
use super::super::turns::Program;
use super::card::{ALAN, GRACE, comment, of_kind};
use super::{begun, claimed, not_live, path, refusal, token_of};
use crate::asking::{Known, command, served};
use crate::engine::line;

/// A command as a test sends it: its name, its key and its arguments.
pub(in crate::engine) type Sent = (&'static str, String, Value);

impl Program {
    /// Sends over HTTP each of `commands`, in order, at the second after the last unit's, for the turn whose attempt `claim` hands, by the token `shown`; and returns the status and the JSON that each answers.
    pub(in crate::engine) async fn sends(
        &mut self,
        claim: &HandedClaim,
        shown: &str,
        commands: Vec<Sent>,
    ) -> Vec<(u16, Value)> {
        self.seconds += 1;
        let endpoints = self.hosts(self.seconds, Known::new(), identity);
        let shown = shown.to_owned();
        let sent = commands.into_iter().map(|(name, key, args)| {
            let path = path(claim, &format!("commands/{name}"));
            (path, key, args.to_string())
        });
        let sent: Vec<_> = sent.collect();
        let answers = served(endpoints, move |listen| {
            let each = sent.iter();
            each.map(|(path, key, args)| command(listen, path, &shown, key, args))
                .collect()
        })
        .await;
        // A unit that was refused was dropped, and may hold the card or the attempt.
        self.both.until_free().await;
        answers
    }

    /// Writes on `card` the comment 1, by Grace from a page: the words of a person, which a turn may cite.
    async fn told_by_grace(&mut self, card: CardId) {
        self.seconds += 1;
        let words = Line {
            via: Via::Page,
            ..line(card, comment(1, None, "Go on."))
        };
        self.both.written(self.seconds, &[words]).await;
    }

    /// Returns how many comments `card` holds.
    async fn comments(&self, card: CardId) -> usize {
        self.both.read(card).await.comments.len()
    }

    /// Sends what the turn that `claim` hands says, the comment `n`, and a create of an investigation of the same card, whose token is that claim's but for its kind, each under a key that ends in `n`; and returns what each is answered, and whether the board holds the card that the second makes.
    async fn says_and_files(&mut self, claim: &HandedClaim, n: u32) -> (Vec<(u16, Value)>, bool) {
        let own = token_of(claim);
        let says = commented(n, &format!("comment-{n}"), "It drops a line.");
        let files = ("create", format!("create-{n}"), arguments("create"));
        let mut answers = self.sends(claim, &own, vec![says]).await;
        let investigation = of_kind(&own, "investigate");
        answers.extend(self.sends(claim, &investigation, vec![files]).await);
        let made = read_card(&self.both.board(0), id(90).parse().unwrap()).await;
        (answers, made.unwrap().is_some())
    }
}

/// Returns a program whose policy lists Grace, an owner, whose words a turn may cite, and Alan, a reporter, and whose pool claimed two attempts, that of the card 1's build and that of the card 2's investigation, both taken by the engine; and the two claims, in that order, each with its token signed by the one signature that [`Known`] takes.
async fn of_each_kind() -> (Program, [HandedClaim; 2]) {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let people = [
        ("grace@example.com", "Grace", "owner", GRACE),
        ("alan@example.com", "Alan", "reporter", ALAN),
    ];
    program.both.lists(people).await;
    let cards = [program.waiting().await, program.created().await];
    for card in cards {
        program.advances(card).await;
    }
    let mut claims = program.claims(&[]).await.claims;
    program.takes(cards[0]).await;
    claims.sort_unstable_by_key(|claim| claim.attempt_ref().card);
    let claims = <[HandedClaim; 2]>::try_from(claims).ok();
    let mut claims = claims.expect("the pool claimed both");
    let first = token_of(&claims[0]);
    let (_, signature) = first.rsplit_once('.').unwrap();
    let second = token_of(&claims[1]);
    let (said, _) = second.rsplit_once('.').unwrap();
    claims[1].attempt_token = format!("{said}.{signature}").try_into().unwrap();
    (program, claims)
}

/// Returns the id numbered `n`, as a body writes one.
fn id(n: u32) -> String {
    format!("00000000-0000-0000-0000-{n:012}")
}

/// Returns the comment `n`, whose words are `body`, as a turn sends it under the key `key`.
fn commented(n: u32, key: &str, body: &str) -> Sent {
    let args = json!({ "comment": id(n), "body": body });
    ("comment", key.to_owned(), args)
}

/// Returns the arguments of the command `name` as the walk sends it, each of which reads, and which its card takes where the turn's kind may send it: a command that changes a thing names what the one before it made, and one that cites names Grace's words.
fn arguments(name: &str) -> Value {
    match name {
        "create" => json!({ "id": id(90), "title": "Export each week", "board": "fo", "tags": [] }),
        "edit" => json!({ "title": "Export each week" }),
        "accept" => json!({ "brief_revision": 1, "cites": id(1) }),
        "decline" => json!({ "brief_revision": 1, "cites": id(1), "reason": "Not now." }),
        "close" => json!({ "how": "not_planned" }),
        "reopen" => json!({ "reason": "It broke again." }),
        "split" => json!({ "pieces": [{ "card": id(91), "title": "Write the header" }] }),
        "take" | "hand-back" => json!({}),
        "assign" => json!({ "engineer": ActorId::numbered(GRACE) }),
        "set-owner" => json!({ "owner": ActorId::numbered(GRACE) }),
        "comment" => json!({ "comment": id(2), "body": "It drops a line." }),
        "edit-comment" => json!({ "comment": id(2), "body": "It drops the last line." }),
        "withdraw-comment" => json!({ "comment": id(2) }),
        "note" => json!({ "text": "Read the log's tests." }),
        "tag" | "untag" => json!({ "tag": "slow" }),
        "link" => {
            let target = json!({ "form": "address", "locator": "https://example.com/1" });
            json!({ "link": id(3), "kind": "report", "target": target })
        }
        "unlink" => json!({ "link": id(3), "reason": "It is gone." }),
        "attach" => json!({ "file": id(4) }),
        "ask" => {
            let asks = json!({ "kind": "question", "to": "reporter", "question": "Keep it?" });
            let mut put = json!({ "ask": id(5), "options": [], "need": "product_decision" });
            put.as_object_mut()
                .unwrap()
                .extend(asks.as_object().unwrap().clone());
            put
        }
        "answer" => json!({ "ask": id(5), "words": "Keep it." }),
        "withdraw-ask" => json!({ "ask": id(5), "reason": "Found it." }),
        "confirm-shown" => json!({ "ask": id(5), "where": "slack" }),
        "check" => json!({ "check": "acceptance/1", "subject": "card", "state": "failed" }),
        "waive" => json!({
            "check": "acceptance/1", "subject": "card", "reason": "She said so.", "cites": id(1),
        }),
        "proof" => {
            let ran =
                json!({ "commit": "a".repeat(40), "command": "just test", "ended": "passed" });
            json!({ "entries": [{ "repository": "acme/app", "said": { "ran": ran } }] })
        }
        other => panic!(
            "`{other}`: write here what a turn sends of it, and in `sent.txt` what a turn of each kind is answered to it"
        ),
    }
}

/// Returns the commands that act on a card as a whole, and those that write a thing on one, from `comment` on, each in the list's order. None of either sort names what one of the other makes, so each sort is sent by itself: all in one test take as long as a test may, or longer.
fn sorts() -> (&'static [&'static str], &'static [&'static str]) {
    let writes = Command::NAMES.iter().position(|name| *name == "comment");
    Command::NAMES.split_at(writes.expect("the board has a comment"))
}

/// Returns what the golden file says that a turn is answered to each command of `names`, where it is a build's (0) or an investigation's (1).
///
/// # Panics
/// Where the file's lines are not the commands that the board has, one each and in the list's order.
fn golden(kind: usize, names: &[&'static str]) -> BTreeMap<&'static str, String> {
    let lines = include_str!("sent.txt").lines();
    let lines = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
    let lines: Vec<Vec<&str>> = lines.map(|line| line.split(" | ").collect()).collect();
    assert!(lines.iter().all(|columns| columns.len() == 3), "{lines:?}");
    let first: Vec<&str> = lines.iter().map(|columns| columns[0]).collect();
    assert_eq!(first, Command::NAMES);
    let asked = lines.iter().filter(|columns| names.contains(&columns[0]));
    asked
        .map(|columns| (columns[0], columns[1 + kind].to_owned()))
        .collect()
}

/// Sends each command of `names` for a turn of the kind `kind`, as [`golden`] numbers it, once Grace said on its card what the turn may cite: in their order but for the move, whose arguments are `to` and which comes last. Returns what each is answered, `ok` or the code of its refusal, and what the golden file says of each.
async fn walked(
    kind: usize,
    names: &[&'static str],
    to: Value,
) -> [BTreeMap<&'static str, String>; 2] {
    let (mut program, claims) = of_each_kind().await;
    let claim = &claims[kind];
    program.told_by_grace(claim.attempt_ref().card).await;
    let (moves, others): (Vec<&str>, Vec<&str>) = names.iter().partition(|name| **name == "move");
    let others = others.into_iter();
    let mut sent: Vec<Sent> = others
        .map(|name| (name, format!("{name}-1"), arguments(name)))
        .collect();
    sent.extend(
        moves
            .into_iter()
            .map(|name| (name, "move-1".to_owned(), to.clone())),
    );
    let order: Vec<&str> = sent.iter().map(|(name, ..)| *name).collect();
    let answers = program.sends(claim, &token_of(claim), sent).await;
    program.both.remove().await;

    let answered = order
        .into_iter()
        .zip(answers)
        .map(|(name, (status, answer))| {
            let code = answer["error"]["code"].as_str().unwrap_or("ok").to_owned();
            assert_eq!(status == 200, code == "ok", "{name}: {answer}");
            (name, code)
        });
    [answered.collect(), golden(kind, names)]
}

/// Every command that acts on a card as a whole is taken of a build's turn by its name, and what answers it is access's table of what a build declares, and then the board's laws, as the golden file says.
///
/// Scenario: a pool claims a build of the card 1, and Grace, an owner, comments on the card from a page. The turn sends, by its attempt's token, every command of the list before the comment, in the list's order but for the move, which comes last: to its card, or to make another. The move is of its card, to need a person.
///
/// Expected behavior:
/// - the golden file has one line for each command that the board has, and each is answered as its line says of a build.
#[tokio::test]
async fn each_act_of_a_build_on_a_card_is_answered_as_the_golden_file_says() {
    let to = json!({ "to": "needs_person" });
    let [answered, golden] = walked(0, sorts().0, to).await;

    assert_eq!(answered, golden);
}

/// Every command that writes a thing on a card is taken of a build's turn by its name, and is answered as the golden file says.
///
/// Scenario: as in the test before this one, but that the turn sends the comment and every command after it in the list: each to its card, of what the command before it made there, or citing Grace.
///
/// Expected behavior:
/// - each is answered as its line says of a build.
#[tokio::test]
async fn each_thing_that_a_build_writes_on_its_card_is_answered_as_the_golden_file_says() {
    let [answered, golden] = walked(0, sorts().1, Value::Null).await;

    assert_eq!(answered, golden);
}

/// Every command that acts on a card as a whole is taken of an investigation's turn by its name, and what answers it is access's table of what an investigation declares, and then the board's laws, as the golden file says.
///
/// Scenario: a pool claims an investigation of the card 2, which stands in intake, and Grace, an owner, comments on the card from a page. The turn sends what a build's does in the test of its acts. The move is of its card, to wait for its start, and cites Grace.
///
/// Expected behavior:
/// - each is answered as its line says of an investigation.
#[tokio::test]
async fn each_act_of_an_investigation_on_a_card_is_answered_as_the_golden_file_says() {
    let to = json!({ "to": "waiting_to_start", "cites": id(1) });
    let [answered, golden] = walked(1, sorts().0, to).await;

    assert_eq!(answered, golden);
}

/// Every command that writes a thing on a card is taken of an investigation's turn by its name, and is answered as the golden file says.
///
/// Scenario: as in the test before this one, but that the turn sends the comment and every command after it in the list.
///
/// Expected behavior:
/// - each is answered as its line says of an investigation.
#[tokio::test]
async fn each_thing_that_an_investigation_writes_on_its_card_is_answered_as_the_golden_file_says() {
    let [answered, golden] = walked(1, sorts().1, Value::Null).await;

    assert_eq!(answered, golden);
}

/// A build is told none of the words that an investigation wrote on its card, which are held, since by the policy in force an investigation may read private data; an investigation is told its own kind's, as each kind's turns are an actor of their own; and it is answered that they are held, and no more.
///
/// Scenario: a pool claims the attempt of a card's build. An investigation of the card, whose token is that attempt's but for its kind, comments for everyone; and the card is asked for by the build's token and by the investigation's.
///
/// Expected behavior:
/// - the comment is taken, and answered that it is held, in the sentence that this test writes out, beside the card, its revision and its lines;
/// - the build is told that the comment is there, private and for the engineer, and none of its words, nor that it is held;
/// - the investigation is told its words, and that they were meant for everyone.
#[tokio::test]
async fn a_build_is_told_no_private_word_that_an_investigation_wrote() {
    let (mut program, _, _, claim) = claimed().await;
    let build = token_of(&claim);
    let investigation = of_kind(&build, "investigate");

    let words = vec![commented(1, "comment-1", "Swordfish.")];
    let sent = program.sends(&claim, &investigation, words).await;
    let to_the_build = program.asks(&claim, build, "card").await;
    let to_its_own = program.asks(&claim, investigation, "card").await;
    program.both.remove().await;

    assert_eq!(sent[0].0, 200, "{sent:?}");
    let result = sent[0].1["result"].as_object().unwrap();
    assert_eq!(
        result["held"],
        "Kept, and held for the card's engineer, who decides whether to pass it on: this is no refusal, so do not write it again."
    );
    let fields: Vec<&str> = result.keys().map(String::as_str).collect();
    assert_eq!(fields, ["card", "revision", "seqs", "held"]);
    let told = |(status, answer): &(u16, Value)| {
        let comment = &answer["result"]["card"]["comments"][0];
        let said = ["to", "private", "body", "held_for"].map(|field| comment[field].clone());
        (*status, said)
    };
    let written = |body, meant| (200, [json!("engineer"), json!(true), body, meant]);
    assert_eq!(told(&to_the_build), written(Value::Null, Value::Null));
    let build = to_the_build.1.to_string();
    assert!(!build.contains("Swordfish") && !build.contains("held"));
    let meant = json!({ "to": "everyone", "private": false });
    assert_eq!(told(&to_its_own), written(json!("Swordfish."), meant));
}

/// A command that is sent once its attempt was stopped writes nothing, an investigation's create no card, and nor does one that was kept before, sent again: each is told that the attempt was stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken; the turn comments. The engine stops the attempt; the turn comments once more under another key, and sends the first comment again under its own; and an investigation of the card, whose token is that attempt's but for its kind, creates a card.
///
/// Expected behavior:
/// - the first is taken, and the other three are 409 `not_live`, `stopped`;
/// - the card holds the first comment alone, and the board no card that the turn made.
#[tokio::test]
async fn a_command_sent_once_its_attempt_was_stopped_writes_nothing() {
    let (mut program, lease, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);
    let first = || commented(1, "comment-1", "It drops a line.");

    let live = program.sends(&claim, &own, vec![first()]).await;
    stopped(&program.both, program.seconds, lease, 1).await;
    let mut over = program.sends(&claim, &own, vec![first()]).await;
    let (late, made) = program.says_and_files(&claim, 2).await;
    over.extend(late);
    let comments = program.comments(card).await;
    program.both.remove().await;

    assert_eq!(live[0].0, 200, "{live:?}");
    let refusals: Vec<_> = over.iter().map(refusal).collect();
    assert_eq!(refusals, [not_live("stopped"); 3]);
    assert_eq!((comments, made), (1, false));
}

/// A turn commands its own card alone: at another card's address its command is told what a request is told that names a turn that is not there, and is written on no card.
///
/// Scenario: a pool claims a build of the card 1 and an investigation of the card 2. The build's token sends a comment at the address of the investigation, and the investigation's token one at the build's; and then each at its own.
///
/// Expected behavior:
/// - the first two are 404 `no_turn`, and neither card holds a comment then;
/// - the last two are taken, and each card holds one.
#[tokio::test]
async fn a_command_at_another_cards_address_is_written_on_no_card() {
    let (mut program, claims) = of_each_kind().await;
    let tokens = claims.each_ref().map(token_of);
    let cards = claims.each_ref().map(|claim| claim.attempt_ref().card);
    let sent = || vec![commented(1, "comment-1", "It drops a line.")];

    let mut seen = Vec::new();
    for shown in [[1, 0], [0, 1]] {
        let mut answers = Vec::new();
        for (claim, token) in claims.iter().zip(shown) {
            answers.extend(program.sends(claim, &tokens[token], sent()).await);
        }
        let held = [
            program.comments(cards[0]).await,
            program.comments(cards[1]).await,
        ];
        seen.push((answers, held));
    }
    program.both.remove().await;

    let refusals = |(answers, held): &(Vec<(u16, Value)>, [usize; 2])| {
        let each = answers.iter().map(|answer| {
            let (status, code, _) = refusal(answer);
            (status, code.to_owned())
        });
        (each.collect::<Vec<_>>(), *held)
    };
    let each = |status, code: &str, held| (vec![(status, code.to_owned()); 2], [held; 2]);
    assert_eq!(
        seen.iter().map(refusals).collect::<Vec<_>>(),
        [each(404, "no_turn", 0), each(200, "", 1)]
    );
}

/// A refusal of the board's that says back what a turn sent says it without its hidden characters, as whatever a turn host is answered does.
///
/// Scenario: a build's turn sets a check to `waived`, which `check` never sets, and whose name holds, before its last letter, a mark that turns the order of what follows it on a screen.
///
/// Expected behavior:
/// - it is 422 `bad_request`, in the board's sentence, which names the check as it reads on a screen;
/// - the answer does not hold the mark.
#[tokio::test]
async fn a_refusal_of_the_board_says_back_no_hidden_character_to_a_turn() {
    let (mut program, _, _, claim) = claimed().await;
    let args = json!({ "check": "acceptance/\u{202e}1", "subject": "card", "state": "waived" });

    let sent = vec![("check", "check-1".to_owned(), args)];
    let answers = program.sends(&claim, &token_of(&claim), sent).await;
    program.both.remove().await;

    assert_eq!(refusal(&answers[0]), (422, "bad_request", ""));
    let answer = answers[0].1.to_string();
    assert!(!answer.contains('\u{202e}'), "{answer}");
    let said = answers[0].1["error"]["message"].as_str().unwrap();
    assert!(said.contains("its name, `acceptance/1`"), "{said}");
}

/// A turn's command is kept once under its key, as the act of its kind's actor, and its line names the line that the turn began by; the turns of one kind share their keys, and those of another have their own.
///
/// Scenario: a pool claims the attempt of a card's build. The build's token sends a comment, the same again under its key, and another comment under that key; and an investigation's, which is that token but for its kind, sends that other under the same key.
///
/// Expected behavior:
/// - the first two are answered alike: the card, its revision and the one line that was written; the third is 409 `key_reused`; and the last is taken;
/// - the card holds three lines more, the two comments and the ask by which the investigation's, which is held, waits, each through the door of a turn, whose cause is the card's `turn.started`; the last two are of one actor and the first of another, neither of them Grace, who wrote the card's other lines, or the platform, which began the turn.
#[tokio::test]
async fn a_turns_command_is_kept_once_and_its_line_names_its_kinds_actor_and_its_turn() {
    let (mut program, _, card, claim) = claimed().await;
    let before = program.both.entries(card).await;
    let started = before.last().unwrap().clone();
    let build = token_of(&claim);
    let (first, other) = (
        commented(1, "comment-1", "It drops a line."),
        commented(2, "comment-1", "It drops two."),
    );

    let sent = vec![first.clone(), first, other.clone()];
    let answers = program.sends(&claim, &build, sent).await;
    let investigation = of_kind(&build, "investigate");
    let theirs = program.sends(&claim, &investigation, vec![other]).await;
    let lines = program.both.entries(card).await.split_off(before.len());
    program.both.remove().await;

    assert_eq!(started.event.kind(), "turn.started");
    assert_eq!(answers[0], answers[1]);
    let result = &answers[0].1["result"];
    let revision = before.len() + 1;
    let committed = json!({ "card": card, "revision": revision, "seqs": [lines[0].seq] });
    assert_eq!((answers[0].0, result), (200, &committed));
    assert_eq!(refusal(&answers[2]), (409, "key_reused", ""));
    assert_eq!(theirs[0].0, 200, "{theirs:?}");
    let written: Vec<_> = lines
        .iter()
        .map(|line| (line.event.kind(), line.via.clone(), line.cause))
        .collect();
    let of_the_turn = |kind| (kind, Open::Known(Via::Turn), Some(started.seq));
    let kinds = ["comment.added", "comment.added", "ask.put"];
    assert_eq!(written, kinds.map(of_the_turn));
    let actors = [lines[0].actor, lines[1].actor];
    assert_ne!(actors[0], actors[1]);
    assert_eq!(lines[2].actor, actors[1]);
    let others = [ActorId::numbered(GRACE), started.actor];
    assert!(actors.iter().all(|actor| !others.contains(actor)));
}

/// A person's take of a card holds a turn's commands from then on, those on the card and an investigation's create, which makes another, though the engine has not come to the card and the attempt is live: the board refuses each, as long as a person holds the card.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A person takes the card from the program; the turn comments, and an investigation of the card, whose token is that attempt's but for its kind, creates a card. The engine advances the card, and both are sent again.
///
/// Expected behavior:
/// - the comment and the create are 409 `taken`;
/// - the advance stops the attempt, and both are 409 `not_live`, `stopped`;
/// - no card is made.
#[tokio::test]
async fn a_persons_take_of_the_card_holds_its_turns_commands_before_the_engine_comes() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let taken = CardTaken {
        from: Open::Known(Holder::Program),
    };
    program.writes(Event::CardTaken(taken), card).await;

    let (between, _) = program.says_and_files(&claim, 1).await;
    let marked = program.advances(card).await;
    let (after, made) = program.says_and_files(&claim, 2).await;
    program.both.remove().await;

    let held: Vec<_> = between.iter().map(refusal).collect();
    assert_eq!(held, [(409, "taken", ""); 2]);
    let stopping = Turned::Stopping(super::reference(1, 1));
    assert_eq!(marked, super::Advanced::Turned(stopping));
    let over: Vec<_> = after.iter().map(refusal).collect();
    assert_eq!(over, [not_live("stopped"); 2]);
    assert!(!made);
}
