// SPDX-License-Identifier: Apache-2.0
//! What an answer of `smoke` tells its reader to do before they walk another card, since a real agent is paid for each walk.

use firstorder_cli::testing;
use wire::Code;

use super::server::{CARD, Server, played};
use super::{LINE, failed, walked};

/// An answer that sends its reader to walk again names that walk only after what this one may have left, and after whose turns the pool plays.
///
/// Scenario: an attempt runs, and the end of its turn does not come, as a real agent's does not for a while. One walk has `--within 120`, of which a second is gone when the attempt is heard to run; another is asked to end while it waits for the turn's end, on a server that does not answer its close; and the server of a third is away from then on.
///
/// Expected behavior:
/// - the first fails as `ended`, in 119 seconds of the 120 that the step may take, and names a real agent among the causes; the second fails as `interrupted`, and the third is refused `away`;
/// - before its fix first names another walk, the first says to ask whether the pool plays scripted turns and whether the engine runs, and to walk no card where it runs real agents; each of the others says to read the card's lines, to close the card where it stands open, and to make sure that the pool plays scripted turns;
/// - the next actions of the first read the card's lines, since it closed the card; those of the others close it and read its lines; and the same line is offered to the third alone, after both.
#[test]
fn an_answer_names_another_walk_only_after_what_this_one_left() {
    let running = || played(&["created", "begun", "claimed", "started"]);
    let slow = Server::giving([Vec::new(), running()]);
    let silent = Server::giving([running()]).closing([Code::Away]);
    let leaving = Server::giving([running()]).then_away();

    let (_, _, cut) = walked(&format!("{LINE} --within 120"), &slow, None);
    let (_, _, stopped) = walked(LINE, &silent, Some(2));
    let (_, _, gone) = walked(LINE, &leaving, None);

    assert_eq!(failed(&cut).1, "ended");
    assert_eq!(failed(&stopped).1, "interrupted");
    assert_eq!(gone["error"]["code"], "away");
    let message = cut["error"]["message"].as_str().unwrap();
    for said in ["the 119 seconds", "of the 120", "a real agent"] {
        assert!(message.contains(said), "{said}: {message}");
    }
    let runs = [
        (
            &cut,
            [
                "whether it plays scripted turns",
                "whether the engine runs",
                "walk no card in this organisation",
            ],
            "`--within` more seconds",
        ),
        (
            &stopped,
            [
                "read what this walk left with `feed --card`",
                "close its card where it stands open",
                "make sure that the pool plays scripted turns",
            ],
            "run `smoke` again",
        ),
        (
            &gone,
            [
                "read the card's lines with `feed --card`",
                "close it where it stands open",
                "make sure that the pool plays scripted turns",
            ],
            "run the same line again",
        ),
    ];
    for (answer, firsts, walk) in runs {
        let fix = answer["fix"].as_str().unwrap().to_lowercase();
        let (before, _) = fix.split_once(walk).unwrap();
        for first in firsts {
            assert!(before.contains(first), "{first}: {fix}");
        }
    }

    let next = [
        format!("firstorder card close {} --how answer", *CARD),
        format!("firstorder feed --card {}", *CARD),
        format!("firstorder {LINE}"),
        "firstorder describe".to_owned(),
    ];
    let [close, lines, _, describe] = next.each_ref();
    assert_eq!(testing::next_lines(&cut), [lines, describe]);
    assert_eq!(testing::next_lines(&stopped), [close, lines, describe]);
    assert_eq!(testing::next_lines(&gone), next);
}
