// SPDX-License-Identifier: Apache-2.0
//! One command told whole, by `describe` with its words or by `--help` after them, as a caller meets it. That the two are the same line for each command is held by the census.

use client::testing::Answering;
use firstorder_cli::{Program, takes};
use serde_json::{Value, json};

use firstorder_cli::testing::{self, program, words};

/// Answers the words of `line`, which follow the program's name, as the program would with `transport`: the line read as JSON, and the status to exit with.
fn answered(line: &str, transport: &Answering) -> (Value, u8) {
    let program = Program {
        transport,
        ..program()
    };
    let (exit, text) = testing::answered(&program, line, std::io::empty()).unwrap();
    (serde_json::from_str(&text).unwrap(), exit)
}

/// `describe` with a command's words says that command whole, beside what it says of the program, and offers its group's listing.
///
/// Scenario: `describe card move` and `describe serve` are answered.
///
/// Expected behavior:
/// - each exits 0, says the command asked about under `args`, and says the program's name as `describe` alone does;
/// - `card move` holds its words, its card and its role by place, each by the name that an answer prints it under, its flags, of which a line may leave out each, its effect `writes`, and its first example as a whole line; it offers `firstorder card` alone;
/// - `serve`, which stands beside the groups, offers nothing.
#[test]
fn describe_with_a_commands_words_says_it_whole() {
    let server = Answering::new(Vec::new());

    let (moved, exit) = answered("describe card move", &server);
    let (alone, _) = answered("describe serve", &server);

    assert_eq!(exit, 0);
    assert_eq!(moved["command"], "firstorder describe");
    assert_eq!(moved["args"], json!({"command": "card move"}));
    assert_eq!(moved["result"]["name"], "firstorder");
    let command = &moved["result"]["command"];
    let names = |key: &str| -> Vec<&Value> {
        let parts = command[key].as_array().unwrap().iter();
        parts.map(|part| &part["name"]).collect()
    };
    assert_eq!(command["words"], "card move");
    assert_eq!(names("places"), ["card", "to"]);
    assert_eq!(names("flags"), ["--cites", "--expect", "--key"]);
    assert_eq!(command["flags"][0]["required"], false);
    assert_eq!(command["effect"], "writes");
    assert_eq!(command["examples"][0], "firstorder card move ABC-1 working");
    assert_eq!(testing::next_lines(&moved), ["firstorder card"]);
    assert_eq!(alone["result"]["command"]["words"], "serve");
    assert_eq!(alone["next_actions"], json!([]));
}

/// A refusal's `argument` finds the place that it is about in what `describe` says of the command: the one whose `what` it is, else whose `name`.
///
/// Scenario: `card move ABC-1 nowhere`, whose role is none, and `dev read nowhere`, whose pull is not written as one, are answered, and `card move` and `dev read` are described.
///
/// Expected behavior:
/// - the first is refused for the argument `role`, which is the `what` of the place `to`; and the place `card` holds no `what`, since its name says what it names;
/// - the second is refused for the argument `pull`, which is the `name` of its one place, and that place holds no `what`.
#[test]
fn a_refusals_argument_finds_its_place() {
    let server = Answering::new(Vec::new());
    let refused = |line: &str| {
        let (said, _) = answered(line, &server);
        said["error"]["details"]["argument"].clone()
    };
    let places = |line: &str| {
        let (said, _) = answered(line, &server);
        said["result"]["command"]["places"].clone()
    };

    let moved = places("describe card move");
    let read = places("describe dev read");

    assert_eq!(refused("card move ABC-1 nowhere"), "role");
    assert_eq!(
        (&moved[1]["name"], &moved[1]["what"]),
        (&json!("to"), &json!("role"))
    );
    assert_eq!(
        (&moved[0]["name"], moved[0].get("what")),
        (&json!("card"), None)
    );
    assert_eq!(refused("dev read nowhere"), "pull");
    assert_eq!(
        (&read[0]["name"], read[0].get("what")),
        (&json!("pull"), None)
    );
}

/// Words after `describe` that name no one command are refused before it runs, and are no line that the program takes: a group's are said to be a group's, and any other gives the closest commands.
///
/// Scenario: `describe card`, a group, then `describe crad shwo` and `describe card show ABC-1` are answered.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, for `describe`, and is not taken;
/// - `card` is said to be a group, under `group` in the details, and `firstorder card` is offered first;
/// - the other two give `card show` first under `closest`, and offer the program's listing first, never the guess.
#[test]
fn words_that_name_no_one_command_are_refused_by_describe() {
    let server = Answering::new(Vec::new());

    for (line, listing) in [
        ("describe card", "firstorder card"),
        ("describe crad shwo", "firstorder"),
        ("describe card show ABC-1", "firstorder"),
    ] {
        let (said, exit) = answered(line, &server);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(said["command"], "firstorder describe", "{line}");
        assert!(!takes(&words(line)), "{line}");
        assert_eq!(
            testing::next_lines(&said),
            [listing, "firstorder describe"],
            "{line}"
        );
        let details = &said["error"]["details"];
        if line == "describe card" {
            assert_eq!(details, &json!({"group": "card"}));
            let message = said["error"]["message"].as_str().unwrap();
            assert!(message.starts_with("`card` is a group"), "{message}");
        } else {
            assert_eq!(details["closest"][0], "card show", "{line}");
        }
    }
}

/// `--help` runs nothing: a line that would send a command to the server, or that its form would refuse, is told and not run.
///
/// Scenario: `card move ABC-1 done --help`, whose line without `--help` is whole; `card show --help`, which gives no card; `card show --nosuch --help`, with a flag that it does not take; and `dev cases --help`, which takes nothing, are each answered by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - each exits 0 and says its command whole, and is a line that the program takes;
/// - the server is never called.
#[test]
fn help_tells_a_command_and_never_runs_it() {
    let server = Answering::new(Vec::new());

    for (line, command) in [
        ("card move ABC-1 done --help", "card move"),
        ("card show --help", "card show"),
        ("card show --nosuch --help", "card show"),
        ("dev cases --help", "dev cases"),
    ] {
        let (said, exit) = answered(line, &server);

        assert_eq!(exit, 0, "{line}");
        assert_eq!(said["result"]["command"]["words"], command, "{line}");
        assert!(takes(&words(line)), "{line}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// `--help` after a flag that takes a value is that value, and asks for nothing: the command runs with it.
///
/// Scenario: `card show ABC-1 --help` and then `card create --title --help` are answered by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - the first calls nothing;
/// - the second calls the server once, for `card create`.
#[test]
fn help_as_a_flags_value_is_the_value() {
    let server = Answering::new(Vec::new());

    answered("card show ABC-1 --help", &server);
    assert_eq!(server.calls().len(), 0);
    let (said, _) = answered("card create --title --help", &server);

    assert_eq!(said["command"], "firstorder card create");
    assert_eq!(server.calls().len(), 1);
}

/// `--help` with no command's words, or after a group's, answers the listing that the line without it answers.
///
/// Scenario: the line of no word, `card` and `card --detail full` are each answered as they are and with `--help` after them.
///
/// Expected behavior:
/// - each pair is the same answer, and each line with `--help` is one that the program takes.
#[test]
fn help_of_a_group_is_its_listing() {
    let server = Answering::new(Vec::new());

    for line in ["", "card", "card --detail full"] {
        let help = format!("{line} --help");

        assert_eq!(answered(&help, &server), answered(line, &server), "{line}");
        assert!(takes(&words(&help)), "{line}");
    }
}

/// `--help` with a group's words, or with none, answers the listing whatever else the line gives from its first flag on; but after `--detail` it is that flag's value, and a line whose words before the first flag name neither a command nor a group is refused.
///
/// Scenario: `card` with a flag that a listing does not take, alone and with a word after it, `card` with a value that `--detail` does not take, and the program with such a flag and with words after `--help`, are each answered with `--help`; then `card --detail --help`, and `card extra --help`.
///
/// Expected behavior:
/// - each of the first five answers as the group's words alone do, or as no word does, and is a line that the program takes;
/// - the last two are refused `usage`, exit 2, and are not taken: the one for the value of `--detail`, and the other with commands of `card` as the closest.
#[test]
fn help_of_a_group_is_read_before_its_form_refuses() {
    let server = Answering::new(Vec::new());

    for (line, listing) in [
        ("card --nosuch --help", "card"),
        ("card --nosuch extra --help", "card"),
        ("card --detail more --help", "card"),
        ("--nosuch --help", ""),
        ("--help card show", ""),
    ] {
        assert_eq!(
            answered(line, &server),
            answered(listing, &server),
            "{line}"
        );
        assert!(takes(&words(line)), "{line}");
    }
    let (said, exit) = answered("card --detail --help", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(
        said["error"]["details"],
        json!({"argument": "--detail", "valid": ["full"]})
    );
    assert!(!takes(&words("card --detail --help")));

    let (said, exit) = answered("card extra --help", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(
        said["error"]["details"],
        json!({"closest": ["card create", "card show", "card move"]})
    );
    assert!(!takes(&words("card extra --help")));
}

/// A flag close to `--help` that a command does not take, or a listing, is refused with `--help` among the closest, and with a fix that names it beside the flags that the line does take.
///
/// Scenario: `--hlep` is given to `card show`, which takes no flag; to `policy check`, which takes none and a path; to `card create`, which takes four; to `card`, a group; and to the program, with no word.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with `--help` alone under `closest`;
/// - the fix of the first two names `--help` alone, and the second's says how to give a path that opens with `--`; that of `card create` names its four flags and then `--help`; and those of the group and of the program name `--detail` and `--help`.
#[test]
fn a_misspelt_help_finds_it() {
    let server = Answering::new(Vec::new());

    for (line, fix) in [
        ("card show --hlep", "Give `card show` no flag but `--help`."),
        (
            "policy check --hlep",
            "Give `policy check` no flag but `--help`; give a path that opens with `--` as `./--…`.",
        ),
        (
            "card create --hlep",
            "Give `card create` no flag but `--title`, `--body`, `--board`, `--key` or `--help`.",
        ),
        (
            "card --hlep",
            "Give `card` no flag but `--detail` or `--help`.",
        ),
        (
            "--hlep",
            "Give `firstorder` no flag but `--detail` or `--help`.",
        ),
    ] {
        let (said, exit) = answered(line, &server);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(
            said["error"]["details"],
            json!({"flag": "--hlep", "closest": ["--help"]}),
            "{line}"
        );
        assert_eq!(said["fix"], fix, "{line}");
    }
}

/// `--help` joined to a value is refused as given one, and never as a flag that the line does not take: a caller is told to give it alone.
///
/// Scenario: `card show --help=keeper` and `card show --help:keeper`, a command's; `card --help=keeper`, a group's; and `--help=keeper`, the program's, are each answered; then `card show --helps`, a longer name.
///
/// Expected behavior:
/// - each of the first four is refused `usage`, exit 2, with `--help` alone in its details; its message says that `--help` is taken alone, its fix says to give it with no value, and nothing holds `keeper`;
/// - `--helps` is still refused as no flag of `card show`, with `--help` the closest, which its fix names.
#[test]
fn help_joined_to_a_value_is_to_be_given_alone() {
    let server = Answering::new(Vec::new());

    for (line, words) in [
        ("card show --help=keeper", "card show"),
        ("card show --help:keeper", "card show"),
        ("card --help=keeper", "card"),
        ("--help=keeper", "firstorder"),
    ] {
        let (said, exit) = answered(line, &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{line}");
        assert_eq!(
            error["message"],
            format!(
                "This line gives `--help` a value in one word with it, and `{words}` takes it alone."
            ),
            "{line}"
        );
        assert_eq!(error["details"], json!({"flag": "--help"}), "{line}");
        assert_eq!(
            said["fix"],
            format!("Give `{words}` `--help` alone, with no value."),
            "{line}"
        );
        assert!(!said.to_string().contains("keeper"), "{line}: {said}");
    }
    let (longer, _) = answered("card show --helps", &server);
    assert_eq!(
        longer["error"]["details"],
        json!({"flag": "--helps", "closest": ["--help"]})
    );
    assert_eq!(longer["fix"], "Give `card show` no flag but `--help`.");
}
