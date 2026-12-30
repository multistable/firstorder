// SPDX-License-Identifier: Apache-2.0
//! `org invite` as the command line reads its words, and what it says to do with the file that it answers.

use firstorder_cli::testing::describe_action;
use serde_json::json;

use super::{ADDRESS, Notes, answered};

/// `org invite` hands the part the organisation, the new file and the member's address, or none for the first admin, and answers whom it invited, where the code is and when it ends; and it says to hand the file to them, and to run the same line with another file only where that one is lost, since that ends the code in it.
///
/// Scenario: `org invite acme` is run with the file `code`; and then with `--member` and Ada's address too.
///
/// Expected behavior:
/// - each exits 0, and answers what the part gave, the organisation, the member, their address, the file and the end, and nothing else;
/// - each offers one line: its own, with a placeholder for the new file and one for the database, each described, and a sentence that names the file, whom to hand it to and when its code ends;
/// - the part was asked for the first admin, and then for the member at that address, each with the file.
#[test]
fn org_invite_hands_on_whom_it_invites_and_says_what_to_do_with_the_file() {
    let notes = Notes::default();
    let lines = [
        "org invite acme --code code",
        "org invite acme --code code --member ada@example.com",
    ];
    let again = [
        "firstorder org invite acme --database <database> --code <file>",
        "firstorder org invite acme --member ada@example.com --database <database> --code <file>",
    ];

    for (line, again) in lines.into_iter().zip(again) {
        let (exit, said) = answered(line, &notes);

        assert_eq!(exit, 0, "{said}");
        assert_eq!(
            said["result"],
            json!({
                "organisation": "acme",
                "member": "00000000-0000-0000-0000-000000000003",
                "address": "ada@localhost",
                "file": "code",
                "ends": "2026-12-19T08:00:00Z",
            })
        );
        assert_eq!(
            said["next_actions"],
            json!([{
                "command": again,
                "description": "Hand the file `code` to ada@localhost by a way of your own: its code lets them sign in for the first time until 2026-12-19T08:00:00Z; and run this line only where the file is lost, since it makes a new code and the one in that file is refused from then on.",
                "params": {
                    "database": {"description": "The database that was given before."},
                    "file": {"description": "A new file for the new code."},
                },
            }])
        );
    }
    assert_eq!(
        *notes.asked.borrow(),
        [
            format!("{ADDRESS}: acme None code"),
            format!(r#"{ADDRESS}: acme Some("ada@example.com") code"#),
        ]
    );
}

/// A line whose organisation or whose member is not written as one, or that names no file for the code, is refused before the part is asked.
///
/// Scenario: `org invite` is run with the id `Acme`; with `--member` of `ada`; with no `--code`; and with no id.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the fact of what is wrong, and offers `describe` last;
/// - the part is asked nothing.
#[test]
fn org_invite_refuses_a_line_that_is_not_written_as_it_must_be() {
    let notes = Notes::default();

    for (line, key, what) in [
        ("org invite Acme --code code", "argument", json!("id")),
        (
            "org invite acme --code code --member ada",
            "argument",
            json!("--member"),
        ),
        ("org invite acme", "flag", json!("--code")),
        ("org invite --code code", "places", json!(0)),
    ] {
        let (exit, said) = answered(line, &notes);

        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["details"][key]),
            (2, &json!("usage"), &what),
            "{line}: {said}"
        );
        let offered = said["next_actions"].as_array().unwrap();
        assert_eq!(offered.last(), Some(&describe_action()), "{line}");
    }
    assert!(notes.asked.borrow().is_empty());
}
