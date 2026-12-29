// SPDX-License-Identifier: Apache-2.0
//! Where the server is and the token that calls it, from the program's environment or from the credentials file, and never one of each.

use std::cell::Cell;
use std::ffi::OsString;

use firstorder_client::{Filed, Reach, Source, Stop, found};
use wire::{Code, Credentials, CredentialsFile};

/// Where these tests' credentials file stands.
const PATH: &str = "/home/ada/.config/firstorder/credentials.toml";

/// The address that these tests' credentials file names, where the address is not what is tested.
const ADDRESS: &str = "http://127.0.0.1:7171";

/// The token that these tests' credentials file holds, where the token is not what is tested.
const TOKEN: &str = "fo_laptop_acme_file";

/// Returns the credentials of the server at `url` with `token`.
fn credentials(url: &str, token: &str) -> Credentials {
    Credentials {
        url: url.to_owned(),
        token: token.to_owned(),
    }
}

/// Returns the credentials file at [`PATH`], read, naming the server at `url` and holding `token`.
fn filed(url: &str, token: &str) -> Filed {
    Filed::Read {
        path: PATH.to_owned(),
        credentials: CredentialsFile {
            first: credentials(url, token),
            others: Vec::new(),
        },
    }
}

/// Returns the credentials file at [`PATH`], read, naming the server at [`ADDRESS`] and holding [`TOKEN`].
fn read() -> Filed {
    filed(ADDRESS, TOKEN)
}

/// Returns the code and the sentence of `stop`.
fn said(stop: &Stop) -> (Code, String) {
    let code = serde_json::from_value(serde_json::to_value(stop.refusal.code()).unwrap()).unwrap();
    (code, stop.refusal.to_string())
}

/// The address and the token come both from the environment, where its address is set, and else both from the credentials file: never one of each, so that a token goes only to the address that it came with.
///
/// Scenario: the server is found with both variables set; with the address set and the token only in the file; with no variable and the file read; and with the token alone set and the file read.
///
/// Expected behavior:
/// - both variables give their address and token, and the organisation that the token names, `beta`, from the variables, and the file is not read;
/// - the address alone is refused `not_signed_in`, saying that `FIRSTORDER_TOKEN` is not set, with the fix to set it or to unset `FIRSTORDER_URL`; the file is not read, so its token never goes with that address;
/// - the file alone gives its address and its token, and the organisation that its token names, `acme`, from the file;
/// - a token set alone does not go with the file's address: the file's own does.
#[test]
fn the_address_and_the_token_come_from_one_place() {
    let asked = Cell::new(0);
    let file = || {
        asked.set(asked.get() + 1);
        read()
    };
    let variable = |text: &str| Some(OsString::from(text));

    let both = found(
        variable("http://10.0.0.1:7000/"),
        variable("fo_laptop_beta_env"),
        file,
    )
    .unwrap();
    let address = found(variable("http://10.0.0.1:7000"), None, file).unwrap_err();

    assert_eq!(asked.get(), 0);
    assert_eq!(
        (both.url(), both.token(), both.source()),
        (
            "http://10.0.0.1:7000",
            "fo_laptop_beta_env",
            &Source::Variables
        )
    );
    assert_eq!(both.organisation().as_str(), "beta");
    assert_eq!(
        said(&address),
        (
            Code::NotSignedIn,
            "`FIRSTORDER_URL` is set and `FIRSTORDER_TOKEN` is not, and no call goes without a token.".to_owned()
        )
    );
    assert_eq!(
        address.fix.as_deref(),
        Some(
            "Set `FIRSTORDER_TOKEN` to a token of the server's, on one line, as the one that `up` writes to the credentials file of whoever runs it, or the one that was written to a file for an organisation's first admin as the organisation was made; or unset `FIRSTORDER_URL`, and both are read from the credentials file."
        )
    );

    let no_variable = found(None, None, file).unwrap();
    let token_alone = found(None, variable("fo_laptop_beta_env"), file).unwrap();

    let from_file = Source::File(PATH.to_owned());
    for server in [no_variable, token_alone] {
        assert_eq!(
            (server.url(), server.token(), server.source()),
            ("http://127.0.0.1:7171", "fo_laptop_acme_file", &from_file)
        );
        assert_eq!(server.organisation().as_str(), "acme");
    }
}

/// Of a credentials file that holds several credentials the first alone are called with, whether or not the others read.
///
/// Scenario: the server is found with no variable: from a file read whole, whose others hold another server's credentials; and from one whose first credentials alone read.
///
/// Expected behavior:
/// - each gives the first's address and token, from the file.
#[test]
fn the_first_credentials_of_the_file_are_called_with() {
    let first = || credentials(ADDRESS, TOKEN);
    let whole = Filed::Read {
        path: PATH.to_owned(),
        credentials: CredentialsFile {
            first: first(),
            others: vec![credentials("http://10.0.0.1:7000", "fo_laptop_beta_other")],
        },
    };
    let alone = Filed::FirstAlone {
        path: PATH.to_owned(),
        first: first(),
    };

    for file in [whole, alone] {
        let shown = format!("{file:?}");
        let server = found(None, None, || file).unwrap();
        assert_eq!(
            (server.url(), server.token(), server.source()),
            (
                "http://127.0.0.1:7171",
                "fo_laptop_acme_file",
                &Source::File(PATH.to_owned())
            ),
            "{shown}"
        );
    }
}

/// No server is named, or the file is not read, is `not_signed_in`; an address that is no `http://<host>:<port>` is `usage`, naming where it came from.
///
/// Scenario: the server is found with no variable and no file, no file where the environment names no folder, a file open to others, a file that is not read; in the variable, an address with a user in it, ones whose port is past 65535, no number, empty, missing or 0, and one with a query; and an address in the file with a path.
///
/// Expected behavior:
/// - the first four are `not_signed_in`, each with its sentence;
/// - each address is `usage`, naming its variable or its file.
#[test]
fn a_server_that_is_not_found_is_refused_with_where_it_was_looked_for() {
    let variable = |text: &str| Some(OsString::from(text));
    let refused = [
        found(None, None, || Filed::Missing(Some(PATH.to_owned()))),
        found(None, None, || Filed::Missing(None)),
        found(None, None, || Filed::Open(PATH.to_owned())),
        found(None, None, || Filed::Unread {
            path: Reach::Reached(PATH.to_owned()),
            why: "it is a folder.".to_owned(),
        }),
        found(variable("http://user@10.0.0.1:7000"), None, read),
        found(variable("http://127.0.0.1:99999"), None, read),
        found(variable("http://host:abc"), None, read),
        found(variable("http://host:"), None, read),
        found(variable("http://host"), None, read),
        found(variable("http://127.0.0.1:0"), None, read),
        found(variable("http://127.0.0.1:7171?at=1"), None, read),
        found(None, None, || filed("http://127.0.0.1:7171/v1", TOKEN)),
    ];
    let said: Vec<(Code, String)> = refused
        .iter()
        .map(|found| said(found.as_ref().unwrap_err()))
        .collect();

    assert_eq!(
        said,
        [
            (Code::NotSignedIn, format!("No server is named: `FIRSTORDER_URL` is not set, and no credentials file is at `{PATH}`.")),
            (Code::NotSignedIn, "No server is named: `FIRSTORDER_URL` is not set, and the environment names no folder to look for a credentials file in.".to_owned()),
            (Code::NotSignedIn, format!("The credentials file at `{PATH}` may be read or written by others than its owner, so it is not read.")),
            (Code::NotSignedIn, format!("The credentials file at `{PATH}` is not read: it is a folder.")),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, "The address that `FIRSTORDER_URL` holds is no `http://<host>:<port>`.".to_owned()),
            (Code::Usage, format!("The address that the credentials file at `{PATH}` holds is no `http://<host>:<port>`.")),
        ]
    );
}

/// The fix for a credentials file that is not read says to move the file away where one is reached, and to mend its folder where none can be, since nothing can be moved from a folder that its user may not enter.
///
/// Scenario: the server is found with no variable, where the file at [`PATH`] is a folder, and where that path is barred.
///
/// Expected behavior:
/// - each is `not_signed_in`, naming the path and why it is not read;
/// - each fix, whole, offers the two variables first; the first's then says to move the file away and run `firstorder up`, and the second's to make the file's folder one that this user may read and write in, and run the command again.
#[test]
fn the_fix_for_a_file_that_is_not_read_moves_it_away_or_mends_its_folder() {
    let refused = [
        (Reach::Reached(PATH.to_owned()), "it is a folder."),
        (Reach::Barred(PATH.to_owned()), "Permission denied."),
    ]
    .map(|(path, why)| {
        let why = why.to_owned();
        let stop = found(None, None, || Filed::Unread { path, why }).unwrap_err();
        (said(&stop), stop.fix.unwrap())
    });

    let sentence = |why: &str| format!("The credentials file at `{PATH}` is not read: {why}");
    assert_eq!(
        refused,
        [
            (
                (Code::NotSignedIn, sentence("it is a folder.")),
                "Set `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, or move the file away and run `firstorder up` in a git repository, which writes another.".to_owned()
            ),
            (
                (Code::NotSignedIn, sentence("Permission denied.")),
                "Set `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, or make the file's folder one that this user may read and write in, and run the command again.".to_owned()
            ),
        ]
    );
}

/// The fix for a credentials file that is open to others holds a command that a shell runs on that file as it is written, whatever the file's path holds.
///
/// Scenario: the server is found with no variable, where the file at [`PATH`] is open to others, and where one is whose path holds a space.
///
/// Expected behavior:
/// - each fix, whole, gives `chmod 600` with the file's path, the second between single quotes, and then, where others may have read the file, says to move it away and run `firstorder up`, which writes another with another token.
#[test]
fn the_fix_for_a_file_open_to_others_runs_as_written() {
    let spaced = "/home/ada/my settings/firstorder/credentials.toml";
    let fixes = [PATH, spaced].map(|path| {
        let refused = found(None, None, || Filed::Open(path.to_owned()));
        refused.unwrap_err().fix.unwrap()
    });

    assert_eq!(
        fixes,
        [
            "Let its owner alone read and write it, as `chmod 600 /home/ada/.config/firstorder/credentials.toml`; or, where others may have read it, move it away and run `firstorder up` in a git repository, which writes another, with another token.",
            "Let its owner alone read and write it, as `chmod 600 '/home/ada/my settings/firstorder/credentials.toml'`; or, where others may have read it, move it away and run `firstorder up` in a git repository, which writes another, with another token.",
        ]
    );
}

/// A token that no header can carry is `usage` as the server is found, before any call, naming its variable or its file; the library of HTTP reads what a header may carry.
///
/// Scenario: the server is found with a token holding a line break in `FIRSTORDER_TOKEN`, and with one holding a carriage return and one holding a byte of nothing in the credentials file.
///
/// Expected behavior:
/// - each is `usage`, saying that the token cannot be carried in a header, naming `FIRSTORDER_TOKEN` or the file.
#[test]
fn a_token_that_no_header_can_carry_is_refused_before_any_call() {
    let refused = [
        found(
            Some("http://10.0.0.1:7000".into()),
            Some("fo_laptop\nxxxx".into()),
            read,
        ),
        found(None, None, || filed(ADDRESS, "fo_laptop\rxxxx")),
        found(None, None, || filed(ADDRESS, "fo_laptop\0xxxx")),
    ];
    let said: Vec<(Code, String)> = refused
        .iter()
        .map(|found| said(found.as_ref().unwrap_err()))
        .collect();

    let file = (
        Code::Usage,
        format!(
            "The token that the credentials file at `{PATH}` holds cannot be carried in a header: it holds a line break, or another character that no header may."
        ),
    );
    assert_eq!(
        said,
        [
            (Code::Usage, "The token that `FIRSTORDER_TOKEN` holds cannot be carried in a header: it holds a line break, or another character that no header may.".to_owned()),
            file.clone(),
            file,
        ]
    );
}

/// A token whose text names no organisation is `usage` as the server is found, before any call, naming its variable or its file and holding nothing of the token: there is no organisation whose endpoints it could call.
///
/// Scenario: the server is found with each of four texts in `FIRSTORDER_TOKEN`, and then in the credentials file: `d3bug`, which opens as no token does; `fo_laptop_d3bug`, a token of before tokens named an organisation; `fo_laptop_D3bug_xxxx`, whose organisation's place holds a capital, which no id does; and `fo_laptop_d3bug_`, with nothing after its organisation.
///
/// Expected behavior:
/// - each is `usage`, saying that the token's text names no organisation, naming `FIRSTORDER_TOKEN` or the file;
/// - each fix is its place's own: to set the variable, or to write the file again;
/// - neither holds `d3bug`, whatever its case.
#[test]
fn a_token_that_names_no_organisation_is_refused_before_any_call() {
    let sentence = |whence: &str| {
        format!(
            "The token that {whence} holds is no token of ours: its text names no organisation."
        )
    };
    let places = [
        (
            sentence("`FIRSTORDER_TOKEN`"),
            "Set `FIRSTORDER_TOKEN` to a token of the server's, on one line, as the one that `up` writes to the credentials file of whoever runs it, or the one that was written to a file for an organisation's first admin as the organisation was made."
                .to_owned(),
        ),
        (
            sentence(&format!("the credentials file at `{PATH}`")),
            format!(
                "Set `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, or run `firstorder up` in a git repository, which writes the credentials file `{PATH}`."
            ),
        ),
    ];

    for token in [
        "d3bug",
        "fo_laptop_d3bug",
        "fo_laptop_D3bug_xxxx",
        "fo_laptop_d3bug_",
    ] {
        let refused = [
            found(
                Some("http://10.0.0.1:7000".into()),
                Some(token.into()),
                read,
            ),
            found(None, None, || filed(ADDRESS, token)),
        ];

        for (found, (sentence, fix)) in refused.iter().zip(&places) {
            let stop = found.as_ref().unwrap_err();
            assert_eq!(said(stop), (Code::Usage, sentence.clone()), "{token}");
            assert_eq!(stop.fix.as_ref(), Some(fix), "{token}");
            let written = format!("{stop:?}").to_lowercase();
            assert!(!written.contains("d3bug"), "{token}: {written}");
        }
    }
}

/// An address of TLS is told apart, in the variable and in the file: the command line speaks no TLS yet, and its fix offers no other scheme, which would carry the token in the clear.
///
/// Scenario: the server is found with `https://board.example.com` in `FIRSTORDER_URL`, and with `HTTPS://board.example.com:7443` in the credentials file.
///
/// Expected behavior:
/// - each is `usage`, saying that the command line speaks no TLS yet and calls a server over plain HTTP alone, naming its variable or its file;
/// - neither fix names a scheme.
#[test]
fn an_address_of_tls_is_told_apart_and_no_other_scheme_is_offered() {
    let refused = [
        found(Some("https://board.example.com".into()), None, read),
        found(None, None, || {
            filed("HTTPS://board.example.com:7443", TOKEN)
        }),
    ];

    let sentence = |whence: &str| {
        format!(
            "The address that {whence} holds is one of TLS, `https://`, and the command line speaks no TLS yet: it calls a server over plain HTTP alone, as the one that `up` runs."
        )
    };
    for (found, whence) in refused.iter().zip([
        "`FIRSTORDER_URL`".to_owned(),
        format!("the credentials file at `{PATH}`"),
    ]) {
        let stop = found.as_ref().unwrap_err();
        assert_eq!(said(stop), (Code::Usage, sentence(&whence)));
        let fix = stop.fix.as_deref().unwrap();
        assert!(!fix.contains("http:") && !fix.contains("https:"), "{fix}");
    }
}

/// An address and a token that are both wrong are refused in one way wherever they were found, for the address, since a token goes only to the address that it came with.
///
/// Scenario: each of an address of TLS, `https://board.example.com`, and an address with no port, `http://board.example.com`, is found with each of a token that no header can carry and a token that names no organisation; first in the variables, and then in the credentials file.
///
/// Expected behavior:
/// - each pair is `usage` for its address, in the variables and in the file, by one sentence but for the name of the place;
/// - each fix is the address's: one for an address of TLS, whatever its place, and for the other its place's own, to give the variable an address or to write the file again.
#[test]
fn an_address_and_a_token_both_wrong_are_refused_for_the_address_wherever_they_are() {
    let of_tls = |whence: &str| {
        format!(
            "The address that {whence} holds is one of TLS, `https://`, and the command line speaks no TLS yet: it calls a server over plain HTTP alone, as the one that `up` runs."
        )
    };
    let of_none =
        |whence: &str| format!("The address that {whence} holds is no `http://<host>:<port>`.");
    let variable = "`FIRSTORDER_URL`";
    let file = format!("the credentials file at `{PATH}`");
    let elsewhere = "Call a server of TLS from a client that speaks it; the card commands call only a server on plain HTTP, as the one that `up` runs on this machine.";
    let give = "Give `FIRSTORDER_URL` the server's address, as `http://127.0.0.1:7171`, which `up` says once it serves.";
    let write = format!(
        "Set `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, or run `firstorder up` in a git repository, which writes the credentials file `{PATH}`."
    );
    let addresses = [
        (
            "https://board.example.com",
            [(of_tls(variable), elsewhere), (of_tls(&file), elsewhere)],
        ),
        (
            "http://board.example.com",
            [(of_none(variable), give), (of_none(&file), write.as_str())],
        ),
    ];

    for (url, expected) in addresses {
        for token in ["fo_laptop_acme_xx\nxx", "fo_laptop_xxxx"] {
            let places = [
                found(Some(url.into()), Some(token.into()), read),
                found(None, None, || filed(url, token)),
            ];

            for (found, (sentence, fix)) in places.iter().zip(&expected) {
                let stop = found.as_ref().unwrap_err();
                assert_eq!(
                    said(stop),
                    (Code::Usage, sentence.clone()),
                    "{url} {token:?}"
                );
                assert_eq!(stop.fix.as_deref(), Some(*fix), "{url} {token:?}");
            }
        }
    }
}

/// A `Debug` of what holds the token writes no byte of it: the server found, and the credentials file read, whole or in its first credentials alone.
///
/// Scenario: the server is found from the variables with a token, and from a credentials file read that holds a token; each, the file, and a file whose first credentials alone read is written by `Debug`, plain and pretty.
///
/// Expected behavior:
/// - each holds the address or the path, and no byte of either token.
#[test]
fn no_debug_writes_the_token() {
    let holding = || filed(ADDRESS, "fo_laptop_acme_d3bugfilexxxx");
    let from_variables = found(
        Some("http://10.0.0.1:7000".into()),
        Some("fo_laptop_acme_d3bugenvxxxx".into()),
        holding,
    )
    .unwrap();
    let from_file = found(None, None, holding).unwrap();
    let alone = Filed::FirstAlone {
        path: PATH.to_owned(),
        first: credentials(ADDRESS, "fo_laptop_acme_d3bugfilexxxx"),
    };

    let written = [
        (format!("{from_variables:?}"), "http://10.0.0.1:7000"),
        (format!("{from_variables:#?}"), "http://10.0.0.1:7000"),
        (format!("{from_file:?}"), "http://127.0.0.1:7171"),
        (format!("{from_file:#?}"), "http://127.0.0.1:7171"),
        (format!("{:?}", holding()), PATH),
        (format!("{:#?}", holding()), PATH),
        (format!("{alone:?}"), PATH),
        (format!("{alone:#?}"), PATH),
    ];

    for (text, holds) in written {
        assert!(text.contains(holds), "{text}");
        assert!(!text.contains("d3bug"), "{text}");
        assert!(!text.contains("fo_laptop_"), "{text}");
    }
}
