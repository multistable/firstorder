// SPDX-License-Identifier: Apache-2.0
//! The card commands, as the command line reads their words and prints what a stand-in server answers. HTTP itself is held by the host's tests.

mod asks;
mod itself;
mod marks;
mod refused;
mod sent;
mod split;
mod words;

use client::testing::{Answering, response};
use client::{Filed, Reach, Stop, found};
use firstorder_cli::{COMMANDS, Command, Program, takes};
use serde_json::{Value, json};
use wire::board::Committed;
use wire::{Code, Effect, Envelope, Level, Sample};

use firstorder_cli::testing::{
    answered_json, describe_action, next_lines, program, shell_words, words,
};

/// Returns the server that answers `answers`, in their order, each body with `usage` as what the client says where it is no envelope.
fn recording(answers: Vec<Result<Vec<u8>, Box<Stop>>>) -> Answering {
    let answers = answers.into_iter().map(|answer| answer.map(response));
    Answering::new(answers.collect())
}

/// Returns what the transport says of a call that nothing answered: `away`, with its fix.
fn nothing_answered() -> Stop {
    Stop::new(
        Code::Away,
        "Nothing answered.",
        "Send it again under the same key.",
    )
}

/// Returns the server's envelope that answers `result`.
fn answering<R: serde::Serialize>(result: R) -> Vec<u8> {
    serde_json::to_vec(&Envelope::answered("card", result, Vec::new())).unwrap()
}

/// Runs the words of `line` against `server`, with keys that make `k1`, and returns the exit status and the line printed, read as JSON. The tests of help and of the reader of words, beside this file, run their lines by it too.
pub(super) fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// Holds that each of `lines`, a line that sends a command to the card `ABC-1`, sends what it says, by one call, and prints it. Beside a line stand the board's command that it sends, the key and the revision that go with it, and the arguments that it prints. Each line runs against a server of its own, which answers what a command committed; it exits 0, offers `card show` of the card first, and says back no word of a card, each of which holds `Secret`.
fn assert_sends<L: AsRef<str>>(
    lines: impl IntoIterator<Item = (L, Value, (&'static str, Value), Value)>,
) {
    for (line, command, (key, expect), args) in lines {
        let line = line.as_ref();
        let server = recording(vec![Ok(answering(Committed::sample()))]);

        let (exit, said) = answered(line, &server);

        let call = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [call], "{line}");
        assert_eq!((exit, &said["args"]), (0, &args), "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
}

/// The sentence that refuses a key that is none, whose fix is [`ANOTHER_KEY`].
const NO_KEY: &str = "A command's key is 1 to 255 characters of visible ASCII, from `!` to `~`.";

/// What to do about a key that is none.
const ANOTHER_KEY: &str =
    "Give `--key` a key that an earlier run printed, or leave it out to make a new one.";

/// The roles that a card may be moved to, in the order of the board's columns.
const ROLES: [&str; 9] = [
    "intake",
    "waiting_for_yes",
    "waiting_to_start",
    "working",
    "needs_person",
    "awaiting_signoff",
    "landing",
    "done",
    "dropped",
];

/// What a line that is refused before any call prints of its refusal, each part whole.
#[derive(Clone)]
struct RefusedLine {
    /// The status that it exits with, and the refusal's code.
    status: (u8, &'static str),
    /// The refusal's sentence.
    message: String,
    /// The facts of the refusal; null where it gives none.
    details: Value,
    /// What to do about it.
    fix: String,
    /// The arguments printed; null where the line's form does not take it, and so prints none.
    args: Value,
}

impl RefusedLine {
    /// Returns a line refused with the exit status and the code of `status`, by the sentence `message` and with `fix`, with no details and no argument printed.
    fn new(status: (u8, &'static str), message: &str, fix: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
            details: Value::Null,
            fix: fix.to_owned(),
            args: Value::Null,
        }
    }

    /// Returns a line whose form does not take the value of `flag`, which `command` takes written `how`, as a caller finds one `found`, a clause of the fix with its comma, or nothing.
    fn unwritten(command: &str, flag: &str, how: &str, found: &str) -> Self {
        let message = format!("This line gives `{flag}` a value that is not written `{how}`.");
        let fix = format!("Give `{command}` each `{flag}` written `{how}`{found}.");
        Self::new((2, "usage"), &message, &fix).detailing(json!({"argument": flag, "written": how}))
    }

    /// Returns this line with `details` as the facts of its refusal.
    fn detailing(self, details: Value) -> Self {
        Self { details, ..self }
    }

    /// Returns this line with `args` as the arguments that it prints.
    fn printing(self, args: Value) -> Self {
        Self { args, ..self }
    }
}

/// Holds that each of `lines`, written as a caller types it in a shell, is refused before any call, as what stands beside it says, each part whole. Each offers `describe` alone, since no repeat mends it, and says back no value that may be a secret, each of which holds `s3cret` or `Secret`.
fn assert_refused_before_any_call<L: AsRef<str>>(
    lines: impl IntoIterator<Item = (L, RefusedLine)>,
) {
    for (line, refused) in lines {
        let line = line.as_ref();
        let server = recording(Vec::new());
        let program = Program {
            transport: &server,
            ..program()
        };

        let given = shell_words(line).unwrap();
        let (exit, said) = answered_json(&program, &given, std::io::empty()).unwrap();

        assert_eq!(server.calls(), Vec::<Value>::new(), "{line}");
        let error = &said["error"];
        let (status, code) = refused.status;
        assert_eq!((exit, &error["code"]), (status, &json!(code)), "{line}");
        assert_eq!(error["message"], refused.message, "{line}");
        assert_eq!(error["details"], refused.details, "{line}");
        assert_eq!(said["fix"], refused.fix, "{line}");
        assert_eq!(said["args"], refused.args, "{line}");
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line}");
        for secret in ["s3cret", "Secret"] {
            assert!(!said.to_string().contains(secret), "{line}: {said}");
        }
    }
}

/// `card create` creates the card whose id its key makes, under that key, by one call, and prints what the create wrote, whole, as the server wrote it, with its id and its key.
///
/// Scenario: `card create Flaky` runs with a new key `k1`, against a server that answers the create with what a command committed of the samples, with a field `newer` that a newer server wrote.
///
/// Expected behavior:
/// - the one call creates the card of the id that `k1` makes, titled `Flaky`, on no board named, under `k1`;
/// - the line printed is what the create wrote, `newer` with it, with the card's id and `k1` as its arguments, and `card show` of it to run first, then `card move`; exit 0.
#[test]
fn card_create_creates_the_card_of_its_key_and_prints_it() {
    let mut committed = serde_json::to_value(Committed::sample()).unwrap();
    committed["newer"] = json!({"what": "a field of a newer server"});
    let server = recording(vec![Ok(answering(committed.clone()))]);
    let card = "8606a6b6-44e6-8a90-b72b-d0ff8958d04a";

    let (exit, said) = answered("card create Flaky", &server);

    let created = json!({"create": {"id": card, "title": "Flaky", "tags": []}, "key": "k1"});
    assert_eq!(server.calls(), [created]);
    assert_eq!(exit, 0);
    assert_eq!(said["ok"], true);
    assert_eq!(said["command"], "firstorder card create");
    assert_eq!(said["args"], json!({"card": card, "key": "k1"}));
    assert_eq!(said["result"], committed);
    assert_eq!(
        next_lines(&said),
        [
            format!("firstorder card show {card}"),
            format!("firstorder card move {card} <role>")
        ]
    );
}

/// The same line sent again under the key that a run printed is the same command, byte for byte, and another key makes another.
///
/// Scenario: `card create Flaky --key k9` runs twice, and then with `--key k8`; and `card link` of a card to a pull runs under `k9` twice.
///
/// Expected behavior:
/// - the two creates under `k9` are the same command, under the same key;
/// - the create under `k8` names another card;
/// - the two links under `k9` are the same command.
#[test]
fn the_same_line_under_the_same_key_is_the_same_command() {
    let server = recording((0..5).map(|_| Ok(answering(Committed::sample()))).collect());
    let create = "card create Flaky --key k9";
    let linking = "card link ABC-1 --kind pull --address multistable/firstorder#12 --key k9";

    for line in [
        create,
        create,
        "card create Flaky --key k8",
        linking,
        linking,
    ] {
        answered(line, &server);
    }

    let calls = server.calls();
    let creates: Vec<&Value> = calls
        .iter()
        .filter(|call| call.get("create").is_some())
        .collect();
    let links: Vec<&Value> = calls
        .iter()
        .filter(|call| call.get("command").is_some())
        .collect();
    assert_eq!(creates.len(), 3);
    assert_eq!(creates[0].to_string(), creates[1].to_string());
    assert_ne!(creates[0]["create"]["id"], creates[2]["create"]["id"]);
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].to_string(), links[1].to_string());
}

/// A line whose words do not read is refused before any call: a role, a revision expected and an id that are none are each a wrong line, `usage`, and a key that is none is `bad_key`; and its fix says where to find what the line should give.
///
/// Scenario: `card move ABC-1 sideways`, `card move ABC-1 working --key café`, `card show` with no card, `card link ABC-1 --kind pull` with no target, `card move` expecting the revision 0, `card link` expecting `+2`, `card move` citing the comment `7`, and `card link ABC-1` to the card `7`, each run against a server that answers nothing.
///
/// Expected behavior:
/// - the key is refused `bad_key`, exit 6, and prints the line's arguments, the key among them; each other line is `usage`, exit 2, with the facts of its refusal, and prints none;
/// - the role's fix sends to the roles, which the facts give; the card's and the target's say what to give; the key's says to give `--key` a key that an earlier run printed; each revision's says that it is a whole number from 1, and the comment's and the other card's that each is a UUID, and which part of which card's view gives it;
/// - each offers `describe` alone, and none the same line, which no repeat mends;
/// - no call is made.
#[test]
fn a_line_whose_words_do_not_read_is_refused_before_any_call() {
    let usage = |message, fix| RefusedLine::new((2, "usage"), message, fix);
    let revision = |command| {
        let found = ", as `card show` of the card gives it under `revision`";
        RefusedLine::unwritten(command, "--expect", "a whole number from 1", found)
    };
    let id = |command, flag, found| RefusedLine::unwritten(command, flag, "a UUID", found);

    assert_refused_before_any_call([
        (
            "card move ABC-1 sideways",
            usage(
                "This line gives `role` a value that `card move` does not take for it.",
                "Give `card move` one of the values of `role` that the refusal's details list under `valid`.",
            )
            .detailing(json!({"argument": "role", "valid": ROLES})),
        ),
        (
            "card move ABC-1 working --key café",
            RefusedLine::new((6, "bad_key"), NO_KEY, ANOTHER_KEY)
                .printing(json!({"card": "ABC-1", "to": "working", "key": "café"})),
        ),
        (
            "card show",
            usage(
                "This line gives `card show` 0 words by place, a number that it does not take.",
                "Give `card show` and one card.",
            )
            .detailing(json!({"places": 0})),
        ),
        (
            "card link ABC-1 --kind pull",
            usage(
                "This line gives `card link` neither `--card` nor `--address`, and it takes one of them.",
                "Give `card link` either `--card` or `--address`, with its value, and not both.",
            )
            .detailing(json!({"flags": ["--card", "--address"]})),
        ),
        ("card move ABC-1 working --expect 0", revision("card move")),
        (
            "card link ABC-1 --kind pull --address example/widgets#12 --expect +2",
            revision("card link"),
        ),
        (
            "card move ABC-1 done --cites 7",
            id("card move", "--cites", ", as `card show` of the card gives it under `comments`"),
        ),
        (
            "card link ABC-1 --kind duplicate --card 7",
            id("card link", "--card", ", as `card show` of the card to link to gives it under `id`"),
        ),
    ]);
}

/// An answer that is no envelope, as a proxy's page, is refused as the client says of it, and none of it is printed.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that answers a page of HTML, of which the client says `usage`.
///
/// Expected behavior:
/// - the command prints the client's `usage`, its sentence and its fix, exit 2, with `describe` alone to run next;
/// - it prints the line's arguments and the run's key, and no word of the page.
#[test]
fn an_answer_that_is_no_envelope_is_refused_as_the_client_says() {
    let server = recording(vec![Ok(b"<html>Planned works</html>".to_vec())]);

    let (exit, said) = answered("card move ABC-1 working", &server);

    let refused = (&said["error"]["code"], &said["error"]["message"]);
    assert_eq!(refused, (&json!("usage"), &json!("No envelope.")));
    assert_eq!((exit, &said["fix"]), (2, &json!("Mend the address.")));
    assert_eq!(next_lines(&said), ["firstorder describe"]);
    let args = json!({"card": "ABC-1", "to": "working", "key": "k1"});
    assert_eq!(said["args"], args);
    assert!(!said.to_string().contains("Planned works"), "{said}");
}

/// A refusal is printed whole, a field that a newer server wrote inside it too, with the same line under its key to run first where trying again may help.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that nothing answered, and then against one that refuses it `no_such_move`, with a field `since` inside its error that this program does not know.
///
/// Expected behavior:
/// - the first is the transport's `away`, its sentence and its fix, exit 7, with `card move ABC-1 working --key k1` and then `describe` to run next;
/// - the second is the server's refusal, its sentence, `since` and its fix, exit 4, with `card show ABC-1` and then `describe` to run next, since its fix sends the caller to the card.
#[test]
fn a_refusal_is_printed_whole_with_the_line_to_run_again() {
    let refused = json!({
        "ok": false,
        "command": "move",
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [],
    });
    let server = recording(vec![
        Err(Box::new(nothing_answered())),
        Ok(serde_json::to_vec(&refused).unwrap()),
    ]);
    let again = json!({
        "command": "firstorder card move ABC-1 working --key k1",
        "description": "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    });
    let show = json!({
        "command": "firstorder card show ABC-1",
        "description": "Give the card named after these words, by its id or its key, as the server answers it.",
    });
    let args = json!({"card": "ABC-1", "to": "working", "key": "k1"});

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "away", "class": "transient", "message": "Nothing answered.", "retryable": true},
        "fix": "Send it again under the same key.",
        "next_actions": [again, describe_action()],
    });
    assert_eq!((exit, said), (7, expected));

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [show, describe_action()],
    });
    assert_eq!((exit, said), (4, expected));
}

/// `card move` and `card link` send the revision of the card that `--expect` names, print it among their arguments, and offer it again in the line to run again.
///
/// Scenario: `card move ABC-1 working --expect 3 --key k5` and then `card link ABC-1 --kind pull --address example/widgets#12 --expect 3`, under a new key `k1`, run against a server that nothing answered.
///
/// Expected behavior:
/// - each call expects the revision 3, and each line prints `expect` 3 among its arguments;
/// - each is `away`, exit 7, and its first next action is the same line: the move's with `--expect 3 --key k5`, the link's with `--expect 3 --key k1`.
#[test]
fn move_and_link_send_the_revision_that_they_expect() {
    let away = || Box::new(nothing_answered());
    let server = recording(vec![Err(away()), Err(away())]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["error"]["code"], "away");
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 7);
    assert_eq!(linked.1["error"]["code"], "away");
    assert_eq!(linked.1["args"]["expect"], 3);
    assert_eq!(
        first(&linked.1),
        "firstorder card link ABC-1 --kind pull --address example/widgets#12 --expect 3 --key k1"
    );
}

/// A fix that says how to write the credentials file quotes a line that the program takes as it is written.
///
/// Scenario: the server is found with no variable, and no credentials file where the environment names no folder, none at a path, and one that is not read; the line that each fix quotes after `firstorder` is handed to `takes`.
///
/// Expected behavior:
/// - each fix quotes the line of `up`, and the program takes it.
#[test]
fn a_fix_that_writes_the_credentials_file_quotes_a_line_that_the_program_takes() {
    let path = "/home/ada/.config/firstorder/credentials.toml";
    let refused = [
        found(None, None, || Filed::Missing(None)),
        found(None, None, || Filed::Missing(Some(path.to_owned()))),
        found(None, None, || Filed::Unread {
            path: Reach::Reached(path.to_owned()),
            why: "it is a folder.".to_owned(),
        }),
    ];

    for found in refused {
        let fix = found.unwrap_err().fix.unwrap();
        let quoted = fix
            .split('`')
            .find_map(|span| span.strip_prefix("firstorder "));

        assert_eq!(quoted, Some("up"), "{fix}");
        assert!(takes(&words("up")), "{fix}");
    }
}

/// Returns the first next action of the line that `said` printed.
fn first(said: &Value) -> &str {
    said["next_actions"][0]["command"].as_str().unwrap()
}

/// A `card create` run with no `--key` that nothing answered offers to run first the same line under the key that the run made and printed, its board as typed and its words as placeholders, since no line that the program writes holds a card's words.
///
/// Scenario: `card create Flaky --body Words --board <board>` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card create <title> --body <body> --board <board> --key k1`.
#[test]
fn a_create_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let board = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        &format!("card create Flaky --body Words --board {board}"),
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        format!("firstorder card create <title> --body <body> --board {board} --key k1")
    );
}

/// A title that opens with `--` is read as a flag, so `card create` refuses it before any call, and its refusal and what it says of itself name the way to give one: by an edit of the card made with another title.
///
/// Scenario: `card create` is given the one word `--force is ignored`, and then `card edit ABC-1` the same word after `--title`, by a program whose server keeps each call that it is given; and `card create` is described.
///
/// Expected behavior:
/// - the create is refused `usage`, exit 2, as a flag that it does not take, with a fix that, whole, names its flags and then `card edit --title`, and calls nothing;
/// - the edit sends the title whole, by the one call;
/// - what `describe` says of `card create` holds that such a title is refused, and `card edit --title`.
#[test]
fn a_title_that_opens_with_two_dashes_is_given_by_an_edit() {
    let title = "--force is ignored";
    let server = recording(vec![Ok(answering(Committed::sample()))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let given = |line: &str| {
        let mut line = words(line);
        line.push(title.into());
        answered_json(&program, &line, std::io::empty()).unwrap()
    };

    let (refused, created) = given("card create");
    let before = server.calls().len();
    let (edited, _) = given("card edit ABC-1 --title");
    let (_, described) = answered("describe card create", &server);

    assert_eq!(
        (refused, &created["error"]["code"]),
        (2, &json!("usage")),
        "{created}"
    );
    assert_eq!(created["error"]["details"]["flag"], "--force");
    assert_eq!(
        created["fix"],
        "Give `card create` no flag but `--body`, `--board` or `--key`; give a title that opens with `--` by `card edit --title`, once the card is created with another."
    );
    assert_eq!(before, 0);
    assert_eq!(edited, 0);
    let calls = server.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["command"]["args"], json!({ "title": title }));
    let says = described["result"]["command"]["says"].as_str().unwrap();
    assert!(
        says.contains("opens with `--`") && says.contains("`card edit --title`"),
        "{says}"
    );
}

/// A `card link` run with no `--key` that nothing answered offers to run first the same line, its words as typed, under the key that the run made and printed.
///
/// Scenario: `card link ABC-1 --kind pull --address multistable/firstorder#12` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1`.
#[test]
fn a_link_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        "card link ABC-1 --kind pull --address multistable/firstorder#12",
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        "firstorder card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1"
    );
}

/// Each command that changes a card declares that it writes, and destroys nothing, since a later command can add again what it takes away; and that it reaches nothing outside the program's own. Those of the marks on a card, but `card link`, of its asks and of its pieces are met first by one person on a real repository.
///
/// Scenario: each command of the list whose words open with `card`, but `card show`, is read for what its entry declares.
///
/// Expected behavior:
/// - each declares that it writes, and that it reaches nothing outside;
/// - `card tag`, `card untag`, `card unlink`, `card ask`, `card withdraw-ask`, `card answer` and `card split` are among them, each of the level 1.
#[test]
fn a_command_that_changes_a_card_declares_that_it_writes_and_reaches_nothing_outside() {
    let changing: Vec<&Command> = COMMANDS
        .iter()
        .filter(|command| command.words.starts_with("card ") && command.words != "card show")
        .collect();

    for command in &changing {
        let declared = (command.effect, command.external);
        assert_eq!(declared, (Effect::Writes, false), "{}", command.words);
    }
    for words in [
        "card tag",
        "card untag",
        "card unlink",
        "card ask",
        "card withdraw-ask",
        "card answer",
        "card split",
    ] {
        let command = changing.iter().find(|command| command.words == words);
        let level = command.map(|command| command.level);
        assert_eq!(level, Some(Level::One), "{words}");
    }
}
