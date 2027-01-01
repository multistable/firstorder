// SPDX-License-Identifier: Apache-2.0
//! The reads of the repositories that an organisation's policy lists, as `serve` answers them: a page of them and one, to the tokens of their own organisation alone, a laptop's and an automation's; and the commands that print them, `repository list` and `repository get`.

use serde_json::{Value, json};

use crate::calls::{beta, kept_token, place, repositories_of, served};
use crate::cards::served::commanded;
use crate::endpoints::runners::defined;
use crate::organisations::automation_made;
use crate::policy::with_repositories;
use crate::serve::{LOCAL, fresh, local};

/// The definitions of what the reads of the repositories answer, as the repository holds them.
const REPOSITORIES: &str = include_str!("../../../../../../../contracts/repositories.json");

/// Returns the id of each repository that `answer`, a page of them, lists.
fn ids(answer: &Value) -> Vec<&str> {
    let items = answer["result"]["items"].as_array().unwrap();
    items
        .iter()
        .map(|repository| repository["id"].as_str().unwrap())
        .collect()
}

/// The first admin of an organisation lists its repositories by a laptop's live token of it, a page at a time, and reads one as the list gives it, with what it leaves out and what of that is not known; an automation of the organisation's is answered the same; and neither a token of another organisation nor whoever lacks the permission reads any.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy that lists `acme/Web.site`, whose entry gives each key and the id `site`, and then `acme/core`, whose entry gives its name alone, and that lists `alan@example.com` as a reporter; `automation create` makes an automation there, and the organisation `beta` is made with a live token of its own. `local`'s token lists the repositories with no query, and then one at a time, the second page by the first's `after`; it reads `core`, and `missing`, which no repository is; the automation's lists them and reads `core`; `beta`'s lists those of `local`, and so does a laptop's of `alan@example.com`.
///
/// Expected behavior:
/// - the whole list is 200, and holds `core` and then `site`, the first with its name alone and with its number and what it requires left out, from `forge` with no value;
/// - the first page of one holds `core`, whose id is its `after`, and the page after that id holds `site`;
/// - `core` is 200, and is the object that the list gives; `missing` is 404 `no_object`; `beta`'s is 404 `no_organisation`; and the reporter's is 403 `not_permitted`, whose details name `repository.read`;
/// - the automation's two answers are the admin's, word for word;
/// - each answer is one that the contract defines for it.
#[tokio::test]
async fn an_organisations_repositories_are_listed_and_read_by_its_own_tokens_alone() {
    let test = fresh().await;
    let policy = with_repositories("repositories read");
    let server = served(&test, &policy, "repositories", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    let automation = automation_made(&test, LOCAL, &place("repositories-token").join("token"));
    let reporter = kept_token(&local(&test), LOCAL, "alan@example.com").await;
    let theirs = beta(&test, &policy).await;

    let ours = |rest: &str| repositories_of(LOCAL, listen, &token, rest);
    let (whole, first) = (ours(""), ours("?limit=1"));
    let after = first.1["result"]["after"].as_str().unwrap();
    let second = ours(&format!("?limit=1&after={after}"));
    let (core, missing) = (ours("/core"), ours("/missing"));
    let by_it = ["", "/core"].map(|rest| repositories_of(LOCAL, listen, &automation, rest));
    let [foreign, refused] =
        [&theirs, &reporter].map(|token| repositories_of(LOCAL, listen, token, ""));
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), expected, definition) in [
        (&whole, 200, "ListAnswered"),
        (&first, 200, "ListAnswered"),
        (&second, 200, "ListAnswered"),
        (&core, 200, "ReadAnswered"),
        (&missing, 404, "Refused"),
        (&foreign, 404, "Refused"),
        (&refused, 403, "Refused"),
    ] {
        assert_eq!(*status, expected, "{answer}");
        assert!(defined(REPOSITORIES, definition, answer), "{answer}");
    }
    assert_eq!(ids(&whole.1), ["core", "site"]);
    let bare = &whole.1["result"]["items"][0];
    assert_eq!(bare["spec"], json!({"name": "acme/core"}));
    let from_the_forge = json!({"from": "forge"});
    assert_eq!(
        [&bare["defaults"]["forge_id"], &bare["defaults"]["required"]],
        [&from_the_forge, &from_the_forge]
    );
    assert_eq!(ids(&first.1), ["core"]);
    assert_eq!(first.1["result"]["after"], "core");
    assert_eq!(ids(&second.1), ["site"]);
    assert_eq!(&core.1["result"], bare);
    assert_eq!(by_it, [whole, core]);
    assert_eq!(missing.1["error"]["code"], "no_object");
    assert_eq!(foreign.1["error"]["code"], "no_organisation");
    let error = &refused.1["error"];
    assert_eq!(
        [&error["code"], &error["details"]["permission"]],
        ["not_permitted", "repository.read"]
    );
}

/// `repository list` prints the repositories as the server answers them, and offers the line that lists the next; and `repository get` prints one.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy that lists the repositories `site` and `core`; the built program runs `repository list --limit 1` by the first token, and then the one line that it offers; and then `repository get site`.
///
/// Expected behavior:
/// - each exits 0 with one line, admitted by the contract;
/// - the first lists `core` and offers one line, which lists `site` and offers nothing;
/// - the last is `site` as the second page lists it.
#[tokio::test]
async fn the_program_lists_the_repositories_and_gets_one() {
    let test = fresh().await;
    let policy = with_repositories("repositories listed");
    let server = served(&test, &policy, "repositories listed", &[]);

    let first = commanded(&server, &["repository", "list", "--limit", "1"]);
    let next = first.1["next_actions"][0]["command"].as_str().unwrap();
    let second = commanded(&server, &next.split(' ').skip(1).collect::<Vec<_>>());
    let site = commanded(&server, &["repository", "get", "site"]);
    drop(server);
    test.remove().await.unwrap();

    for ((exit, said), definition) in [
        (&first, "ListAnswered"),
        (&second, "ListAnswered"),
        (&site, "ReadAnswered"),
    ] {
        assert_eq!(*exit, Some(0), "{said}");
        assert!(defined(REPOSITORIES, definition, said), "{said}");
    }
    assert_eq!(ids(&first.1), ["core"]);
    assert_eq!(first.1["next_actions"].as_array().map(Vec::len), Some(1));
    assert_eq!(ids(&second.1), ["site"]);
    assert_eq!(second.1["next_actions"], json!([]));
    assert_eq!(site.1["result"], second.1["result"]["items"][0]);
}
