// SPDX-License-Identifier: Apache-2.0
//! The exchange (of a code), as a context above asks for it, against law 36 of `docs/spec/landing.md`. Every code here is made up, and no failed assertion writes one.

use std::future::ready;
use std::sync::{Arc, Mutex};

use firstorder_landing_application::{
    AccountId, AccountSort, AppExchange, Covers, ForgeCode, InstallationAccount, InstallationId,
    Owned, Unowned,
};
use landing_ports::Exchange;

/// A stand-in for the forge that says that the first installation that it is asked about is the person's, and then that the code is spent, and keeps each question.
#[derive(Clone, Default)]
struct Once(Arc<Mutex<Vec<(ForgeCode, InstallationId)>>>);

impl Exchange for Once {
    fn exchange(
        &self,
        code: &ForgeCode,
        installation: InstallationId,
    ) -> impl Future<Output = Result<Owned, Unowned>> + Send {
        let mut asked = self.0.lock().unwrap();
        asked.push((code.clone(), installation));
        ready(if asked.len() == 1 {
            Ok(theirs())
        } else {
            Err(Unowned::Lost)
        })
    }
}

/// Returns what the stand-in says of the installation that is the person's.
fn theirs() -> Owned {
    Owned {
        account: InstallationAccount {
            id: AccountId::numbered(42),
            name: "octo-org".parse().unwrap(),
            sort: AccountSort::Organisation,
        },
        covers: Covers::Chosen,
    }
}

/// An exchange hands the forge the code and the installation as they came, once, and what the forge answers is what whoever asked is told.
///
/// Scenario: a made-up code is exchanged for the installation 7, and then again, and the forge says that the installation is the person's, and then that the code is spent.
///
/// Expected behavior:
/// - the first answer is the account as the forge says it, and the second that the code is lost;
/// - the forge was asked twice, each time with that code and that installation.
#[tokio::test]
async fn whose_an_installation_is_is_what_the_forge_answers() {
    let forge = Once::default();
    let exchange = AppExchange::new(forge.clone());
    let code = ForgeCode::read("made-up-code").unwrap();
    let installation = InstallationId::numbered(7);

    let first = exchange.owned(&code, installation).await;
    let second = exchange.owned(&code, installation).await;

    assert_eq!(first, Ok(theirs()));
    assert_eq!(second, Err(Unowned::Lost));
    let asked = forge.0.lock().unwrap();
    assert_eq!(asked.len(), 2);
    let as_they_came = asked.iter().all(|one| *one == (code.clone(), installation));
    assert!(as_they_came, "another code or installation was asked about");
}

/// A code is any text but the empty one, and its `Debug` writes nothing of it.
///
/// Scenario: a code is read of the empty text, and of a made-up text with a space, a `&` and a letter that is not of ASCII in it.
///
/// Expected behavior:
/// - the empty text is none;
/// - the other is a code whose text is that text, and whose `Debug` is `ForgeCode(…)`.
#[test]
fn a_code_is_any_text_but_the_empty_one_and_its_debug_writes_none_of_it() {
    assert!(ForgeCode::read("").is_none(), "the empty text is a code");

    let text = "made up&codé";
    let code = ForgeCode::read(text).unwrap();

    assert!(code.reveal() == text, "the code is another");
    assert!(format!("{code:?}") == "ForgeCode(…)", "it is written");
}
