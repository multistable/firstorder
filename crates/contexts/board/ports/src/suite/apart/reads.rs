// SPDX-License-Identifier: Apache-2.0
//! The clause of what a unit reads of its own organisation alone, before it writes and as it numbers what it writes: the policy in force, a card and its lines, the facts that a command is given, and a card's revision.

use std::collections::BTreeMap;
use std::slice;

use wire::board::{ActorId, TagName};

use crate::suite::Stores;
use crate::suite::given::{
    OTHER, board, card, created, grown, instant, kept_policy, note, organisation, places, policy,
    reported, revision, split, sure, tag, tagged, written,
};
use crate::{KeptPolicy, Store, Wanted};

/// Each organisation's unit reads its own policy in force, its own card with its lines, its own facts of a command and its own card's revision, where another organisation holds a board of the same name and a card of the same id.
///
/// Scenario: on one database, the store's organisation and `beta`, every unit of both at one fixed time, so that no line is told from another by its time.
/// - The store's own keeps one policy, of the board `main`. It creates on `main` the card 1, with a reporter of its own and no tag, and then the card 2, grown out of the card 1, with the tag `ops`.
/// - `beta` keeps two policies, the second of `main` and `other`. It creates on `main` the card 1, with another reporter and `ops`, and the card 3 with `ops`, and then splits the card 1 into the card 2, grown out of it, with `ops`.
///
/// Then a unit of each, the two open at once, so that both read the same rows, reads the policy in force, locks `main` and the card 1, reads the card's lines and the time, asks how many cards `ops` brought on `main` that day and who reported the card 1, and appends a note to the card 1. Neither is kept.
///
/// Expected behavior:
/// - the policy in force is the number 1, of `main`, in the store's own, and the number 2, of `main` and `other`, in `beta`;
/// - the lock reads the card 1 at its revision 1 in the store's own, and at its revision 3 in `beta`;
/// - the card 1's lines are its creation alone in the store's own, and its creation, its tag and its split in `beta`;
/// - `ops` has brought 1 card in the store's own, the card 2, which `beta`'s split makes no piece of, and 2 in `beta`, the cards 1 and 3;
/// - the card 1's reporter is each organisation's own;
/// - the note is the line 4 and the card 1's revision 2 in the store's own, and the line 8 and its revision 4 in `beta`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisations_policy_facts_and_revisions_are_its_own<S: Stores>(stores: &S) {
    let at = instant(946_684_800, 0);
    let (ours, theirs) = (stores.fixed(at), stores.fixed_of(&organisation(OTHER), at));
    let main = board("main");
    let (first, second) = (policy(&["main"]), policy(&["main", "other"]));
    let (reporter, other) = (ActorId::numbered(0xe001), ActorId::numbered(0xe002));
    let ops = |n: u8| tagged(card(n), "ops");
    kept_policy(&ours, &first).await;
    kept_policy(&theirs, &first).await;
    kept_policy(&theirs, &second).await;

    let parent = reported(card(1), &main, 1, reporter);
    written(&ours, Some(&main), &[card(1)], slice::from_ref(&parent)).await;
    let child = [grown(card(2), &main, 2, Some(card(1))), ops(2)];
    written(&ours, Some(&main), &[card(2)], &child).await;
    let made = [
        reported(card(1), &main, 1, other),
        ops(1),
        created(card(3), &main, 2),
        ops(3),
    ];
    written(&theirs, Some(&main), &[card(1), card(3)], &made).await;
    let pieces = [
        split(card(1), &[card(2)]),
        grown(card(2), &main, 3, Some(card(1))),
        ops(2),
    ];
    written(&theirs, Some(&main), &[card(1), card(2)], &pieces).await;

    // Two units open at once read the same rows, so that a read that lost its organisation
    // answers both alike, and one of the two wrongly.
    let (holding, own) = asked(&ours).await;
    let (beside, others) = asked(&theirs).await;
    drop((holding, beside));

    let kept =
        |policy: Option<KeptPolicy>| policy.map(|kept| (kept.number.get().get(), kept.files));
    assert_eq!(
        [kept(own.policy), kept(others.policy)],
        [Some((1, first)), Some((2, second))]
    );
    assert_eq!([own.revision, others.revision], [Some(1), Some(3)]);
    assert_eq!(
        [own.lines, others.lines],
        [
            vec!["card.created"],
            vec!["card.created", "tag.added", "card.split"]
        ]
    );
    assert_eq!(
        [own.today, others.today],
        [1, 2].map(|count| BTreeMap::from([(tag("ops"), count)]))
    );
    assert_eq!(
        [own.reporter, others.reporter],
        [Some(reporter), Some(other)]
    );
    assert_eq!([own.noted, others.noted], [vec![(4, 2)], vec![(8, 4)]]);
}

/// What a unit of one organisation is answered, as [`asked`] asks it.
struct Answers {
    /// The policy in force.
    policy: Option<KeptPolicy>,
    /// The card 1's revision, as its lock reads the card.
    revision: Option<u32>,
    /// The kinds of the card 1's lines, in their order.
    lines: Vec<&'static str>,
    /// How many cards `ops` brought on `main` on the day of the unit's time.
    today: BTreeMap<TagName, u32>,
    /// The card 1's reporter.
    reporter: Option<ActorId>,
    /// The note's `seq`, and the card 1's revision after it.
    noted: Vec<(u64, u32)>,
}

/// Returns a unit of `store`, still open, and what it was answered: it reads the policy in force, locks `main` and the card 1, reads the card's lines, the time and the facts, and appends a note to the card.
async fn asked<S: Store>(store: &S) -> (S::Unit, Answers) {
    let unit = sure(store.begin().await, "begin");
    let (unit, policy) = sure(store.policy(unit).await, "policy");
    let main = board("main");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, locked) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, lines) = sure(store.lines(unit, card(1)).await, "lines");
    let (unit, _) = sure(store.now(unit).await, "now");
    let wanted = Wanted {
        capped: Some((main, vec![tag("ops")])),
        from: Some(card(1)),
        cites: None,
    };
    let (unit, facts) = sure(store.facts(unit, &wanted).await, "facts");
    let noted = [note(card(1), "Read beside another's.")];
    let (unit, noted) = sure(store.append(unit, &noted).await, "append");
    let answers = Answers {
        policy,
        revision: revision(locked.as_ref()),
        lines: lines.iter().map(|entry| entry.event.kind()).collect(),
        today: facts.today,
        reporter: facts.from_reporter,
        noted: places(&noted),
    };
    (unit, answers)
}
