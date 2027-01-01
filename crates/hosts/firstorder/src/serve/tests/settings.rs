// SPDX-License-Identifier: Apache-2.0
//! The program's own settings of `serve`, and that the sentence by which the commands describe it names them as they are.

use std::time::Duration;

use flow_processes::STOP_SECONDS;

use crate::serve::metrics::LIMIT;
use crate::serve::{SETTINGS, Settings};

/// The program's own settings are those that `serve`'s description says, and the limit of a scrape's read is the one that flow's law 70 says, so that a change to one is a change to a test too.
///
/// Scenario: the settings that the composition gives `serve` are read, and the limit that it gives the metrics.
///
/// Expected behavior:
/// - a stop waits 10 s at most, and not zero, which a stop would read as no bound at all;
/// - the engine's loop ends what runs 8 s after its stop, so that two of the ten are left for the lines that tell it and for the give-back of the lease;
/// - the read of a scrape takes 5 s at most.
#[test]
fn the_programs_settings_are_its_own_numbers() {
    let stop = Duration::from_secs(10);

    assert_eq!(SETTINGS, Settings { stop });
    assert_eq!(STOP_SECONDS, 8);
    assert_eq!(LIMIT, Duration::from_secs(5));
}

/// `serve`'s published sentence names the seconds that the program's stop waits, and what its second wait of as many is for, so that a change to the setting, or to what a stop waits for, cannot leave what `describe` lists false.
///
/// Scenario: the sentence of `serve` that the commands publish is read for each number of seconds that it says a wait takes at most, in the form `waiting <n> s at most`, and for the wait that it says after it is as long again.
///
/// Expected behavior:
/// - it names one wait by its seconds, whole, which is the stop of the program's own settings;
/// - it says one wait that is as long again: for the engine's beat and calls in flight and the give-back of its lease.
#[test]
fn serves_sentence_names_the_seconds_that_its_stop_waits() {
    let said: Vec<Duration> = cli::SERVE
        .says
        .split("waiting ")
        .skip(1)
        .filter_map(|after| after.split_once(" s at most")?.0.parse().ok())
        .map(Duration::from_secs)
        .collect();

    let again: Vec<&str> = cli::SERVE
        .says
        .split("as long again for ")
        .skip(1)
        .filter_map(|after| Some(after.split_once(", ")?.0))
        .collect();

    assert_eq!(said, [SETTINGS.stop]);
    assert_eq!(
        again,
        ["the engine's beat and calls in flight and the give-back of its lease"]
    );
}
