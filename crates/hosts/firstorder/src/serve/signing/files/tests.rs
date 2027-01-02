// SPDX-License-Identifier: Apache-2.0
//! The files that the keys of the program's two parts are read from: those that are read, and each that is refused, with how it is mended and with nothing of what it holds.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use serde_json::{Value, json};
use wire::{Code, Open};

use super::super::tests::{Folder, PUBLISHED, drawn};
use super::super::{Keys, PUBLIC_HALF};
use super::{Checker, Half, Signer};
use crate::machine::private::Unfit;
use crate::refused::parts;

/// The command that makes a key's file, written out: it is run as it stands, so each of its words counts.
const MAKES: &str = "(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > signing-key.pem)";

/// The command that makes the file of an engine's key, written out.
const MAKES_ENGINES: &str = "(umask 077; set -C; openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve > order-signing-key.pem)";

/// The private half of the front's key.
const PRIVATE: Half = Half::Private(Signer::Front);

/// The public half of a key whose signatures the front takes.
const PUBLIC: Half = Half::Public(Checker::Front);

/// The command that writes a key's public half to a file, written out.
const WRITES: &str =
    "(umask 022; set -C; openssl pkey -in signing-key.pem -pubout > checking-key.pem)";

/// A user who runs the program, and is not root.
const USER: u32 = 501;

/// Another user, who is not root either.
const ANOTHER: u32 = 502;

/// Returns a refusal `usage` of the file `path`, which was opened, as [`parts`] takes one apart.
fn refusal(message: String, fix: String, path: &Path) -> (Open<Code>, String, String, Value) {
    let details = json!({ "path": path.display().to_string() });
    (Open::Known(Code::Usage), message, fix, details)
}

/// Returns `pkcs8`, a private key as the library draws one, in the form of a file that opens `BEGIN EC PRIVATE KEY`, as RFC 5915 says it and `openssl ec` writes it: its number, the name of its curve and its point.
fn in_the_other_form(pkcs8: &[u8]) -> Vec<u8> {
    let opening = [0x30, 0x77, 0x02, 0x01, 0x01, 0x04, 0x20];
    let curve = [
        0xa0, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07,
    ];
    [&opening[..], &pkcs8[36..68], &curve, &pkcs8[68..]].concat()
}

/// A key's file is read only where the user who runs the program owns it, or root, and, of a private half, where nobody else may read or write it, but the group of a file of root's, which may read it; and, of a public one, where nobody else may write it.
///
/// Scenario: a table of rights is judged for each half, of a file of the user who runs the program, of root's and of another user's, where that user is a person and where they are root, since a test's user can give no file to another.
///
/// Expected behavior:
/// - a private half is read with 600 and 400 where the program's user owns it, and with 640 and 440 too where root does; never with a right of everybody else, or one of the group to write or to run;
/// - a public half is read with 644 and 444, and not with 664 or 646;
/// - no file of another user's is read, whatever its rights, by root either, and it is told as another's before its rights are judged;
/// - rights that are wrong are told apart by whether the program's user can change them.
#[test]
fn a_keys_file_is_read_only_where_it_is_its_owners_alone() {
    let judged = |half: Half, rights: &[u32], owner, user| {
        let told = |mode: &u32| (*mode, half.others().unfit(0o100_000 | mode, owner, user));
        rights.iter().map(told).collect::<Vec<_>>()
    };
    let read = |half, rights: &[u32], owner, user| {
        let read = judged(half, rights, owner, user).into_iter();
        let read = read.filter(|(_, why)| why.is_none());
        read.map(|(mode, _)| mode).collect::<Vec<_>>()
    };
    let private = [
        0o600, 0o400, 0o640, 0o440, 0o660, 0o650, 0o604, 0o602, 0o601,
    ];
    let public = [0o644, 0o444, 0o664, 0o646];

    let of_its_own = read(PRIVATE, &private, USER, USER);
    let of_roots = [USER, 0].map(|user| read(PRIVATE, &private, 0, user));
    let publics =
        [(USER, USER), (0, USER), (0, 0)].map(|(owner, user)| read(PUBLIC, &public, owner, user));
    assert_eq!(of_its_own, [0o600, 0o400]);
    assert_eq!(of_roots, [[0o600, 0o400, 0o640, 0o440]; 2]);
    assert_eq!(publics, [[0o644, 0o444]; 3]);

    for user in [USER, 0] {
        for (half, rights) in [(PRIVATE, &private[..]), (PUBLIC, &public)] {
            let told = judged(half, rights, ANOTHER, user);
            assert!(
                told.iter().all(|(_, why)| *why == Some(Unfit::Anothers)),
                "{told:?}"
            );
        }
    }
    let shared = [(USER, USER), (0, USER), (0, 0)]
        .map(|(owner, user)| PRIVATE.others().unfit(0o604, owner, user));
    let [own, roots, own_of_root] = shared.map(Option::unwrap);
    assert_eq!(
        [own, roots, own_of_root],
        [Unfit::Shared, Unfit::SharedByRoot, Unfit::Shared]
    );
}

/// A key's file whose rights are wrong is refused with the rights to give it, and one that was given them is read; and what is no file is refused for that, whatever its rights, since a folder that is given a file's rights can be entered no more.
///
/// Scenario: a key's private half is written with each of four rights and read; its public half is read with rights that let others write it, once it is given in the place of the last key's; then the folder that holds the two, with rights that a folder has, and `/dev/null` are each read as the file of either half.
///
/// Expected behavior:
/// - the private half is read with 600 and 400, and refused `usage` with 640 and 644, with its path, the rights to give it, and the whole command that makes another key;
/// - the public half is refused `usage`, with its path and the rights to give it;
/// - the folder and the device are each refused `usage` as no file, with a fix that asks for the key's own file and names no rights.
#[test]
fn what_is_no_file_and_what_others_may_use_are_each_refused_with_how_to_mend_it() {
    let folder = Folder::new("rights");
    let [private, public] = folder.key("key");
    let given = |path: &Path, mode| fs::set_permissions(path, Permissions::from_mode(mode));
    let refused = [0o600, 0o400, 0o640, 0o644].map(|mode| {
        given(&private, mode).unwrap();
        Keys::read(&private, None).err().map(|why| parts(&why))
    });
    given(&private, 0o600).unwrap();
    given(&public, 0o666).unwrap();
    let written_by_others = Keys::read(&private, Some(&public)).unwrap_err();
    let no_files = [folder.path(), Path::new("/dev/null")].map(|path| {
        let signing = Keys::read(path, None).unwrap_err();
        let checking = Keys::read(&private, Some(path)).unwrap_err();
        (path, [signing, checking].map(|why| parts(&why)))
    });

    let [private_name, public_name] = [&private, &public].map(|path| path.display());
    let shared = Some(refusal(
        format!(
            "What `--signing-key` names, `{private_name}`, may be read or written by others than its owner."
        ),
        format!(
            "Let its owner alone read it, as `chmod 600 {private_name}`; then, where others may have read it, make another key as the user who runs this program, in a folder that holds no `signing-key.pem`, with `{MAKES}`, and give its file."
        ),
        &private,
    ));
    assert_eq!(refused, [None, None, shared.clone(), shared]);
    assert_eq!(
        parts(&written_by_others),
        refusal(
            format!(
                "What `--checking-key` names, `{public_name}`, may be written by others than its owner."
            ),
            format!("Let its owner alone write it, as `chmod 644 {public_name}`."),
            &public,
        )
    );
    for (path, told) in no_files {
        let expected = ["--signing-key", "--checking-key"].map(|flag| {
            refusal(
                format!(
                    "What `{flag}` names, `{}`, is a folder, a pipe or a device, and no file.",
                    path.display()
                ),
                format!("Give `{flag}` the path of the key's own file."),
                path,
            )
        });
        assert_eq!(told, expected);
    }
}

/// A file that the program's user cannot give the rights that it needs is refused in words that say who has to own it, or who has to change it, since rights that its owner alone gives it would lead to the same refusal, or to a file that the program cannot open.
///
/// Scenario: the refusal of a private half of another user's, of a public one of another user's, and of a private one of root's that everybody may read is each asked for by its reason, since a test's user can give no file to another.
///
/// Expected behavior:
/// - of another user's, each says that the program's user has to own it, or root: of a private half, by making another key, with the whole command, where no file of its name stands already; of a public one, by a copy;
/// - of root's, it says that root gives it to one group that the program's user is in, by `chmod 440`, and gives the command by which the program's user, and not root, makes another key, where no file of its name stands already.
#[test]
fn a_file_that_another_user_has_to_mend_is_refused_in_words_that_say_who() {
    let path = Path::new("/keys/one.pem");
    let refused = [
        (PRIVATE, Unfit::Anothers),
        (PUBLIC, Unfit::Anothers),
        (PRIVATE, Unfit::SharedByRoot),
    ]
    .map(|(half, why)| parts(&half.barred(path, why)));

    let anothers = "is another user's: neither the user who runs this program nor root owns it";
    let expected = [
        refusal(
            format!("What `--signing-key` names, `/keys/one.pem`, {anothers}."),
            format!(
                "The user who runs this program has to own the file, or root, since whoever owns it has its key. As the user who runs this program, make another key, in a folder that holds no `signing-key.pem`, with `{MAKES}`, and give its file; or, where the file is mounted, have it mounted as root's."
            ),
            path,
        ),
        refusal(
            format!("What `--checking-key` names, `/keys/one.pem`, {anothers}."),
            "The user who runs this program has to own the file, or root, since whoever owns it says which key it holds. As the user who runs this program, copy it to a new file, once you know that it holds the right key, and give the copy; or, where the file is mounted, have it mounted as root's.".to_owned(),
            path,
        ),
        refusal(
            "What `--signing-key` names, `/keys/one.pem`, may be read or written by others than root and a group that reads it.".to_owned(),
            format!(
                "As root, let one group alone read it, as `chmod 440 /keys/one.pem`, with the user who runs this program in that group, or have it mounted so; then, where others may have read it, make another key as the user who runs this program, in a folder that holds no `signing-key.pem`, with `{MAKES}`, and give its file."
            ),
            path,
        ),
    ];
    assert_eq!(refused, expected);
}

/// The file of an engine's key is read as the front's is, and is refused for the same reasons in the same words, under its own flag, and with the command that makes a file of its own name, so that nobody is told to give the engine the front's key.
///
/// Scenario: a key is read as an engine's, and then again once others may read its file; a text of no PEM is read as one, and a path where no file is; and the refusals of another user's file and of one of root's that everybody may read are each asked for by its reason, for each part.
///
/// Expected behavior:
/// - the key is read while its owner alone may read it;
/// - each refusal of the engine's names `--order-signing-key`, and is the front's, word for word, once that flag, the name of the file to make and the command that makes it are changed to the front's own;
/// - the four that ask for another key each give the whole command that makes the engine's.
#[test]
fn an_engines_key_is_read_as_the_fronts_is_and_refused_by_its_own_flag() {
    let folder = Folder::new("engines");
    let [private, _] = folder.key("key");
    let text = folder.path().join("text.key");
    fs::write(&text, "tapir\n").unwrap();
    fs::set_permissions(&text, Permissions::from_mode(0o600)).unwrap();
    let nowhere = folder.path().join("nowhere.key");
    let read = Keys::read_engines(&private).map(|_| ());
    fs::set_permissions(&private, Permissions::from_mode(0o644)).unwrap();

    let files = [&private, &text, &nowhere];
    let refused = |signer: Signer| {
        let read = files.map(|path| match signer {
            Signer::Front => Keys::read(path, None).unwrap_err(),
            Signer::Engine => Keys::read_engines(path).unwrap_err(),
        });
        let barred = [Unfit::Anothers, Unfit::SharedByRoot]
            .map(|why| Half::Private(signer).barred(&private, why));
        read.into_iter().chain(barred).map(|why| parts(&why))
    };
    let engines: Vec<_> = refused(Signer::Engine).collect();
    let fronts: Vec<_> = refused(Signer::Front).collect();

    assert!(read.is_ok());
    let as_the_fronts = engines.iter().map(|(code, message, fix, details)| {
        let own = |text: &str| {
            text.replace("--order-signing-key", "--signing-key")
                .replace("order-signing-key.pem", "signing-key.pem")
        };
        let details: Value = serde_json::from_str(&own(&details.to_string())).unwrap();
        (code.clone(), own(message), own(fix), details)
    });
    assert_eq!(as_the_fronts.collect::<Vec<_>>(), fronts);
    for (_, message, _, _) in &engines {
        assert!(
            message.starts_with("What `--order-signing-key` names"),
            "{message}"
        );
    }
    let making = engines
        .iter()
        .map(|(_, _, fix, _)| fix.contains(MAKES_ENGINES));
    assert_eq!(making.collect::<Vec<_>>(), [true, true, false, true, true]);
}

/// What a flag gives by which no file is opened is never said back, since it may be a key's own text, given in its file's place.
///
/// Scenario: a path where no file is is read as the file of the key that signs, and then of the key that signs nothing.
///
/// Expected behavior:
/// - each is refused `usage`, with the flag under `argument`, the system's own words and a fix that asks for a file's path, and with the path nowhere.
#[test]
fn what_names_no_file_that_can_be_read_is_not_said_back() {
    let folder = Folder::new("nowhere");
    let [private, _] = folder.key("key");
    let nowhere = folder.path().join("nowhere.key");
    let refused = [
        Keys::read(&nowhere, None).unwrap_err(),
        Keys::read(&private, Some(&nowhere)).unwrap_err(),
    ];

    let expected = ["--signing-key", "--checking-key"].map(|flag| {
        (
            Open::Known(Code::Usage),
            format!("What `{flag}` names cannot be read: No such file or directory (os error 2)."),
            format!(
                "Give `{flag}` the path of a file, and never a key's own text: a file that the user who runs this program owns, or root, and that this user may read."
            ),
            json!({ "argument": flag }),
        )
    });
    assert_eq!(refused.map(|why| parts(&why)), expected);
}

/// A file that holds no such key is refused, by its path, with how to make one and with nothing of what it holds.
///
/// Scenario: as the key that signs are given a key's public half, a key in the form that opens `BEGIN EC PRIVATE KEY`, whose number and point are one key of the curve, and a text of no PEM; and as the key that signs nothing, a key's private half, which its owner alone may write, and the published key's public half with the last bit of its point turned, which is no point of the curve.
///
/// Expected behavior:
/// - each is refused `usage`, since it holds no such key of P-256, with its path and the whole command that makes one, whose curve is asked for by its name, or that writes a public half, where no file of the name that it writes stands already;
/// - no refusal holds a line of the file.
#[test]
fn a_file_that_holds_no_such_key_is_refused_with_none_of_it() {
    let folder = Folder::new("keyless");
    let [private, public] = folder.key("key");
    let [own, _] = drawn();
    let other = in_the_other_form(&own);
    let (method, random) = (&ECDSA_P256_SHA256_FIXED_SIGNING, SystemRandom::new());
    let pair =
        EcdsaKeyPair::from_private_key_and_public_key(method, &other[7..39], &other[56..], &random);
    assert!(pair.is_ok(), "the other form holds a key");
    let other = folder.written("other.key", "EC PRIVATE KEY", &other, 0o600);
    let text = folder.path().join("text.key");
    fs::write(&text, "tapir\nokapiwords\n").unwrap();
    for path in [&public, &text] {
        fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
    }
    let mut point = hex::decode(PUBLISHED.concat()).unwrap();
    point[63] ^= 1;
    let off = [&PUBLIC_HALF[..], &[4], &point].concat();
    let off = folder.written("off.pub", "PUBLIC KEY", &off, 0o644);

    let no_private = [&public, &other, &text].map(|path| (path, Keys::read(path, None)));
    let no_public = [&private, &off].map(|path| (path, Keys::read(&private, Some(path))));

    let private_fix = format!(
        "Make one, in a folder that holds no `signing-key.pem`, with `{MAKES}`, and give its file."
    );
    let public_fix = format!(
        "Write one from the key's own file, as `{WRITES}` does in a folder that holds `signing-key.pem` and no `checking-key.pem`, and give what it writes."
    );
    let is_none = [
        "holds no private key of P-256 in PEM, as PKCS#8 with its public half",
        "holds no public key of P-256 in PEM",
    ];
    let cases = no_private
        .into_iter()
        .map(|case| (case, "--signing-key", is_none[0], &private_fix))
        .chain(
            no_public
                .into_iter()
                .map(|case| (case, "--checking-key", is_none[1], &public_fix)),
        );
    for ((path, read), flag, why, fix) in cases {
        let refused = parts(&read.unwrap_err());
        let message = format!("What `{flag}` names, `{}`, {why}.", path.display());
        assert_eq!(refused, refusal(message, fix.clone(), path));
        let held = fs::read_to_string(path).unwrap();
        let said = format!("{refused:?}");
        assert!(!said.contains(held.lines().nth(1).unwrap()), "{said}");
    }
}
