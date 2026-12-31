// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge) taken by the engine: which cards' readings it brings forward, and when, what a delivery that names no pull or does not read leaves, and what a taking leaves whose unit was not kept, whose lease was another's or whose arrival another engine took. A test keeps a delivery by the board's port, as the endpoint that receives one does, whose own tests are in `received`.

use std::num::NonZeroU64;
use std::sync::{Arc, Mutex};

use board_ports::suite::{Twist, Twisted};
use board_ports::{Arrival, Inbox, Store as _};
use flow_application::{
    Dropped, EngineParts, Failure, LeaseNumber, Performed, Store as _, Taken, Taking, take_once,
};
use flow_processes::{Rotation, Tried, beat};
use landing_application::Landing;
use landing_application::testing::{Scripted, found, pull};
use landing_domain::Said;
use landing_infrastructure::GitHub;
use landing_ports::Forge;
use pg::Transaction;
use serde_json::{Value, json};
use wire::board::{CardId, LinkAdded, LinkKind, Target};
use wire::landing::{Account, DeliveryArrival, ForgeFailure, PullState};
use wire::log::Event;
use wire::{Open, Time};

use super::taken;
use crate::engine::effects::{FAR, again, link, scripted};
use crate::engine::{Both, at, card, each, line};
use crate::policy::policy;

/// The commit that each pull's branch stands at.
const LATEST: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Refuses each move of the engine's place as its unit is finished, once every statement of the unit has run.
const REFUSE: &str = "CREATE FUNCTION unmoved() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        RAISE EXCEPTION 'unmoved';
    END $$;
    CREATE CONSTRAINT TRIGGER unmoved AFTER INSERT OR UPDATE ON places
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION unmoved()";

/// Refuses no move of the engine's place from now on.
const ALLOW: &str = "DROP TRIGGER unmoved ON places";

/// Takes the table of the cards' links away, so that no look-up of the cards that link an address is answered.
const HIDE: &str = "ALTER TABLE links RENAME TO hidden";

/// Gives the table of the cards' links back.
const SHOW: &str = "ALTER TABLE hidden RENAME TO links";

/// Moves the engine's place past the arrival 1 as a policy is kept, as another engine that took it meanwhile does.
const TAKEN_AS_A_POLICY_IS_KEPT: &str =
    "CREATE FUNCTION passed() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        INSERT INTO places (org, followed, taken) VALUES (NEW.org, 0, 1)
            ON CONFLICT (org) DO UPDATE SET taken = 1;
        RETURN NEW;
    END $$;
    CREATE TRIGGER passed AFTER INSERT ON policies FOR EACH ROW EXECUTE FUNCTION passed()";

impl Both {
    /// Keeps in the organisation's inbox the delivery numbered `n`, of the event `event`, whose body is `body`.
    pub(super) async fn delivered(&self, n: u32, event: &str, body: &str) {
        let delivery = DeliveryArrival {
            event: event.parse().unwrap(),
            body: body.to_owned(),
        };
        let arrival = Arrival::of_delivery(&format!("delivery-{n}"), delivery, None).unwrap();
        let board = self.board(10);
        let unit = board.begin().await.unwrap();
        let unit = board.keep_arrivals(unit, &[arrival]).await.unwrap();
        board.finish(unit).await.unwrap();
    }

    /// Takes the organisation's next arrival at `seconds` for the lease `lease`, where `landing` hears a delivery.
    pub(super) async fn hears(
        &self,
        seconds: u32,
        lease: LeaseNumber,
        landing: &Arc<Landing>,
    ) -> Result<Taking, Failure> {
        self.hears_on(self.board(seconds), lease, landing).await
    }

    /// Takes as [`Both::hears`] does, on `board`, the board's store as it is or as twisted.
    async fn hears_on(
        &self,
        board: impl Inbox<Unit = Transaction>,
        lease: LeaseNumber,
        landing: &Arc<Landing>,
    ) -> Result<Taking, Failure> {
        let parts = EngineParts {
            landing: Arc::clone(landing),
            ..self.parts(board)
        };
        take_once(&parts, lease).await
    }

    /// Makes a card for each of `pulls`, linked to the pull of that number, and reads each one's pull at 10 s, open, so that its reading is due again at 910 s; returns the cards.
    pub(super) async fn reading(&mut self, lease: LeaseNumber, pulls: &[u32]) -> Vec<CardId> {
        let count = pulls.len().try_into().unwrap();
        let cards = self.created(5, count).await;
        for ((card, pull), n) in cards.iter().zip(pulls).zip(1..) {
            let linked = to_pull(*card, n, LinkKind::pull(), *pull);
            self.written(6, &[linked]).await;
            self.advanced(8, lease, *card).await;
        }
        let open = pulls.iter().map(|n| (*n, Ok(found(*n, PullState::Open))));
        let forge = scripted(open.collect());
        for effect in self.owed(FAR).await {
            assert_eq!(self.performs(10, effect, &forge).await, Ok(again(910)));
        }
        cards
    }

    /// Returns each card of the organisation that owes the reading of its pulls, by its id, with when that is due.
    pub(super) async fn readings(&self) -> Vec<(CardId, Time)> {
        let owed = self.owed(FAR).await;
        let mut due: Vec<_> = owed.iter().map(|kept| (kept.card, kept.due)).collect();
        due.sort_unstable();
        due
    }

    /// Returns the first arrival that the inbox holds and none took, the last that the engine took, and what [`Both::readings`] does.
    async fn left(&self) -> (Option<u64>, u64, Vec<(CardId, Time)>) {
        let next = self.next().await;
        (next, self.last_taken().await, self.readings().await)
    }
}

/// Returns a person's link numbered `n` on `card`, of the kind `kind`, to the pull numbered `to`.
fn to_pull(card: CardId, n: u32, kind: LinkKind, to: u32) -> board_ports::Line {
    let added = LinkAdded {
        link: link(n),
        kind,
        target: Open::Known(Target::Address(pull(to).to_string())),
    };
    line(card, Event::LinkAdded(added))
}

/// Returns landing over `forge`.
fn over(forge: impl Forge + 'static) -> Arc<Landing> {
    Landing::new(forge).into()
}

/// Returns landing over GitHub at an address where nothing listens, so that a test that asks it anything fails. A test makes one alone, since each reads the machine's roots of trust.
pub(super) fn github() -> Arc<Landing> {
    over(GitHub::new("http://127.0.0.1:1", None).unwrap())
}

/// Returns a body as GitHub writes one that says that `action` was done to pull 1, with the fields that the program reads of every event that names a pull.
pub(super) fn body(action: &str) -> Value {
    json!({
        "action": action,
        "pull_request": {"number": 1, "head": {"sha": LATEST}},
        "issue": {"number": 1, "pull_request": {"url": "https://example.com/1"}},
        "repository": {"full_name": pull(1).repository},
        "sender": {"login": "ada", "type": "User"},
    })
}

/// Returns a forge that says that a delivery whose body is `comment` is a comment on pull 1.
fn commented() -> Scripted {
    let mut forge = Scripted::default();
    let by = Account::Person("ada".parse().unwrap());
    forge.script_delivery("comment", Said::Comment { pull: pull(1), by });
    forge
}

/// A delivery brings forward the reading of each card of its organisation that holds a link to the pull that it names, of whatever kind, and of no other card, there or in another organisation, though the two organisations' cards share their ids and are linked to the same pull.
///
/// Scenario: in `acme` cards 1 and 3 are linked to pull 1 and cards 2 and 4 to pull 2, and in `beta` cards 1 and 2 are linked to pull 1; each one's pull was read at 10 s, open. Card 4 of `acme` is then linked to pull 1 too, by a link of the kind `related`, which makes it no pull of the card. A delivery that names pull 1 is kept in `acme`'s inbox, and the engine takes at 20 s in `acme`, and then in `beta`.
///
/// Expected behavior:
/// - the engine takes the arrival 1 in `acme`, and finds nothing in `beta`;
/// - in `acme` the readings of cards 1, 3 and 4 are due at 20 s, and card 2's at 910 s, as it was;
/// - in `beta` those of cards 1 and 2 are due at 910 s, as they were.
#[tokio::test]
async fn a_delivery_brings_forward_the_reading_of_its_own_organisations_linked_cards_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    for (name, pulls) in [("beta", &[1, 1][..]), ("acme", &[1, 2, 1, 2])] {
        both.within(name);
        both.keep(&policy()).await;
        both.reading(lease, pulls).await;
    }
    let related = to_pull(card(4), 9, "related".parse().unwrap(), 1);
    both.written(11, &[related]).await;
    both.delivered(1, "issue_comment", "comment").await;

    let mut seen = Vec::new();
    for name in ["acme", "beta"] {
        both.within(name);
        let took = both.hears(20, lease, &over(commented())).await;
        seen.push((took, both.readings().await));
    }
    both.remove().await;

    let due = |n, seconds| (card(n), at(seconds));
    let acme = vec![due(1, 20), due(2, 910), due(3, 20), due(4, 20)];
    let beta = vec![due(1, 910), due(2, 910)];
    assert_eq!(seen, [(Ok(taken(1)), acme), (Ok(Taking::Nothing), beta)]);
}

/// Each of the five events of GitHub's that name a pull brings forward the reading of that pull, by what GitHub's own body says.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. For each of the events of a pull, a review, a comment, a comment of a thread and a thread, a delivery whose body says that something was done to pull 1 is kept, the engine takes it through the forge on GitHub, a second later each time from 20 s on, and the reading is then performed at that second, which finds the pull open.
///
/// Expected behavior:
/// - each is taken, by its number;
/// - after each, the reading is due at the second at which it was taken.
#[tokio::test]
async fn each_event_that_names_a_pull_brings_its_reading_forward() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let landing = github();

    let mut seen = Vec::new();
    for (n, (event, action)) in (1..).zip([
        ("pull_request", "synchronize"),
        ("pull_request_review", "submitted"),
        ("issue_comment", "created"),
        ("pull_request_review_comment", "created"),
        ("pull_request_review_thread", "resolved"),
    ]) {
        let seconds = 19 + n;
        both.delivered(n, event, &body(action).to_string()).await;
        let took = both.hears(seconds, lease, &landing).await;
        seen.push((took, both.readings().await));
        let effect = both.owing().await;
        both.performs(seconds, effect, &forge).await.unwrap();
    }
    both.remove().await;

    let each = (1..=5).map(|n: u32| (Ok(taken(n.into())), vec![(card(1), at(19 + n))]));
    assert_eq!(seen, each.collect::<Vec<_>>());
}

/// A delivery that names no pull, or whose body does not read, is taken and dropped: it brings nothing forward, says why, is no longer in the inbox, and holds back none after it.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. Five deliveries are kept, each read through the forge on GitHub: a commit's status on the pull's own commit; an event that the program does not read, whose body names pull 1; a comment on an issue; a pull's event whose body leaves out the pull; and a review's whose body is no JSON. The engine takes five times from 20 s on, and once more.
///
/// Expected behavior:
/// - the first three are dropped as naming no pull, and the last two as unreadable, each by its event's name;
/// - the reading is due at 910 s, as it was;
/// - the inbox holds nothing that is not taken, the engine's place is at 5, and the last taking finds nothing.
#[tokio::test]
async fn a_delivery_that_names_no_pull_or_does_not_read_is_taken_and_dropped() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    let status = json!({
        "sha": LATEST, "context": "tests", "state": "success",
        "repository": {"full_name": pull(1).repository},
    });
    let mut issue = body("created");
    issue["issue"] = json!({"number": 1});
    let deliveries = [
        ("status", status.to_string()),
        ("star", body("created").to_string()),
        ("issue_comment", issue.to_string()),
        ("pull_request", json!({"action": "opened"}).to_string()),
        ("pull_request_review", "no JSON".to_owned()),
    ];
    for (n, (event, body)) in (1..).zip(deliveries) {
        both.delivered(n, event, &body).await;
    }

    let landing = github();
    let mut took = Vec::new();
    for seconds in 20..26 {
        took.push(both.hears(seconds, lease, &landing).await.unwrap());
    }
    let left = (both.next().await, both.last_taken().await);
    let due = both.readings().await;
    both.remove().await;

    let unread = |event: &str| Taking::Dropped(Dropped::Unreadable(event.parse().unwrap()));
    let no_pull = || Taking::Dropped(Dropped::NoPull);
    assert_eq!(
        took,
        [
            no_pull(),
            no_pull(),
            no_pull(),
            unread("pull_request"),
            unread("pull_request_review"),
            Taking::Nothing,
        ]
    );
    assert_eq!((left, due), ((None, 5), vec![(card(1), at(910))]));
}

/// A delivery that names a pull is taken though no reading is to be brought forward: none is where no card holds a link to the pull, where a card's reading failed and waits to be tried again, where one is due already, and where the card owes none, since its pull is merged or no advance has met its link yet.
///
/// Scenario: in each of five organisations a delivery that names pull 1 is taken at 20 s. In `acme` a card is linked to pull 2, read at 10 s. In `beta` one is linked to pull 1, whose reading at 10 s the forge did not answer, so that it is due at 70 s. In `gamma` one is, whose reading is due since 8 s. In `delta` one is, whose reading at 10 s found it merged. In `epsilon` one was linked to it at 6 s, and never advanced.
///
/// Expected behavior:
/// - each delivery is taken;
/// - `acme`'s reading is due at 910 s, `beta`'s at 70 s and `gamma`'s at 8 s, each as it was;
/// - `delta` and `epsilon` owe none.
#[tokio::test]
async fn a_delivery_is_taken_though_it_brings_no_reading_forward() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let commit = LATEST.parse().unwrap();

    let mut seen = Vec::new();
    for (name, answer) in [
        ("acme", None),
        ("beta", Some(Err(ForgeFailure::Unreachable))),
        ("gamma", None),
        ("delta", Some(Ok(found(1, PullState::Merged { commit })))),
        ("epsilon", None),
    ] {
        both.within(name);
        both.keep(&policy()).await;
        if name == "acme" {
            both.reading(lease, &[2]).await;
        } else {
            let made = both.created(5, 1).await[0];
            let linked = to_pull(made, 1, LinkKind::pull(), 1);
            both.written(6, &[linked]).await;
            if name != "epsilon" {
                both.advanced(8, lease, made).await;
            }
        }
        if let Some(answer) = answer {
            let forge = scripted(vec![(1, answer)]);
            let effect = both.owing().await;
            both.tries(10, effect, &forge).await.0.unwrap();
        }
        both.delivered(1, "issue_comment", "comment").await;
        let took = both.hears(20, lease, &over(commented())).await;
        seen.push((took, both.readings().await));
    }
    both.remove().await;

    let due = |seconds| vec![(card(1), at(seconds))];
    let expected = [due(910), due(70), due(8), vec![], vec![]];
    assert_eq!(seen, expected.map(|due| (Ok(taken(1)), due)));
}

/// A delivery waits for no card and is judged by no policy: it is taken while another unit holds the lock of the card whose reading it brings forward, and where the policy in force does not read.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open, and two deliveries that name it are kept. Another unit locks the card and holds it while the engine takes the first at 20 s; the unit ends, the reading is performed at 21 s, and a policy that does not read is kept by hand; the engine then takes the second at 22 s.
///
/// Expected behavior:
/// - the first is taken, and the reading is due at 20 s;
/// - the second is taken, and the reading is due at 22 s.
#[tokio::test]
async fn a_delivery_waits_for_no_card_and_reads_no_policy() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let made = both.reading(lease, &[1]).await[0];
    both.delivered(1, "issue_comment", "comment").await;
    both.delivered(2, "issue_comment", "comment").await;

    let held = both.locked(19, &[made]).await;
    let first = both.hears(20, lease, &over(commented())).await;
    let after_first = both.readings().await;
    both.board(19).finish(held).await.unwrap();
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);
    let effect = both.owing().await;
    both.performs(21, effect, &forge).await.unwrap();
    let torn = r#"INSERT INTO policies (org, number, files)
        SELECT org, max(number) + 1, '{"tags.toml": "= no policy"}' FROM policies GROUP BY org"#;
    both.empty.kept(torn).await.unwrap();
    let second = both.hears(22, lease, &over(commented())).await;
    let after_second = both.readings().await;
    both.remove().await;

    assert_eq!((first, after_first), (Ok(taken(1)), vec![(made, at(20))]));
    assert_eq!((second, after_second), (Ok(taken(2)), vec![(made, at(22))]));
}

/// A delivery is taken whole or not at all: a look-up of the linked cards that fails, a unit that is not kept, and one whose lease is another's, each leave the arrival, the engine's place and the reading as they were, and a later look takes it.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open, and a delivery that names it is kept. The engine takes at 20 s, while the database lacks the table of the cards' links; and at 21 s, once it has that again, while it refuses each move of the engine's place as its unit is finished. It then refuses none, another engine claims a lease at 60 s, and the first engine takes at 61 s; and the other takes at 62 s.
///
/// Expected behavior:
/// - the first two takings fail, and the third answers that its lease is superseded; after each, the arrival 1 is the inbox's next, the engine's place is at none, and the reading is due at 910 s;
/// - the fourth takes the arrival 1: the inbox holds nothing more, the place is at 1, and the reading is due at 62 s.
#[tokio::test]
async fn a_delivery_is_taken_whole_or_not_at_all() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    both.delivered(1, "issue_comment", "comment").await;

    let (mut failed, mut seen) = (Vec::new(), Vec::new());
    for (seconds, fault, mended) in [(20, HIDE, SHOW), (21, REFUSE, ALLOW)] {
        both.empty.kept(fault).await.unwrap();
        failed.push(both.hears(seconds, lease, &over(commented())).await);
        seen.push(both.left().await);
        both.empty.kept(mended).await.unwrap();
    }
    let later = both.hold(60, None).await.unwrap().number;
    let superseded = both.hears(61, lease, &over(commented())).await;
    seen.push(both.left().await);
    let took = both.hears(62, later, &over(commented())).await;
    seen.push(both.left().await);
    both.remove().await;

    assert!(failed.iter().all(Result::is_err), "{failed:?}");
    assert_eq!((superseded, took), (Ok(Taking::Superseded), Ok(taken(1))));
    let due = |seconds| vec![(card(1), at(seconds))];
    let left = || (Some(1), 0, due(910));
    assert_eq!(seen, [left(), left(), left(), (None, 1, due(62))]);
}

/// A taking that finds another arrival next than the one that it looked at, since another engine took that one meanwhile, keeps nothing where either of the two is a delivery: the arrival that is next waits for a look of its own.
///
/// Scenario: in `acme` a card is linked to pull 1, which was read at 10 s, open, and two deliveries that name it are kept. The engine takes at 20 s through the board's store twisted so that a unit that moves the place past the arrival 1, of a later lease, is finished once the engine read which cards are linked. In `beta` the attempt of a card is told to be claimed, and then a delivery is kept; the engine takes there through the board's store twisted so that a policy is kept after its first read of the policy, as which the place is moved past the arrival 1.
///
/// Expected behavior:
/// - each taking answers that it was overtaken;
/// - in each, the arrival 2 is still held and the place is at 1; `acme`'s reading is due at 910 s, as it was, and `beta`'s card holds no claim.
#[tokio::test]
async fn a_taking_that_finds_another_arrival_next_keeps_nothing() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    for name in ["beta", "acme"] {
        both.within(name);
        both.keep(&policy()).await;
    }
    both.reading(lease, &[1]).await;
    both.delivered(1, "issue_comment", "comment").await;
    both.delivered(2, "issue_comment", "comment").await;
    let later = both.hold(60, None).await.unwrap().number;
    let board = both.board(61);
    let unit = both.flow().fence(board.begin().await.unwrap(), later).await;
    let (unit, _) = board.now(unit.unwrap()).await.unwrap();
    let first = Taken::new(NonZeroU64::MIN);
    let unit = both.flow().take_to(unit, first).await.unwrap();
    let held = Twist::FinishedAfterTheRead(Mutex::new(Some(unit)));
    let late = Twisted::new(both.board(61), held);

    let delivery = both.hears_on(late, later, &over(commented())).await;
    let acme = (both.last_taken().await, both.readings().await);
    both.within("beta");
    both.building(later, 1).await;
    both.arrived(1, 1).await;
    both.delivered(1, "issue_comment", "comment").await;
    both.empty.kept(TAKEN_AS_A_POLICY_IS_KEPT).await.unwrap();
    let kept = Mutex::new([Some(policy())].into());
    let late = Twisted::new(both.board(61), Twist::KeptAfterThePolicy(kept));
    let attempt = both.hears_on(late, later, &over(commented())).await;
    let beta = (both.last_taken().await, both.claims(1).await);
    both.remove().await;

    let overtaken = || Ok(Taking::Overtaken);
    assert_eq!((delivery, attempt), (overtaken(), overtaken()));
    assert_eq!(acme, (1, vec![(card(1), at(910))]));
    assert_eq!(beta, (1, 0));
}

/// A beat takes a delivery and performs the reading that it brought forward, so that the card's log says what became of the pull in the beat that met the delivery; and the reading, and not the delivery, says what the pull is.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. A delivery that says that pull 1 was commented on is kept, and the forge now holds the pull merged. The engine beats at 20 s.
///
/// Expected behavior:
/// - the beat takes the arrival 1, asks the forge for pull 1, and settles the reading, of which nothing more is owed;
/// - the card's log holds `pull.opened` and then `pull.merged` of its link.
#[tokio::test]
async fn a_beat_performs_the_reading_that_a_delivery_brought_forward() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let made = both.reading(lease, &[1]).await[0];
    both.delivered(1, "issue_comment", "comment").await;
    let commit = LATEST.parse().unwrap();
    let merged = PullState::Merged { commit };
    let mut forge = commented();
    forge.script(pull(1), Ok(found(1, merged.clone())));

    let engine = both.engine(20, &forge);
    let rotation = &mut Rotation::default();
    let beaten = beat(&engine, &mut Some(lease), &mut None, rotation).await;
    let lines = both.pull_lines(made).await;
    both.remove().await;

    let (_, did) = each(beaten).remove(0);
    let settled = Tried {
        card: made,
        became: Ok(Performed::Settled),
        rest: None,
    };
    assert_eq!(
        (did.taken, did.performed),
        (vec![Ok(taken(1))], Ok(vec![settled]))
    );
    assert_eq!(forge.asked(), [vec![pull(1)]]);
    assert_eq!(lines, [(link(1), PullState::Open), (link(1), merged)]);
}
