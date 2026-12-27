// SPDX-License-Identifier: Apache-2.0
//! When what fails is tried again: after as long as it has been failing, within its bounds.

use firstorder_flow_domain::again_at;
use proptest::prelude::*;

use crate::fixtures::at;

/// What fails is due again after as long as it has been failing, in whole seconds, no sooner than 10 seconds and no later than 15 minutes.
///
/// Scenario: at a unit's time an hour after noon, something that has failed since that time, for 1, 10, 11, 20 and 899 seconds, for 15 minutes, for a second more and for 20 minutes; and something kept as failing from a second after that time.
///
/// Expected behavior:
/// - it is due 10 seconds on where it has failed for 10 seconds or less, or from a later time;
/// - it is due 11, 20 and 899 seconds on where it has failed for as long;
/// - it is due 15 minutes on where it has failed for 15 minutes or more.
#[test]
fn what_fails_is_due_again_after_as_long_as_it_has_failed_within_its_bounds() {
    let unit = 3_600;
    let table = [
        (unit, 10),
        (unit - 1, 10),
        (unit - 10, 10),
        (unit - 11, 11),
        (unit - 20, 20),
        (unit - 899, 899),
        (unit - 900, 900),
        (unit - 901, 900),
        (unit - 1_200, 900),
        (unit + 1, 10),
    ];

    for (since, distance) in table {
        assert_eq!(
            again_at(at(since), at(unit)),
            at(unit + distance),
            "failing since {since}"
        );
    }
}

proptest! {
    /// What fails is never due again before the unit's time, nor out of its bounds, however long it has failed.
    ///
    /// Scenario: any time since when something fails and any time of a unit, each within 136 years of the other and in either order.
    ///
    /// Expected behavior:
    /// - it is due again at least 10 seconds after the unit's time, and at most 900.
    #[test]
    fn what_fails_is_never_due_again_out_of_its_bounds(since in any::<u32>(), unit in any::<u32>()) {
        let distance = again_at(at(since), at(unit)).seconds_since(at(unit));

        prop_assert!((10..=900).contains(&distance), "{distance} s on");
    }
}
