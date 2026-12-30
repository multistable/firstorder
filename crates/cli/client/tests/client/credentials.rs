// SPDX-License-Identifier: Apache-2.0
//! Where the server is and the token that calls it, from the program's environment or from the credentials file, and never one of each.

use std::cell::Cell;
use std::ffi::OsString;

use firstorder_client::{Filed, Reach, Source, Stop, address, found};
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

/// Returns why no server at `url` is called with `token`, from the variables and then from the credentials file at [`PATH`], with nothing of the other place named.
fn refused(url: &str, token: &str) -> [Stop; 2] {
    [
        found(Some(url.into()), Some(token.into()), read),
        found(None, None, || filed(url, token)),
    ]
    .map(|found| *found.unwrap_err())
}

/// Returns the refusal, `usage`, that each of the two places gives of its address, by `sentence`, which is handed the place, and by `fix`, or else the place's own.
fn of_an_address(sentence: impl Fn(&str) -> String, fix: Option<&str>) -> [Stop; 2] {
    let file = format!("the credentials file at `{PATH}`");
    let write = format!(
        "Set `FIRSTORDER_URL` and `FIRSTORDER_TOKEN`, or run `firstorder up` in a git repository, which writes the credentials file `{PATH}`."
    );
    let give = "Give `FIRSTORDER_URL` the server's address, as `https://<host>`, or as `http://127.0.0.1:7171`, which `up` says once it serves.";
    [("`FIRSTORDER_URL`", give), (&file, &write)]
        .map(|(whence, own)| Stop::new(Code::Usage, &sentence(whence), fix.unwrap_or(own)))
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
        variable("https://board.example.com/"),
        variable("fo_laptop_beta_env"),
        file,
    )
    .unwrap();
    let address = found(variable("https://board.example.com"), None, file).unwrap_err();

    assert_eq!(asked.get(), 0);
    assert_eq!(
        (both.url(), both.token(), both.source()),
        (
            "https://board.example.com",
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
            others: vec![credentials(
                "https://board.example.com",
                "fo_laptop_beta_other",
            )],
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

/// No server is named, or the file is not read, is `not_signed_in`.
///
/// Scenario: the server is found with no variable and no file, no file where the environment names no folder, a file open to others, and a file that is not read.
///
/// Expected behavior:
/// - each is `not_signed_in`, with its sentence.
#[test]
fn a_server_that_is_not_found_is_refused_with_where_it_was_looked_for() {
    let refused = [
        found(None, None, || Filed::Missing(Some(PATH.to_owned()))),
        found(None, None, || Filed::Missing(None)),
        found(None, None, || Filed::Open(PATH.to_owned())),
        found(None, None, || Filed::Unread {
            path: Reach::Reached(PATH.to_owned()),
            why: "it is a folder.".to_owned(),
        }),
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
        ]
    );
}

/// A server's address is one of TLS, with a port or without, or one of plain HTTP at a loopback address and its port, and is written again from what was read of it.
///
/// Scenario: an address is read of each: of TLS by a name, by a name in capitals under a scheme in capitals, with a port, with a `/` after it, by an address of IPv4 and by one of IPv6; and of plain HTTP at two loopback addresses of IPv4 and at the one of IPv6, one of them with a `/` after it, and one with a port written with a zero before it.
///
/// Expected behavior:
/// - each is the address, its scheme in small letters, with no `/` after it, and its port as a number is written.
#[test]
fn an_address_is_one_of_tls_or_one_of_the_loopback() {
    for (text, read) in [
        ("https://board.example.com", "https://board.example.com"),
        ("HTTPS://Board.example.com", "https://Board.example.com"),
        (
            "https://board.example.com:7443",
            "https://board.example.com:7443",
        ),
        ("https://board.example.com/", "https://board.example.com"),
        ("https://10.0.0.1:7443", "https://10.0.0.1:7443"),
        ("https://[2001:db8::1]:7443/", "https://[2001:db8::1]:7443"),
        ("http://127.0.0.1:7171", "http://127.0.0.1:7171"),
        ("http://127.1.2.3:7171/", "http://127.1.2.3:7171"),
        ("http://[::1]:7171", "http://[::1]:7171"),
        ("http://127.0.0.1:07171", "http://127.0.0.1:7171"),
    ] {
        assert_eq!(address(text).as_deref(), Some(read), "{text}");
    }
}

/// An address that is not written as a server's is `usage`, naming where it came from, and its fix says how one is written, over TLS and on this machine.
///
/// Scenario: the server is found with each of these in `FIRSTORDER_URL`, and then in the credentials file: over plain HTTP at a loopback address, ones whose port is past 65535, no number, empty, missing or 0, and ones with a path, a query and a fragment; over TLS, ones whose port is past 65535, empty or 0, ones with a user, a path, a query and a fragment, and one whose host no certificate can name; one of plain HTTP whose user is written as the loopback address, and whose host is another; one with no host; one of each kind with a word between an address of IPv6 and its port; one of another scheme; one with no scheme; and one that is no address at all.
///
/// Expected behavior:
/// - each is refused whole by one sentence but for the name of its place, and with that place's own fix.
#[test]
fn an_address_that_is_not_written_as_a_servers_is_refused() {
    let expected = of_an_address(
        |whence| {
            format!(
                "The address that {whence} holds is neither `https://<host>`, with a port or without, nor `http://<loopback address>:<port>`."
            )
        },
        None,
    );
    for url in [
        "http://127.0.0.1:99999",
        "http://127.0.0.1:abc",
        "http://127.0.0.1:",
        "http://127.0.0.1",
        "http://127.0.0.1:0",
        "http://127.0.0.1:7171/v1",
        "http://127.0.0.1:7171?at=1",
        "http://127.0.0.1:7171#at",
        "https://board.example.com:99999",
        "https://board.example.com:",
        "https://board.example.com:0",
        "https://user@board.example.com",
        "https://board.example.com/v1",
        "https://board.example.com?at=1",
        "https://board.example.com#at",
        "https://board..example.com",
        "http://127.0.0.1@board.example.com:80",
        "https://:7443",
        "https://[2001:db8::1]junk.example:443",
        "http://[::1]junk:7171",
        "ftp://board.example.com",
        "board.example.com:7443",
        "no address",
    ] {
        assert_eq!(refused(url, TOKEN), expected, "{url}");
    }
}

/// An address of plain HTTP whose host is anything but a loopback address is refused before a token goes there in the clear: it is judged by the address that would be called, read as one, and never by how its text opens.
///
/// Scenario: the server is found with each of these hosts over plain HTTP, in `FIRSTORDER_URL` and then in the credentials file: a name; `localhost`; a name that opens as the loopback address does; the address that stands for every one of a machine's; one of a private network, with a port and with none; that same one written as an address of IPv6; the loopback address in a short form that only some programs read; and the address of IPv6 that stands for every one.
///
/// Expected behavior:
/// - each is refused whole, by one sentence but for the name of its place, which says that a token would go in the clear;
/// - each fix gives an address of TLS, and a loopback address by its number, since a name, `localhost` among them, is taken for none.
#[test]
fn plain_http_is_spoken_to_a_loopback_address_alone() {
    let expected = of_an_address(
        |whence| {
            format!(
                "The address that {whence} holds is one of plain HTTP, `http://`, whose host is no loopback address, so a token would go there in the clear, and none is sent."
            )
        },
        Some(
            "Name the server by its address of TLS, as `https://<host>`. This program's own server speaks plain HTTP alone, so TLS is ended before it, by a proxy or a cluster's way in. Where it runs on this machine, name it by a loopback address, as `http://127.0.0.1:7171`: a name, `localhost` among them, is taken for none.",
        ),
    );
    for host in [
        "board.example.com:80",
        "localhost:7171",
        "127.0.0.1.board.example.com:80",
        "0.0.0.0:7171",
        "10.0.0.1:80",
        "10.0.0.1",
        "[::ffff:10.0.0.1]:80",
        "127.1:80",
        "[::]:7171",
    ] {
        assert_eq!(
            refused(&format!("http://{host}"), TOKEN),
            expected,
            "{host}"
        );
    }
}

/// An address and a token that are both wrong are refused in one way wherever they were found, for the address, since a token goes only to the address that it came with.
///
/// Scenario: an address of plain HTTP at a name, and one over TLS with a path, are each found with a token that no header can carry and with one that names no organisation; first in the variables, and then in the credentials file.
///
/// Expected behavior:
/// - each pair is refused as its address is with a token that is one, whichever place holds them.
#[test]
fn an_address_and_a_token_both_wrong_are_refused_for_the_address_wherever_they_are() {
    for url in ["http://board.example.com", "https://board.example.com/v1"] {
        for token in ["fo_laptop_acme_xx\nxx", "fo_laptop_xxxx"] {
            assert_eq!(refused(url, token), refused(url, TOKEN), "{url} {token:?}");
        }
    }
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
/// Scenario: the server is found with a token that holds a line break, one that holds a carriage return and one that holds a byte of nothing, each in `FIRSTORDER_TOKEN`, and then in the credentials file.
///
/// Expected behavior:
/// - each is `usage`, saying that the token cannot be carried in a header, naming `FIRSTORDER_TOKEN` or the file.
#[test]
fn a_token_that_no_header_can_carry_is_refused_before_any_call() {
    let expected = [
        "`FIRSTORDER_TOKEN`".to_owned(),
        format!("the credentials file at `{PATH}`"),
    ]
    .map(|whence| {
        let sentence = format!(
            "The token that {whence} holds cannot be carried in a header: it holds a line break, or another character that no header may."
        );
        (Code::Usage, sentence)
    });

    for token in ["fo_laptop\nxxxx", "fo_laptop\rxxxx", "fo_laptop\0xxxx"] {
        let said = refused(ADDRESS, token).map(|stop| said(&stop));
        assert_eq!(said, expected, "{token:?}");
    }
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
        for (stop, (sentence, fix)) in refused(ADDRESS, token).iter().zip(&places) {
            assert_eq!(said(stop), (Code::Usage, sentence.clone()), "{token}");
            assert_eq!(stop.fix.as_ref(), Some(fix), "{token}");
            let written = format!("{stop:?}").to_lowercase();
            assert!(!written.contains("d3bug"), "{token}: {written}");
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
        Some("https://board.example.com".into()),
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
        (format!("{from_variables:?}"), "https://board.example.com"),
        (format!("{from_variables:#?}"), "https://board.example.com"),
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
