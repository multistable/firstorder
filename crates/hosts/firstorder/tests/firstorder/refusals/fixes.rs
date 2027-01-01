// SPDX-License-Identifier: Apache-2.0
//! Each refusal's own fix, as the board's endpoints answer it to a request that meets that refusal alone.

use serde_json::{Value, json};
use wire::endpoints::EXPECT;

use super::{A_PERSON, NOT_PAUSED, RESERVED_TAG, code};
use crate::calls::{CARD, OTHER, by, create, ended_token, http, kept_token, pairs, served};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// Each refusal that a request meets today answers its own code's fix, true for the laptop that meets it, the first owner's but where only another's may, and a read's fix asks for no key.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created, and asked, by its laptop, a question that it then withdraws; a token of the reporter's that has ended is kept, and one that has not; then the requests of [`met`] are sent, the first by no token and the second by the ended one, the one that meets `not_permitted` by the reporter's live one, and the rest by the first token.
///
/// Expected behavior:
/// - each answers the code and the fix that [`met`] gives it.
#[tokio::test]
async fn each_refusal_that_a_request_meets_answers_its_own_fix() {
    let test = fresh().await;
    let policy = folder("endpoints fixes", "OPS", "grace@example.com");
    let server = served(&test, &policy, "fixes", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    let ended = ended_token(&test).await;
    let reporters = kept_token(&local(&test), LOCAL, "alan@example.com").await;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    for (n, command, args) in [(1, "ask", ask()), (2, "withdraw-ask", withdrawal())] {
        let keyed = by(&token, Some(&format!("ask-{n}")));
        let path = format!("/v1/orgs/local/cards/{CARD}/{command}");
        assert_eq!(http(listen, "POST", &path, &pairs(&keyed), &args).0, 200);
    }

    let mut answers = Vec::new();
    for (n, (code, method, path, args, _)) in met().iter().enumerate() {
        let shown = match n {
            0 => None,
            1 => Some(ended.as_str()),
            _ if *code == "not_permitted" => Some(reporters.as_str()),
            _ => Some(token.as_str()),
        };
        let mut headers = shown.map_or_else(Vec::new, |shown| by(shown, None));
        if *method == "POST" {
            headers.push(("Idempotency-Key", format!("met-{n}")));
        }
        let (_, answer) = http(listen, method, path, &pairs(&headers), args);
        answers.push((*code, code_and_fix(&answer)));
    }
    drop(server);
    test.remove().await.unwrap();

    for ((code, said), (_, _, _, _, fix)) in answers.iter().zip(met()) {
        assert_eq!(said, &(code.to_string(), fix.to_owned()), "{code}");
    }
}

/// A request that meets one refusal, with what it answers: its code, its method, path and body, and its fix.
type Met = (&'static str, &'static str, String, String, &'static str);

/// The requests that each meet one refusal, with the code and the fix that each answers: those of a token, an organisation, a read and a create, then those of a command sent to a card, one that names a tag by no slug, those of the tag of a pause, one that resumes what nobody paused, one that holds a credential and one that its caller may not send among them, and last one that expects a revision that the card has passed.
fn met() -> Vec<Met> {
    [
        read_and_create(),
        sent(),
        misnamed_tag(),
        pausing(),
        leak(),
        not_permitted(),
        unlisted_owner(),
        stale(),
    ]
    .concat()
}

/// The fix of a command that names what is not there: a board that the policy does not state, and a channel that the board does not have.
const NAMES_NOTHING: &str = "Name, under a new key, each thing of the sort that the refusal asks for: a board that the policy states and that this caller sees, a channel that the board has, a card by its id or its key, an option that the ask offers. A caller who sees no board has none to name: leave it until a person lists them in the policy's people file, as an `engineer` or a `reporter`, and then send the create again under a new key. No endpoint stores a file's bytes yet, so `attach` is not sent here.";

/// The requests of a token, of an organisation, of a read and of a create that each meet one refusal.
fn read_and_create() -> Vec<Met> {
    let card = format!("/v1/orgs/local/cards/{CARD}");
    vec![
        (
            "not_signed_in",
            "GET",
            card.clone(),
            String::new(),
            "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token.",
        ),
        (
            "token_ended",
            "GET",
            card.clone(),
            String::new(),
            "Call with a token of ours that has not ended: on this machine's own server, for the organisation `local`, the one that `up`, run again, writes in place of its own that ended; the first token that an organisation was made with is its first admin's, and no command writes another in its place yet; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token.",
        ),
        (
            "no_organisation",
            "GET",
            format!("/v1/orgs/beta/cards/{CARD}"),
            String::new(),
            "Name the organisation that the token is of, which the token's own text names after its type.",
        ),
        (
            "bad_ref",
            "GET",
            "/v1/orgs/local/cards/not-a-card".to_owned(),
            String::new(),
            "Read the card by its id or by its key, as its card view gives both.",
        ),
        (
            "no_card",
            "GET",
            format!("/v1/orgs/local/cards/{OTHER}"),
            String::new(),
            "Name a card that the board holds, by its id or its key: the command `create` makes one.",
        ),
        (
            "bad_ref",
            "POST",
            "/v1/orgs/local/cards".to_owned(),
            json!({ "id": OTHER, "title": "Elsewhere", "board": "nowhere", "tags": [] })
                .to_string(),
            NAMES_NOTHING,
        ),
        (
            "bad_ref",
            "POST",
            "/v1/orgs/local/cards".to_owned(),
            json!({ "id": OTHER, "title": "By chat", "board": "fo", "tags": [], "channel": "chat" })
                .to_string(),
            NAMES_NOTHING,
        ),
        (
            "duplicate",
            "POST",
            "/v1/orgs/local/cards".to_owned(),
            json!({ "id": CARD, "title": "Again", "board": "fo", "tags": [] }).to_string(),
            "Send nothing where the card holds what was asked already, as its card view shows; where the command makes a thing of an id that exists, make a new id of your own for it, and where it names one thing twice, name it once, and send it again under a new key.",
        ),
    ]
}

/// The requests that name the tag `paused`, of a create and of a mark of the card 1, and one that resumes that card, which nobody paused, each meeting one refusal.
fn pausing() -> Vec<Met> {
    let cards = "/v1/orgs/local/cards";
    let to = |command: &str| format!("{cards}/{CARD}/{command}");
    let create = json!({ "id": OTHER, "title": "Later", "board": "fo", "tags": ["paused"] });
    let mark = json!({ "tag": "paused" }).to_string();
    let none = json!({}).to_string();
    vec![
        (
            "reserved_tag",
            "POST",
            cards.to_owned(),
            create.to_string(),
            RESERVED_TAG,
        ),
        ("reserved_tag", "POST", to("tag"), mark, RESERVED_TAG),
        ("not_paused", "POST", to("resume"), none, NOT_PAUSED),
    ]
}

/// The requests of a command sent to the card 1, or to a card that no one created, that each meet one refusal.
fn sent() -> Vec<Met> {
    let to = |command: &str| format!("/v1/orgs/local/cards/{CARD}/{command}");
    let comment = |body: &str| {
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": body }).to_string()
    };
    let ask = "00000000-0000-4000-8000-0000000000a5";
    vec![
        (
            "no_card",
            "POST",
            format!("/v1/orgs/local/cards/{OTHER}/comment"),
            comment("Words."),
            "Name a card that the board holds, by its id or its key, and send the command again under a new key: the command `create` makes a card.",
        ),
        (
            "empty_words",
            "POST",
            to("comment"),
            comment(" "),
            "Give the words that the refusal names, and send the command again under a new key.",
        ),
        (
            "no_comment",
            "POST",
            to("edit-comment"),
            comment("Words."),
            "Name a comment that the card holds, by an id that its card view lists under `comments`, and send the command again under a new key.",
        ),
        (
            "no_tag",
            "POST",
            to("untag"),
            json!({ "tag": "plain" }).to_string(),
            "Send nothing, or name under a new key a tag that the card carries, by an id that its card view lists under `tags`.",
        ),
        (
            "person_only",
            "POST",
            to("check"),
            check("signoff", "passed"),
            A_PERSON,
        ),
        (
            "person_only",
            "POST",
            to("tag"),
            json!({ "tag": "channel-night" }).to_string(),
            A_PERSON,
        ),
        (
            "never_waivable",
            "POST",
            to("check"),
            check("ci", "not_needed"),
            "Send nothing: no one waives the check or says that it is not needed, and it settles as its own runs say.",
        ),
        (
            "no_ask",
            "POST",
            to("withdraw-ask"),
            json!({ "ask": "00000000-0000-4000-8000-0000000000a6", "reason": "Asked twice." })
                .to_string(),
            "Name an ask that the card holds, by an id that its card view lists under `asks`, and send the command again under a new key.",
        ),
        (
            "already_settled",
            "POST",
            to("withdraw-ask"),
            json!({ "ask": ask, "reason": "Asked twice." }).to_string(),
            "Send nothing: the ask is settled, as its card view shows under `asks`.",
        ),
        (
            "not_yours",
            "POST",
            to("confirm-shown"),
            json!({ "ask": ask, "where": "laptop" }).to_string(),
            "Leave it to whom the refusal's sentence names: the same command from this caller is refused again.",
        ),
    ]
}

/// The request that names a tag by a text that is no slug, which is no request of the endpoint's, and meets `bad_request`.
fn misnamed_tag() -> Vec<Met> {
    vec![(
        "bad_request",
        "POST",
        format!("/v1/orgs/local/cards/{CARD}/tag"),
        json!({ "tag": "channel:night" }).to_string(),
        "Send the arguments of `tag` as JSON, as the contract `contracts/commands.json` states them.",
    )]
}

/// The request of a comment to the card 1 whose body is a token of GitHub's, made up and put together here, so that this file holds no text of the form of a key; it meets `leak`.
fn leak() -> Vec<Met> {
    let token = ["gh", "p_", &"MadeUpForATest".repeat(3)].concat();
    vec![(
        "leak",
        "POST",
        format!("/v1/orgs/local/cards/{CARD}/comment"),
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": token }).to_string(),
        "Write it again without it: say which credential it is and where it is kept, never its characters. An example is written as its beginning and `…`. If anybody else saw it, end the key where it was made. Then send the command again; the command's own key may be the same, unless the credential stands in that key.",
    )]
}

/// The request of an edit of the card 1, which the policy's reporter may not send, and meets `not_permitted`.
fn not_permitted() -> Vec<Met> {
    vec![(
        "not_permitted",
        "POST",
        format!("/v1/orgs/local/cards/{CARD}/edit"),
        json!({ "title": "Export the whole log" }).to_string(),
        "Leave it to a person whom the policy in force lists, in its people file, in a role that holds the `permission` that the refusal's `details` name, as an `owner` holds each and an `engineer` most, or to a person who holds `admin` at the organisation; once the policy lists this caller so, send the command again under a new key, but for an act that is a person's own, which no such listing lets a laptop take. Where `ask` in the `details` is empty, no role would allow it to this caller: leave it.",
    )]
}

/// The request that gives the card 1 to an actor whom the policy does not list, and meets `not_an_owner`.
fn unlisted_owner() -> Vec<Met> {
    vec![(
        "not_an_owner",
        "POST",
        format!("/v1/orgs/local/cards/{CARD}/set-owner"),
        json!({ "owner": "00000000-0000-4000-8000-0000000000d1" }).to_string(),
        "Name a person whom the policy in force lists as an `owner`, an `engineer` or a `reporter`, or who holds `admin` at the organisation, and send the command again under a new key.",
    )]
}

/// The request of a comment to the card 1, which stands past its first revision, that expects that revision, and meets `stale`.
fn stale() -> Vec<Met> {
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    vec![(
        "stale",
        "POST",
        format!("/v1/orgs/local/cards/{CARD}/comment?{EXPECT}=1"),
        comment.to_string(),
        "Read the card again and decide on it as it stands; send what is still wanted under a new key, expecting the revision that its card view now shows.",
    )]
}

/// The arguments of a `check` that sets the check `name` of the card to `state`.
fn check(name: &str, state: &str) -> String {
    json!({ "check": name, "subject": "card", "state": state }).to_string()
}

/// The arguments of the question that the first owner's laptop asks the card's reporter.
fn ask() -> String {
    json!({
        "ask": "00000000-0000-4000-8000-0000000000a5",
        "kind": "question",
        "to": "reporter",
        "question": "Does the export keep the policy column?",
        "options": [],
        "need": "missing_context",
    })
    .to_string()
}

/// The arguments of that question's withdrawal.
fn withdrawal() -> String {
    json!({ "ask": "00000000-0000-4000-8000-0000000000a5", "reason": "Asked in error." })
        .to_string()
}

/// Returns the code of a refusal's `answer`, and its fix.
fn code_and_fix(answer: &Value) -> (String, String) {
    (
        code(answer),
        answer["fix"].as_str().unwrap_or_default().to_owned(),
    )
}
