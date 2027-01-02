// SPDX-License-Identifier: Apache-2.0
//! The files of the two parts' keys, and of the secret of the forge's app, in the chart's rendered copies, held to what the program reads: the flag that names each, the volume that gives it, its rights, and that no other workload is given one. And the file of a pool's token, in those of the pool's chart.

use serde_json::Value;

use super::super::manifests;
use super::health::RENDERED;

/// The host's own source, which says which rights over a file whose rights matter others may not have.
const FILES: &str =
    include_str!("../../../../../../../crates/hosts/firstorder/src/machine/private.rs");

/// What stands in `private.rs` before the rights that it bars others from having over a file of root's that holds a secret, a private half among them.
const SECRET: &str = "Self::Nothing if owner == ROOT => 0o";

/// What stands there before those that it bars over a file of what is public, such as a public half.
const PUBLIC: &str = "Self::Read => 0o";

/// The rendered copies of the pool's chart whose values give its runner a pool token, by name.
const POOLS: [(&str, &str); 2] = [
    (
        "example.yaml",
        include_str!("../../../../../../../charts/firstorder-pool/ci/rendered/example.yaml"),
    ),
    (
        "yaml-words.yaml",
        include_str!("../../../../../../../charts/firstorder-pool/ci/rendered/yaml-words.yaml"),
    ),
];

/// Each flag that names the file of a key, or of a secret: the part that takes it, the flag, which of the two texts above stands before the rights that others may not have, and the rendered copies in which the part is passed it.
const KEYS: [(&str, &str, &str, &[&str]); 4] = [
    ("front", "--signing-key", SECRET, EVERY),
    ("front", "--checking-key", PUBLIC, WHOLE),
    ("front", "--delivery-secret", SECRET, WHOLE),
    ("engine", "--order-signing-key", SECRET, EVERY),
];

/// The rendered copies whose values give the front every one of its files.
const WHOLE: &[&str] = &["example.yaml", "yaml-words.yaml"];

/// Every rendered copy, by its name, in the order of [`RENDERED`].
const EVERY: &[&str] = &[
    "cell.yaml",
    "example.yaml",
    "values.yaml",
    "yaml-words.yaml",
];

/// The rights of a volume's file where the volume gives none: Kubernetes' own default.
const DEFAULT_MODE: u64 = 0o644;

/// The right of a file's group to read it.
const GROUP_READS: u64 = 0o040;

/// One key of a Secret, as a volume of a pod gives it to a file.
struct File<'a> {
    /// The Secret's name.
    secret: &'a Value,
    /// Its key.
    key: &'a Value,
    /// The file's rights, or none where the volume gives them as no whole number.
    mode: Option<u64>,
}

/// Returns the rights that stand in `private.rs` after `opening`, where it holds them.
fn barred(opening: &str) -> Option<u64> {
    let (_, after) = FILES.split_once(opening)?;
    let (rights, _) = after.split_once(',')?;
    u64::from_str_radix(rights, 8).ok()
}

/// Returns the pod of each workload of `copy`, or none where `copy` does not read as YAML.
pub(super) fn pods(copy: &str) -> Option<Vec<Value>> {
    let read = manifests(copy).ok()?;
    let pod = |manifest: &Value| manifest.pointer("/spec/template/spec").cloned();
    Some(read.iter().filter_map(|one| pod(&one.value)).collect())
}

/// Returns what the list `name` of `of` holds, and nothing where it has none.
pub(super) fn listed<'a>(of: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> + use<'a> {
    of.get(name).and_then(Value::as_array).into_iter().flatten()
}

/// Returns the containers of `pod`, those that run before the others among them.
pub(super) fn containers(pod: &Value) -> impl Iterator<Item = &Value> {
    listed(pod, "containers").chain(listed(pod, "initContainers"))
}

/// Returns whether a container of `pod` is passed `flag`, whichever way its value is written.
fn takes(pod: &Value, flag: &str) -> bool {
    containers(pod)
        .flat_map(|container| listed(container, "args"))
        .filter_map(Value::as_str)
        .any(|word| word.split('=').next() == Some(flag))
}

/// Returns what a container of `pod` is passed as the word after `flag`.
pub(super) fn passed<'a>(pod: &'a Value, flag: &str) -> Option<&'a str> {
    let words = containers(pod).flat_map(|container| listed(container, "args"));
    words
        .skip_while(|word| word.as_str() != Some(flag))
        .nth(1)
        .and_then(Value::as_str)
}

/// Returns each Secret that `volume` gives files of, by its name, with what says which of its keys: the one that the volume is of, or each of those that it is made of.
fn secrets(volume: &Value) -> impl Iterator<Item = (&Value, &Value)> {
    let own = volume.get("secret").into_iter();
    let made = volume.get("projected").into_iter();
    let made = made.flat_map(|made| listed(made, "sources"));
    own.map(|secret| (&secret["secretName"], secret))
        .chain(made.filter_map(|source| {
            let secret = source.get("secret")?;
            Some((&secret["name"], secret))
        }))
}

/// Returns the file `path` of `pod`, where a volume that a container of it mounts gives one key of a Secret there.
fn file<'a>(pod: &'a Value, path: &str) -> Option<File<'a>> {
    let mut mounts = containers(pod).flat_map(|container| listed(container, "volumeMounts"));
    let (inside, name) = mounts.find_map(|mount| {
        let inside = path.strip_prefix(mount["mountPath"].as_str()?)?;
        Some((inside.strip_prefix('/')?, &mount["name"]))
    })?;
    let volume = listed(pod, "volumes").find(|volume| volume["name"] == *name)?;
    let volumes_own = volume
        .pointer("/secret/defaultMode")
        .or_else(|| volume.pointer("/projected/defaultMode"));
    secrets(volume)
        .flat_map(|(secret, keys)| listed(keys, "items").map(move |item| (secret, item)))
        .find(|(_, item)| item["path"] == inside)
        .map(|(secret, item)| File {
            secret,
            key: &item["key"],
            mode: item
                .get("mode")
                .or(volumes_own)
                .map_or(Some(DEFAULT_MODE), Value::as_u64),
        })
}

/// Returns whether `pod` is given the key `key` of the Secret `secret`, or that Secret whole: in a volume, or as a variable.
fn is_given(pod: &Value, secret: &Value, key: &Value) -> bool {
    let in_volume = listed(pod, "volumes")
        .flat_map(secrets)
        .filter(|(name, _)| *name == secret)
        .any(|(_, keys)| {
            keys.get("items").is_none() || listed(keys, "items").any(|item| item["key"] == *key)
        });
    let as_variable = containers(pod)
        .flat_map(|container| listed(container, "env"))
        .filter_map(|variable| variable.pointer("/valueFrom/secretKeyRef"))
        .any(|from| from["name"] == *secret && from["key"] == *key);
    let as_variables = containers(pod)
        .flat_map(|container| listed(container, "envFrom"))
        .any(|from| from.pointer("/secretRef/name") == Some(secret));
    in_volume || as_variable || as_variables
}

/// Each part is told each of its keys, and the front the secret of the forge's app, by a file that a volume of its pod gives, with rights by which the program reads the file; and no other workload is told or given one.
///
/// Scenario: the rights that the host's `private.rs` bars others from having over a file that holds a secret, and over one of what is public, where it is root's, and the workloads of each rendered copy of the chart: for each flag, the one that runs the part that takes it, and the others.
///
/// Expected behavior:
/// - `private.rs` says the rights that it bars for each flag, and the test says for which it does not where they are not found;
/// - each rendered copy has one front and one engine; the front is always passed `--signing-key`, and the engine `--order-signing-key`, and the front is passed `--checking-key` and `--delivery-secret` in the two whose values give them;
/// - what each flag names is a file that a volume of its part's pod gives, of one key of a Secret;
/// - the file has none of the rights that `private.rs` bars, and its group reads it, which the part's pod names as `fsGroup`;
/// - no other workload of the copy is passed the flag, or is given that key of that Secret.
#[test]
fn each_part_alone_is_given_its_keys_with_rights_that_the_program_takes() {
    let copies = RENDERED.map(|(name, copy)| (name, pods(copy)));

    for (part, flag, opening, told) in KEYS {
        let barred = barred(opening);
        let barred = barred.unwrap_or_else(|| panic!("`private.rs` bars nothing for `{flag}`"));
        let mut passing = Vec::new();
        for (name, pods) in &copies {
            let pods = pods.as_ref();
            let pods = pods.unwrap_or_else(|| panic!("`{name}` does not read as YAML"));
            let (parts, others): (Vec<&Value>, Vec<&Value>) = pods
                .iter()
                .partition(|pod| passed(pod, "--part") == Some(part));
            assert_eq!(parts.len(), 1, "`{name}`: the workloads of the {part}");
            assert!(!others.is_empty(), "`{name}` holds the {part} alone");
            let holder = parts[0];
            if !takes(holder, flag) {
                continue;
            }
            passing.push(*name);
            let file = passed(holder, flag).and_then(|path| file(holder, path));
            assert!(
                file.is_some(),
                "`{name}`: no volume gives what `{flag}` names"
            );
            let file = file.unwrap();
            let mode = file.mode.unwrap_or_default();
            assert_eq!(
                (mode & barred, mode & GROUP_READS),
                (0, GROUP_READS),
                "`{name}`: the file of `{flag}` has the rights {mode:04o}, and others may not have {barred:04o}"
            );
            let group = holder.pointer("/securityContext/fsGroup");
            assert!(group.is_some(), "`{name}`: the {part} names no `fsGroup`");
            for other in &others {
                let given = takes(other, flag) || is_given(other, file.secret, file.key);
                assert!(
                    !given,
                    "`{name}`: another workload is given the key of `{flag}`: {:?}",
                    other["serviceAccountName"]
                );
            }
        }
        assert_eq!(passing, told, "the rendered copies that pass `{flag}`");
    }
}

/// The runner of a pool is told its pool's token by a file that the chart mounts with rights by which the program reads it, and would read no file with the rights that a cluster gives one by default.
///
/// Scenario: the rights that the host's `private.rs` bars others from having over a file of root's that holds a secret, and the one workload of each rendered copy of the pool's chart whose values give a pool token.
///
/// Expected behavior:
/// - what `--pool-token` names is a file that a volume of the pod gives, of one key of a Secret;
/// - the file has none of the rights that `private.rs` bars, and its group reads it, which the pod names as `fsGroup`;
/// - a file with the cluster's own default has one of them.
#[test]
fn a_pools_runner_is_given_its_token_with_rights_that_the_program_takes() {
    let barred = barred(SECRET).expect("`private.rs` bars nothing over a file of root's");

    for (name, copy) in POOLS {
        let pods = pods(copy).unwrap_or_else(|| panic!("`{name}` does not read as YAML"));
        let [runner] = pods.as_slice() else {
            panic!("`{name}` holds {} workloads, and not one", pods.len());
        };
        let file = passed(runner, "--pool-token").and_then(|path| file(runner, path));
        let file =
            file.unwrap_or_else(|| panic!("`{name}`: no volume gives what `--pool-token` names"));
        let mode = file.mode.unwrap_or_default();
        assert_eq!(
            (mode & barred, mode & GROUP_READS),
            (0, GROUP_READS),
            "`{name}`: the file of the pool's token has the rights {mode:04o}, and others may not have {barred:04o}"
        );
        let group = runner.pointer("/securityContext/fsGroup");
        assert!(group.is_some(), "`{name}`: the runner names no `fsGroup`");
    }
    assert_ne!(DEFAULT_MODE & barred, 0);
}
