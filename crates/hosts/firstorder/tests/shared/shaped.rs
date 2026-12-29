// SPDX-License-Identifier: Apache-2.0
//! A test's database brought to the program's tables, as `migrate` brings its own: written once here and reached by the tests of the flow's use cases and by the built program's.

use pg::{Database, DatabaseRoles};

/// Brings `database` to the program's tables, access's, the board's and then the flow's, in the order that `migrate` runs their migrations, each as the role that the test connects as.
pub(crate) async fn shaped(database: &Database) {
    let role = database.role();
    let roles = DatabaseRoles {
        callers: &role,
        platform: &role,
    };
    access_infrastructure::migrate(database, roles)
        .await
        .unwrap();
    board_infrastructure::migrate(database, roles)
        .await
        .unwrap();
    flow_infrastructure::migrate(database, roles).await.unwrap();
}
