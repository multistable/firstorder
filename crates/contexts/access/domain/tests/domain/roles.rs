// SPDX-License-Identifier: Apache-2.0
//! The default roles, what each relation gives, and whether each permission is personal, of the configuration and given by a relation, pinned against the whole list of permissions by one golden file.

use std::collections::BTreeSet;

use firstorder_access_domain::{DefaultRole, Relation};
use wire::access::Permission;

/// What the published list gives a maintainer, in its order: every permission of a board's roles, the board's own object, its channels, its webhooks and its grants, and none that a relation alone gives.
const MAINTAINER: &[Permission] = &[
    Permission::CardRead,
    Permission::CardCreate,
    Permission::CardComment,
    Permission::CardEdit,
    Permission::CardMove,
    Permission::CardTake,
    Permission::CardAssign,
    Permission::CardTag,
    Permission::CardClose,
    Permission::CardReopen,
    Permission::CardOwn,
    Permission::CardAnswer,
    Permission::CardSplit,
    Permission::CardNote,
    Permission::CardLink,
    Permission::CardAttach,
    Permission::CardAsk,
    Permission::CardCheck,
    Permission::CardProof,
    Permission::CardAccept,
    Permission::CardDecline,
    Permission::CardWaive,
    Permission::CardRaise,
    Permission::CardPause,
    Permission::CardRedact,
    Permission::CardTagGuarded,
    Permission::CardVerdict,
    Permission::CardQuarantine,
    Permission::CardClear,
    Permission::CardPass,
    Permission::PlanBrief,
    Permission::PlanAccept,
    Permission::PrivateRead,
    Permission::TranscriptRead,
    Permission::LakeRead,
    Permission::LakeReadFenced,
    Permission::BoardRead,
    Permission::BoardManage,
    Permission::ChannelManage,
    Permission::ChannelPause,
    Permission::WebhookManage,
    Permission::GrantGive,
    Permission::GrantRevoke,
    Permission::PolicyRead,
];

/// Returns `permission` as the published list names it.
fn named(permission: Permission) -> String {
    serde_json::to_value(permission)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}

/// Returns `relation` as the golden file writes it.
fn written(relation: Relation) -> &'static str {
    match relation {
        Relation::Owner => "owner",
        Relation::Engineer => "engineer",
        Relation::Reporter => "reporter",
        Relation::Holder => "holder",
        Relation::Addressee => "addressee",
    }
}

/// Returns `words` joined by commas, or `-` where there are none.
fn listed(words: &[&str]) -> String {
    if words.is_empty() {
        "-".to_owned()
    } else {
        words.join(",")
    }
}

/// Every default role holds, and every relation gives, exactly what the golden file says, and every permission is personal, of the configuration and given by a relation exactly where it says, for every permission of the list.
///
/// Scenario: for each permission of the published list, in its order, the default roles that hold it, the relations that give it, and whether it is personal, of the configuration and given by a relation are written as the file writes a line.
///
/// Expected behavior:
/// - the lines are those of `roles.txt`, in its order, one for each permission.
#[test]
fn every_permission_is_held_given_and_published_as_the_golden_file_says() {
    let golden: Vec<&str> = include_str!("roles.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let judged: Vec<String> = Permission::ALL
        .iter()
        .map(|permission| {
            let roles: Vec<&str> = DefaultRole::ALL
                .iter()
                .filter(|role| role.permissions().contains(permission))
                .map(|role| role.id())
                .collect();
            let relations: Vec<&str> = Relation::ALL
                .iter()
                .filter(|relation| relation.gives().contains(permission))
                .map(|relation| written(*relation))
                .collect();
            let published: Vec<&str> = [
                (permission.personal(), "personal"),
                (permission.configuration(), "configuration"),
                (permission.by_relation(), "by_relation"),
            ]
            .into_iter()
            .filter_map(|(is, name)| is.then_some(name))
            .collect();
            format!(
                "{} {} {} {}",
                named(*permission),
                listed(&roles),
                listed(&relations),
                listed(&published)
            )
        })
        .collect();

    assert_eq!(golden.len(), Permission::ALL.len());
    assert_eq!(judged, golden);
}

/// A board's role holds no permission that its board's maintainer lacks, so that a maintainer may give each one on their own board; and `admin` holds every permission.
///
/// Scenario: the maintainer's set is compared with the permissions that the published list gives a maintainer, written here, none of which a relation alone gives; each other board's role is compared with that list; then `admin`'s with the whole list.
///
/// Expected behavior:
/// - the maintainer holds those and no other;
/// - the engineer's, the reporter's, the viewer's and the guest's are each within them;
/// - `admin` holds every permission of the list.
#[test]
fn a_maintainer_holds_what_each_board_role_holds_and_admin_holds_all() {
    let maintainer: BTreeSet<Permission> = MAINTAINER.iter().copied().collect();

    assert_eq!(DefaultRole::Maintainer.permissions(), maintainer);

    for role in [
        DefaultRole::Engineer,
        DefaultRole::Reporter,
        DefaultRole::Viewer,
        DefaultRole::Guest,
    ] {
        assert!(role.permissions().is_subset(&maintainer), "{role:?}");
    }
    let every: BTreeSet<Permission> = Permission::ALL.iter().copied().collect();
    assert_eq!(DefaultRole::Admin.permissions(), every);
}

/// Each default role is listed once with its own id, as a grant names it, and each relation once, so that the golden file reads them all, a relation that gives nothing among them.
///
/// Scenario: the ids of every default role, and the words of every relation, are read in the order of their lists.
///
/// Expected behavior:
/// - the roles are `admin`, `member`, `maintainer`, `engineer`, `reporter`, `viewer` and `guest`;
/// - the relations are `owner`, `engineer`, `reporter`, `holder` and `addressee`.
#[test]
fn each_default_role_and_each_relation_is_listed_once() {
    let ids: Vec<&str> = DefaultRole::ALL.iter().map(|role| role.id()).collect();
    let relations: Vec<&str> = Relation::ALL
        .iter()
        .map(|relation| written(*relation))
        .collect();

    assert_eq!(
        ids,
        [
            "admin",
            "member",
            "maintainer",
            "engineer",
            "reporter",
            "viewer",
            "guest"
        ]
    );
    assert_eq!(
        relations,
        ["owner", "engineer", "reporter", "holder", "addressee"]
    );
}
