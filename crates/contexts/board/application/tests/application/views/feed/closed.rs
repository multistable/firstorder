// SPDX-License-Identifier: Apache-2.0
//! The feed of an organisation whose policy closes a board: the board's lines are given to whoever the check lets read it, as it judges a command there, and to nobody else.

use board_ports::suite::created_on;
use wire::access::{At, Role};
use wire::board::ActorId;

use super::{BOARDS, Judging, REPORTER, WRITER, gone, listing, log, note, on_page, read, told};
use crate::given::{Granted, board, card, kept};

/// A person whom no policy here lists, who is given the role `member` at the organisation and nothing else.
pub(super) const MEMBER: ActorId = ActorId::numbered(0xe018);

/// A person whom no policy here lists, who is given the role `viewer` on the board `main` alone.
const VIEWER: ActorId = ActorId::numbered(0xe017);

/// A person whom no policy here lists, who is given the role `admin`.
const ADMIN: ActorId = ActorId::numbered(0xe016);

/// Returns the policy of [`BOARDS`], both open, which lists [`WRITER`] as an engineer and [`REPORTER`] as a reporter.
fn policy() -> Judging {
    let mut judging = listing(&[WRITER]);
    judging.listed.insert(REPORTER, Role::Reporter);
    judging
}

/// A closed board's lines are given to whoever holds a role on it, as an open one's are, and passed over for a member who holds nothing there, who is answered of its card as of one that is not there.
///
/// Scenario: the card 1 is created on `main` and the card 2 on `other`, each with a note. A person who holds the role `member` alone reads the whole log, the page of the card 1, and that of the card 9, which there is none of; and so do a viewer granted at `main`, an admin by a grant, and an engineer and a reporter whom the policy lists: while `main` is open, once the policy closes it, and under a policy that does not state it.
///
/// Expected behavior:
/// - while `main` is open, each reads the log's four lines, but the viewer, who holds nothing on `other` and reads the first two; and each reads the two lines of the card 1;
/// - once it is closed, and where it is not stated, the member reads the two lines of the card 2 alone, and is answered of the card 1, in every word, as of the card 9: by an end after the log's fourth line;
/// - each other is answered then, in every word, as while it was open.
#[tokio::test]
async fn a_closed_boards_lines_are_given_to_whoever_holds_a_role_on_it_alone() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    for (n, on) in [(1, "main"), (2, "other")] {
        created_on(&store, &board(on), card(n), 1, &[note("noted")]).await;
    }
    let granted = Granted::default();
    granted.give(MEMBER, "member", At::Organisation);
    granted.give(VIEWER, "viewer", At::Board(board("main")));
    granted.give(ADMIN, "admin", At::Organisation);
    let (mut closed, mut unstated) = (policy(), policy());
    closed.boards[0].open = false;
    unstated.boards.remove(0);

    let mut met = Vec::new();
    for judging in [policy(), closed, unstated] {
        let mut answered = Vec::new();
        for (actor, role) in [
            (MEMBER, Role::Guest),
            (VIEWER, Role::Guest),
            (ADMIN, Role::Owner),
            (WRITER, Role::Engineer),
            (REPORTER, Role::Reporter),
        ] {
            let caller = on_page(actor, role);
            let mut pages = Vec::new();
            for of in [None, Some(card(1)), Some(card(9))] {
                let page = read(&store, (&granted, &judging), &caller, None, of).await;
                pages.push(page.unwrap());
            }
            answered.push(pages);
        }
        met.push(answered);
    }
    let whole = log(&store).await;
    empty.remove().await.unwrap();

    let every = vec![1, 2, 3, 4];
    let seqs = [&every, &vec![1, 2], &every, &every, &every];
    for (n, (pages, seqs)) in met[0].iter().zip(seqs).enumerate() {
        assert_eq!(told(&pages[0]), (seqs.clone(), "closed"), "the reader {n}");
        assert_eq!(told(&pages[1]), (vec![1, 2], "closed"), "the reader {n}");
        assert_eq!(pages[1][..2], whole[..2], "the reader {n}");
    }
    for (n, answered) in met.iter().enumerate().skip(1) {
        let members = &answered[0];
        assert_eq!(told(&members[0]), (vec![3, 4], "closed"), "the policy {n}");
        assert_eq!(members[0][..2], whole[2..], "the policy {n}");
        assert_eq!(told(&members[1]), (vec![], "closed"), "the policy {n}");
        assert_eq!(gone(&members[1]), Some(4), "the policy {n}");
        assert_eq!(members[1], members[2], "the policy {n}");
        assert_eq!(answered[1..], met[0][1..], "the policy {n}");
    }
}
