// SPDX-License-Identifier: Apache-2.0
//! Who reads a card: `card.read`, asked of the check for each default role, wherever it is given, each relation to the card, and a board open to the organisation and a closed one, pinned by one golden file.

use firstorder_access_domain::check::{At, Grant, check};
use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::Permission;

use crate::checks::{actor, asking, at_board, card, closed, grant, open, person};

/// The relations of the golden file's answers, in its order: none, and then each.
const RELATIONS: [Option<Relation>; 6] = [
    None,
    Some(Relation::Reporter),
    Some(Relation::Owner),
    Some(Relation::Engineer),
    Some(Relation::Holder),
    Some(Relation::Addressee),
];

/// Returns the line of the golden file of a person who holds `grant` alone, or nothing, named `named` there.
fn line(named: &str, grant: Option<&Grant>) -> String {
    let asker = asking(person(2), grant.cloned().into_iter().collect());
    let reads = |relation: Option<Relation>| {
        let related: Vec<_> = relation
            .map(|relation| (actor(2), relation))
            .into_iter()
            .collect();
        [open("main"), closed("main")]
            .map(|board| {
                let card = card(board, related.clone());
                let permitted = check(&asker, Permission::CardRead, &card).is_ok();
                if permitted { "yes" } else { "no" }
            })
            .join("/")
    };
    format!("{named} {}", RELATIONS.map(reads).join(" "))
}

/// A card is read by whoever the golden file says, over every default role, place, relation and sort of board: on a closed board, by an admin and by whoever holds a role of a board there or, but a guest's, at the organisation, with a relation or with none, and by a guest of that board where they reported the card or own it; and by nobody through a relation alone.
///
/// Scenario: a person who holds nothing, and then each default role given at the organisation, at the card's board and at another, asks `card.read` on a card of a board, open and then closed, to which they are nobody, its reporter, its owner, its engineer, its holder, and the addressee of an ask on it.
///
/// Expected behavior:
/// - the answers are those of `reads.txt`, in its order: 22 lines, one for no role and three for each of the seven;
/// - every relation of the program's list is among those asked.
#[test]
fn a_card_is_read_by_whoever_the_golden_file_says() {
    let golden: Vec<&str> = include_str!("reads.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let mut judged = vec![line("- -", None)];
    for role in DefaultRole::ALL {
        for (place, given) in [
            ("organisation", grant(*role, At::Organisation)),
            ("its_board", at_board(*role, "main")),
            ("another_board", at_board(*role, "side")),
        ] {
            judged.push(line(&format!("{} {place}", role.id()), Some(&given)));
        }
    }

    assert_eq!(golden.len(), 22);
    assert_eq!(judged, golden);
    for relation in Relation::ALL {
        assert!(RELATIONS.contains(&Some(*relation)), "{relation:?}");
    }
}
