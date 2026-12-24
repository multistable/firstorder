// SPDX-License-Identifier: Apache-2.0
//! The five calls, through any store of the object-store library: what each store of objects does, written once, so that the stores differ only in the library's store that they hold.

use futures_util::TryStreamExt;
use object_store::path::Path;
use object_store::{GetOptions, ObjectStore, ObjectStoreExt, PutMode, PutOptions, PutPayload};

use crate::{Failure, Key, Mode, Put, Size};

/// Writes `bytes` under `key`, as `mode` says. A create that the library refuses since the key holds an object is [`Put::Present`].
pub(crate) async fn put<S: ObjectStore>(
    store: &S,
    key: &Key,
    bytes: Vec<u8>,
    mode: Mode,
) -> Result<Put, Failure> {
    match write(store, key, bytes, mode).await {
        Ok(()) => Ok(Put::Written),
        Err(object_store::Error::AlreadyExists { .. }) => Ok(Put::Present),
        Err(error) => Err(Failure::of(&error)),
    }
}

/// Writes `bytes` under `key`, as `mode` says, and answers as the library does, for a store that reads its refusals in a way of its own.
pub(crate) async fn write<S: ObjectStore>(
    store: &S,
    key: &Key,
    bytes: Vec<u8>,
    mode: Mode,
) -> Result<(), object_store::Error> {
    let mode = match mode {
        Mode::Overwrite => PutMode::Overwrite,
        Mode::Create => PutMode::Create,
    };
    let options = PutOptions {
        mode,
        ..PutOptions::default()
    };
    store
        .put_opts(&key.location(), PutPayload::from(bytes), options)
        .await
        .map(|_| ())
}

/// Returns the object that `key` holds, or `None`.
pub(crate) async fn get<S: ObjectStore>(store: &S, key: &Key) -> Result<Option<Vec<u8>>, Failure> {
    let read = async {
        let found = store
            .get_opts(&key.location(), GetOptions::default())
            .await?;
        found.bytes().await
    };
    match read.await {
        Ok(bytes) => Ok(Some(Vec::from(bytes))),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(Failure::of(&error)),
    }
}

/// Returns the size of the object that `key` holds, or `None`.
pub(crate) async fn head<S: ObjectStore>(store: &S, key: &Key) -> Result<Option<Size>, Failure> {
    match store.head(&key.location()).await {
        Ok(meta) => Ok(Some(Size::of(meta.size))),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(Failure::of(&error)),
    }
}

/// Whether a failed read or delete says that the key holds no object: the library's `NotFound`, or a folder's answer that a segment of the key is a file and no folder, as `log/a` is where `log/a/b` is read.
fn absent(error: &object_store::Error) -> bool {
    if let object_store::Error::NotFound { .. } = error {
        return true;
    }
    let mut cause = std::error::Error::source(error);
    while let Some(each) = cause {
        if each
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io| io.kind() == std::io::ErrorKind::NotADirectory)
        {
            return true;
        }
        cause = each.source();
    }
    false
}

/// Returns every key that begins with `prefix`, sorted. The library lists by whole segments and promises no order, so this lists under the deepest whole segment of the prefix, keeps the keys that begin with all of it, and sorts them. What the store holds under a name that is no key, as a file that another program left in a folder, is left out.
pub(crate) async fn list<S: ObjectStore>(store: &S, prefix: &str) -> Result<Vec<Key>, Failure> {
    let segment = prefix.rsplit_once('/').map(|(whole, _)| whole);
    let under = segment.and_then(|whole| Path::parse(whole).ok());
    let found: Vec<_> = store
        .list(under.as_ref())
        .try_collect()
        .await
        .map_err(|error| Failure::of(&error))?;
    let mut keys: Vec<Key> = found
        .iter()
        .filter_map(|meta| Key::read(meta.location.as_ref()).ok())
        .filter(|key| key.as_str().starts_with(prefix))
        .collect();
    keys.sort_unstable();
    Ok(keys)
}

/// Leaves `key` holding no object. A key that held none is no failure.
pub(crate) async fn delete<S: ObjectStore>(store: &S, key: &Key) -> Result<(), Failure> {
    remove(store, key)
        .await
        .map_err(|error| Failure::of(&error))
}

/// Leaves `key` holding no object, where an answer that it held none, read as a get reads it, is no failure, and answers otherwise as the library does, for a store that reads its refusals in a way of its own.
pub(crate) async fn remove<S: ObjectStore>(
    store: &S,
    key: &Key,
) -> Result<(), object_store::Error> {
    match store.delete(&key.location()).await {
        Ok(()) => Ok(()),
        Err(error) if absent(&error) => Ok(()),
        Err(error) => Err(error),
    }
}
