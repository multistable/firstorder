// SPDX-License-Identifier: Apache-2.0
//! The lines that the chart of a cell passes the program, those of `serve` and that of `migrate`, as the program's own reader takes them, and those of `serve` as each starts its part: they are read from the chart's rendered copies, all four of them, which the repository keeps beside the chart.

use std::ffi::OsString;

use firstorder_cli::takes;
use firstorder_cli::testing::{answered_json, program};
use serde_json::{Value, json};

/// What the chart renders from its own `values.yaml`, whose database roles log in by password and which gives no secret of the forge's app and names no issuer.
const BY_PASSWORD: &str =
    include_str!("../../../../../../charts/firstorder/ci/rendered/values.yaml");

/// What it renders for a cell whose three database roles log in by a token, whose people sign in at an issuer and whose pools two more vouch for, and which gives no such secret either.
const BY_TOKEN: &str = include_str!("../../../../../../charts/firstorder/ci/rendered/cell.yaml");

/// What it renders for each of two cells that give both secrets of the forge's app: the first names no issuer, and the second names one.
const BY_SECRETS: [&str; 2] = [
    include_str!("../../../../../../charts/firstorder/ci/rendered/example.yaml"),
    include_str!("../../../../../../charts/firstorder/ci/rendered/yaml-words.yaml"),
];

/// The three flags that tell the front of an issuer.
const ISSUER: [&str; 3] = ["--issuer", "--client", "--public-address"];

/// Each flag that the chart passes and the program does not take yet, after the place of the line that gives it: that of the client secret of the forge's app. One that the program comes to take is dropped from here, and from what the chart's page says is not built.
const UNTAKEN: [(usize, &str); 1] = [(0, "--client-secret")];

/// Returns the words of each list of `args` that `rendered` gives a container, in their order, and each word with no quotes around it.
fn passed(rendered: &str) -> Vec<Vec<OsString>> {
    let word = |line: &str| Some(line.trim().strip_prefix("- ")?.trim_matches('"').into());
    let words = |list: &str| list.lines().map_while(word).collect();
    rendered.split(" args:\n").skip(1).map(words).collect()
}

/// Returns which of `lines` hold `word`, each by its place.
fn holding(lines: &[Vec<OsString>], word: &str) -> Vec<usize> {
    let holds = |line: &usize| lines[*line].contains(&word.into());
    (0..lines.len()).filter(holds).collect()
}

/// Returns whether the program takes each of `lines`.
fn taken(lines: &[Vec<OsString>]) -> Vec<bool> {
    lines.iter().map(|line| takes(line)).collect()
}

/// Returns `line`, which holds `flag`, without it and the word after it.
fn without(line: &[OsString], flag: &str) -> Vec<OsString> {
    let at = line.iter().position(|word| word == flag).unwrap();
    let mut less = line.to_vec();
    less.drain(at..at + 2);
    less
}

/// The program takes each line that its chart passes it, as the chart renders it for database roles that log in by password, and for ones that log in by a token in a cell that names an issuer; and a chart that passed a flag that the program does not take would be told.
///
/// Scenario: the `args` of each container are read from what the chart renders from its own `values.yaml`, and from what it renders for a cell whose three database roles log in by a token and whose people sign in at an issuer, and the program's own reader is asked whether it takes them; then the same, where the first writes `--measures` for `--metrics`, and where the second writes `--database-token` for `--database-login`.
///
/// Expected behavior:
/// - each holds three lines: the engine's, which gives the `--order-signing-key` that no engine starts without, the front's, which gives `--metrics` and the `--signing-key` that no front starts without, and that of the job that migrates; and the program takes each;
/// - no line of the first gives one of the issuer's three flags, and of the second the front's alone gives each;
/// - no line of the first gives `--pool-issuer`, and of the second the front's alone does, once for each of the two that vouch for the cell's pools;
/// - no line of the first gives `--database-login`, and each of the second does;
/// - with `--metrics` renamed, it takes the other two, and not the front's; with `--database-login` renamed, it takes none.
#[test]
fn the_program_takes_each_line_that_its_chart_passes_it() {
    let copies = [BY_PASSWORD, BY_TOKEN].map(passed);
    let measured = passed(&BY_PASSWORD.replace("--metrics", "--measures"));
    let tokened = passed(&BY_TOKEN.replace("--database-login", "--database-token"));
    let words = [
        "engine",
        "--order-signing-key",
        "front",
        "--metrics",
        "--signing-key",
        "migrate",
    ];

    for lines in &copies {
        assert_eq!(taken(lines), [true; 3], "{lines:?}");
        let held = words.map(|word| holding(lines, word));
        assert_eq!(held, [[0], [0], [1], [1], [1], [2]]);
    }
    for flag in ISSUER {
        let told = copies.each_ref().map(|lines| holding(lines, flag));
        assert_eq!(told, [vec![], vec![1]], "{flag}");
    }
    let times = |line: &Vec<OsString>| line.iter().filter(|word| *word == "--pool-issuer").count();
    let vouching = copies.each_ref().map(|lines| lines.iter().map(times));
    let vouching = vouching.map(Vec::from_iter);
    assert_eq!(vouching, [vec![0, 0, 0], vec![0, 2, 0]]);
    let logins = copies.map(|lines| holding(&lines, "--database-login"));
    assert_eq!(logins, [vec![], vec![0, 1, 2]]);
    assert_eq!(taken(&measured), [true, false, true], "{measured:?}");
    assert_eq!(taken(&tokened), [false; 3], "{tokened:?}");
}

/// The program takes the line of a front whose cell gives it the secret of the forge's app; and a chart that gave the secret by a flag that the program does not take would be told.
///
/// Scenario: the front's `args` are read from what the chart renders for a cell that gives both secrets of the forge's app, and the program's own reader is asked whether it takes them; then the same, where the line writes `--delivery-key` for `--delivery-secret`.
///
/// Expected behavior:
/// - that line, and no other of the copy, gives `--delivery-secret` with the file that the chart mounts, `/etc/firstorder/secrets/delivery-secret`;
/// - the program takes it, and does not once the flag is renamed.
#[test]
fn the_program_takes_the_line_that_gives_its_front_the_secret_of_the_forges_app() {
    let lines = passed(BY_SECRETS[0]);
    let renamed = passed(&BY_SECRETS[0].replace("--delivery-secret", "--delivery-key"));
    let fronts = holding(&lines, "front");

    assert_eq!(holding(&lines, "--delivery-secret"), fronts);
    let [front] = fronts.as_slice() else {
        panic!("one front: {lines:?}");
    };
    let given = [
        "--delivery-secret",
        "/etc/firstorder/secrets/delivery-secret",
    ];
    let pairs = lines[*front].windows(2);
    assert_eq!(pairs.filter(|pair| *pair == given).count(), 1, "{lines:?}");
    assert!(takes(&lines[*front]), "{lines:?}");
    assert!(!takes(&renamed[*front]), "{renamed:?}");
}

/// Of all that the chart passes the program, what the program does not take yet is the flag of the client secret of the forge's app, and nothing else.
///
/// Scenario: the `args` of each container are read from what the chart renders for two cells that give both secrets, of which the second alone names an issuer, and the program's own reader is asked whether it takes them; then the same, where the line that gives that flag is read without it and the word after it.
///
/// Expected behavior:
/// - the program takes the front's line and that of the job that migrates, and not the engine's;
/// - the engine's line alone gives `--client-secret`, and without it the program takes all three lines;
/// - no line of the first gives one of the issuer's three flags, and of the second the front's alone gives each.
#[test]
fn what_the_program_does_not_take_yet_of_its_charts_lines_is_listed() {
    let copies = BY_SECRETS.map(passed);

    for lines in &copies {
        assert_eq!(taken(lines), [false, true, true], "{lines:?}");
        let mut known = lines.clone();
        for (part, flag) in UNTAKEN {
            assert_eq!(holding(lines, flag), [part], "{flag}");
            known[part] = without(&known[part], flag);
        }
        assert_eq!(taken(&known), [true; 3], "{known:?}");
    }
    for flag in ISSUER {
        let told = copies.each_ref().map(|lines| holding(lines, flag));
        assert_eq!(told, [vec![], vec![1]], "{flag}");
    }
}

/// Runs the words of `line` as the program's command, on a server that serves nothing and refuses `bug` where it is reached, and returns the refusal's code and the argument that it names, if it names one.
fn refused(line: &[OsString]) -> (Value, Value) {
    let (_, said) = answered_json(&program(), line, std::io::empty()).unwrap();
    let error = &said["error"];
    (error["code"].clone(), error["details"]["argument"].clone())
}

/// Each part starts by the line that its chart passes it: nothing that a part does not start without is left out of it, which the form of a line alone does not say.
///
/// Scenario: the engine's line and the front's, of what the chart renders from its own `values.yaml` and of what it renders for a cell whose database roles log in by a token and whose people sign in at an issuer, are each run as a command, on a stand-in of the server that refuses `bug` once it is asked to serve; then each without the flag that names its key, and the word after it.
///
/// Expected behavior:
/// - each line reaches the server, which refuses it `bug`;
/// - without its key's flag, the program's reader takes the line still, and the command refuses it `usage`, before the server is reached, and names the flag.
#[test]
fn each_part_starts_by_the_line_that_its_chart_passes_it() {
    let keys = ["--order-signing-key", "--signing-key"];

    for lines in [BY_PASSWORD, BY_TOKEN].map(passed) {
        for (line, key) in lines.iter().zip(keys) {
            assert_eq!(refused(line).0, json!("bug"), "{line:?}");

            let keyless = without(line, key);
            assert!(takes(&keyless), "{keyless:?}");
            assert_eq!(
                refused(&keyless),
                (json!("usage"), json!(key)),
                "{keyless:?}"
            );
        }
    }
}
