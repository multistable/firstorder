// SPDX-License-Identifier: Apache-2.0
//! The endpoint that a forge sends its deliveries to: where a router mounts it, and the most that a delivery's body may hold.

use super::table::{Address, Method};

/// Where a router mounts the endpoint: `POST`, with a delivery of the app at a forge that `{app}` names, by the word that a route has for it, such as `github`.
pub const DELIVERY_AT: Address = Address {
    method: Method::Post,
    path: "/v1/deliveries/{app}",
};

/// The most bytes that a delivery's body may hold, 2 MiB. It is a limit of this program's own, and less than a forge may send: whoever calls has the program read a body of this length before it can tell whose it is, and what it holds meanwhile is its memory. A delivery that names a pull holds two texts of a person's or three, each no longer than the forge lets one be, beside fields that the forge alone fills.
pub const DELIVERY_LIMIT: usize = 2 * 1024 * 1024;
