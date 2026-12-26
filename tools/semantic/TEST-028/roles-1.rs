/// Every default role holds, and every relation gives, exactly what the golden file says, and every permission is personal, of the configuration and given by a relation exactly where it says, for every permission of the list.
///
/// Scenario: for each permission of the published list, in its order, the default roles that hold it, the relations that give it, and whether it is personal, of the configuration and given by a relation are written as the file writes a line.
///
/// Expected behavior:
/// - the lines are those of `roles.txt`, in its order: 73 of them, one for each permission.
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

    assert_eq!(golden.len(), 73);
    assert_eq!(judged, golden);
}
