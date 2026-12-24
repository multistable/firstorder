// SPDX-License-Identifier: Apache-2.0
//! The clauses of a put: a create where the key holds an object, two creates at once, and an overwrite.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::ScopedJoinHandle;

use firstorder_objects::{Failure, Key, Mode, Objects, Put};

use super::given::key;

/// A create of a key that holds an object changes nothing, and answers that the key held one.
///
/// Scenario: an empty store creates `log/a` with `first`, then creates it again with `second`.
///
/// Expected behavior:
/// - the first create is written, and the second is present;
/// - a get of `log/a` reads `first`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so<
    O: Objects,
>(
    objects: &O,
) {
    let at = key("log/a");

    let first = objects
        .put(&at, b"first".to_vec(), Mode::Create)
        .await
        .unwrap();
    let second = objects
        .put(&at, b"second".to_vec(), Mode::Create)
        .await
        .unwrap();

    assert_eq!([first, second], [Put::Written, Put::Present]);
    assert_eq!(objects.get(&at).await.unwrap(), Some(b"first".to_vec()));
}

/// How many times two creates race for a key of their own, unless a store's test says fewer: enough to catch a create that looks for its key and then writes, few enough for any store that answers in a moment.
///
/// Such a create was caught in at least 24 of 32 rounds, and 167 of 200, in memory, where its look and its write are closest, and in every round on a folder. So each round misses it with a chance of about one in four, and 32 rounds with a chance below 10⁻¹⁹; were that rate halved, below one in a million.
///
/// A store whose calls take tens of milliseconds, as one over a network does, may pass 16, so that its test ends within its time. Its look and its write are further apart than in memory, while the two threads start as close, so its rounds catch the create at least as often, and 16 miss it with a chance below one in a billion. Fewer rounds make the clause no weaker in kind: a round that two creates both win, or both lose, fails it whenever it comes.
pub(crate) const ROUNDS: usize = 32;

/// One thread's count into the rounds of a race, which it shares with the other thread.
struct Arrivals<'a> {
    /// How many times the two threads have counted themselves in, together.
    arrived: &'a AtomicUsize,
    /// How many rounds there are.
    rounds: usize,
}

impl Arrivals<'_> {
    /// Counts this thread into `round`, and spins until the other thread has counted itself in too, so that the two creates of a round start within a moment of each other: a thread that slept until the other woke it would start later than a store in memory takes to create.
    fn meet(&self, round: usize) {
        self.arrived.fetch_add(1, Ordering::AcqRel);
        while self.arrived.load(Ordering::Acquire) < 2 * (round + 1) {
            std::hint::spin_loop();
        }
    }
}

impl Drop for Arrivals<'_> {
    /// Where this thread unwinds, counts it into every round at once, so that the other thread never spins for a round that this one will not reach.
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.arrived.fetch_add(2 * self.rounds, Ordering::AcqRel);
        }
    }
}

/// Creates `bytes` under each of `keys`, in their order, on a runtime of its own with all that a store may need of it, meeting the other thread before each, and answers what each create answered, a failure among them.
fn creates<O: Objects + Sync>(
    objects: &O,
    keys: &[Key],
    bytes: &[u8],
    arrived: &AtomicUsize,
) -> Vec<Result<Put, Failure>> {
    let arrivals = Arrivals {
        arrived,
        rounds: keys.len(),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    keys.iter()
        .enumerate()
        .map(|(round, at)| {
            let bytes = bytes.to_vec();
            arrivals.meet(round);
            runtime.block_on(objects.put(at, bytes, Mode::Create))
        })
        .collect()
}

/// Returns what `thread` answered, or goes on with its panic.
fn joined<T>(thread: ScopedJoinHandle<'_, T>) -> T {
    thread
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// Of two creates of one key at once, exactly one writes, and a get reads its bytes.
///
/// Scenario: an empty store is asked, on two threads at once, to create `manifests/0` with `one` and with `two`, then `manifests/1`, and so on for each of `rounds`, the two threads starting each round together. The caller's thread waits for them. A store's test passes [`ROUNDS`], or fewer where its doc says so.
///
/// Expected behavior:
/// - no create fails;
/// - in every round, one create is written and the other is present;
/// - a get of each key reads the bytes of the create that was written.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does, once both threads have ended: a create that fails is named with its round and its words, and a store that panics on one thread lets the other end too.
pub(crate) async fn of_two_creates_of_one_key_at_once_one_writes<O: Objects + Sync>(
    objects: &O,
    rounds: usize,
) {
    let keys: Vec<Key> = (0..rounds)
        .map(|round| key(&format!("manifests/{round}")))
        .collect();
    let arrived = AtomicUsize::new(0);

    let (ones, twos) = std::thread::scope(|scope| {
        let one = scope.spawn(|| creates(objects, &keys, b"one", &arrived));
        let two = scope.spawn(|| creates(objects, &keys, b"two", &arrived));
        (joined(one), joined(two))
    });

    let failed: Vec<(usize, &Failure)> = ones
        .iter()
        .zip(&twos)
        .enumerate()
        .filter_map(|(round, (one, two))| {
            one.as_ref()
                .err()
                .or(two.as_ref().err())
                .map(|failure| (round, failure))
        })
        .collect();
    assert_eq!(
        failed.first(),
        None,
        "of {rounds} rounds, {} had a create that failed",
        failed.len(),
    );
    let ones: Vec<Put> = ones.into_iter().map(Result::unwrap).collect();
    let twos: Vec<Put> = twos.into_iter().map(Result::unwrap).collect();
    let winners: Vec<Option<&[u8]>> = ones
        .iter()
        .zip(&twos)
        .map(|(&one, &two)| match (one, two) {
            (Put::Written, Put::Present) => Some(b"one".as_slice()),
            (Put::Present, Put::Written) => Some(b"two".as_slice()),
            (Put::Written, Put::Written) | (Put::Present, Put::Present) => None,
        })
        .collect();
    let lost: Vec<usize> = (0..rounds)
        .filter(|&round| winners[round].is_none())
        .collect();
    assert!(
        lost.is_empty(),
        "of {rounds} rounds, {} did not have one create written and the other present, the first being round {:?}",
        lost.len(),
        lost.first(),
    );
    for (round, at) in keys.iter().enumerate() {
        assert_eq!(
            objects.get(at).await.unwrap(),
            winners[round].map(<[u8]>::to_vec),
            "round {round}"
        );
    }
}

/// An overwrite replaces the object that the key holds, and writes one where it holds none.
///
/// Scenario: an empty store overwrites `tables/t` with `old`, then with `new`.
///
/// Expected behavior:
/// - both overwrites are written;
/// - a get reads `new`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn an_overwrite_replaces_the_object<O: Objects>(objects: &O) {
    let at = key("tables/t");

    let first = objects
        .put(&at, b"old".to_vec(), Mode::Overwrite)
        .await
        .unwrap();
    let second = objects
        .put(&at, b"new".to_vec(), Mode::Overwrite)
        .await
        .unwrap();

    assert_eq!([first, second], [Put::Written, Put::Written]);
    assert_eq!(objects.get(&at).await.unwrap(), Some(b"new".to_vec()));
}
