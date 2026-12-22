// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres with one call twisted, as the ports' suite twists a store: so a test brings about an order or a failure that the store on Postgres gives only at a moment that no test chooses.

use board_infrastructure::PostgresStore;
use firstorder_board_application::Store;

pub(crate) use board_ports::suite::Twisted;

/// Which call the store on Postgres, twisted, twists, and how.
pub(crate) type Twist = board_ports::suite::Twist<<PostgresStore as Store>::Unit>;
