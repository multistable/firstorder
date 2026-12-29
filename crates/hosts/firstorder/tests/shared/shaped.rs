// SPDX-License-Identifier: Apache-2.0
//! A test's database brought to the program's tables, as `migrate` brings its own: written once here and reached by the tests of the flow's use cases and by the built program's.

use pg::{Database, TestDatabase};

/// Brings `database` to the program's tables, access's, the board's and then the flow's, in the order that `migrate` runs their migrations, telling each the tests' two database roles, which it makes where the server lacks them: the tests' own server holds both, and one that a test started has neither.
pub(crate) async fn shaped(database: &Database) {
    let roles = TestDatabase::ROLES;
    pg::made_roles(database, roles, TestDatabase::TIMEOUTS)
        .await
        .unwrap();
    access_infrastructure::migrate(database, roles)
        .await
        .unwrap();
    board_infrastructure::migrate(database, roles)
        .await
        .unwrap();
    flow_infrastructure::migrate(database, roles).await.unwrap();
}
