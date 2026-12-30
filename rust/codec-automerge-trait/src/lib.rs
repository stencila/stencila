//! Interface between Stencila Schema and Automerge

use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

use async_trait::async_trait;
use automerge::ROOT;
use eyre::{Context, Result, bail};
use smol_str::SmolStr;
use stencila_codec_utils::temp_file_for_atomic_write;
use stencila_node_strip::StripNode;
use tokio::{fs::read, task::spawn_blocking};

pub use automerge::{
    self, AutoCommit as AutomergeDoc, ChangeHash as CommitHash, ObjId, ObjType, Prop,
    ReadDoc as AutomergeRead,
};
pub(crate) use automerge::{ScalarValue, Value, transaction::CommitOptions};

pub use stencila_codec_automerge_derive::{FromAutomerge, ToAutomerge};

mod prelude;

mod boolean;
mod r#box;
#[doc(hidden)]
pub mod editable;
mod hash_map;
mod integer;
#[doc(hidden)]
pub mod map;
mod number;
mod option;
mod string;
mod unsigned_integer;
mod vec;
pub use vec::ListKey;

mod utilities;
pub use utilities::*;

/// Bail from a function with the type of node included in the message
#[macro_export]
macro_rules! bail_type {
    ($message:literal) => {
        eyre::bail!($message, type = std::any::type_name::<Self>())
    };
}

/// Bail from a `load` function with the unexpected and expected type in the message
#[macro_export]
macro_rules! bail_load_unexpected {
    ($unexpected:literal) => {
        eyre::bail!(
            "Unexpected Automerge `{unexpected}` while attempting to load `{type}` from store",
            unexpected = $unexpected,
            type = std::any::type_name::<Self>()
        )
    };
}

/// A trait for reading Stencila Schema nodes from an Automerge store
#[async_trait]
pub trait FromAutomerge: StripNode + Sized {
    /// Read a Stencila Schema node from an Automerge file
    async fn read(path: &Path) -> Result<(AutomergeDoc, Self)> {
        let store = load_store(path).await?;
        let node = Self::load(&store)?;

        Ok((store, node))
    }

    /// Load a Stencila Schema node from an Automerge store
    ///
    /// Because Automerge stores must have a map at the root, this method calls
    /// the `load_map` method. As such it will fail if that method is not
    /// implemented for the node type (e.g. `Number` and `Vec` nodes).
    fn load<S: AutomergeRead>(store: &S) -> Result<Self> {
        Self::load_map(store, &ROOT)
    }

    /// Load the Stencila Schema node from a property for an object in an Automerge store
    fn load_from<S: AutomergeRead>(&mut self, store: &S, obj_id: &ObjId, prop: Prop) -> Result<()> {
        *self = Self::load_prop(store, obj_id, prop)?;

        Ok(())
    }

    /// Load a new Stencila Schema node from a property for an object in an Automerge store
    fn load_prop<S: AutomergeRead>(store: &S, obj_id: &ObjId, prop: Prop) -> Result<Self> {
        match store.get(obj_id, prop)? {
            Some((Value::Scalar(scalar), ..)) => match scalar.as_ref() {
                ScalarValue::Null => Self::load_null(),
                ScalarValue::Boolean(value) => Self::load_boolean(value),
                ScalarValue::Int(value) => Self::load_int(value),
                ScalarValue::Uint(value) => Self::load_uint(value),
                ScalarValue::F64(value) => Self::load_f64(value),
                ScalarValue::Str(value) => Self::load_str(value),
                ScalarValue::Counter(value) => Self::load_counter(&value.into()),
                ScalarValue::Timestamp(value) => Self::load_timestamp(value),
                ScalarValue::Bytes(value) => Self::load_bytes(value),
                ScalarValue::Unknown { type_code, bytes } => Self::load_unknown(*type_code, bytes),
            },
            Some((Value::Object(ObjType::Text), id)) => Self::load_text(store, &id),
            Some((Value::Object(ObjType::List), id)) => Self::load_list(store, &id),
            Some((Value::Object(ObjType::Map), id)) | Some((Value::Object(ObjType::Table), id)) => {
                Self::load_map(store, &id)
            }
            None => Self::load_none(),
        }
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Null`]
    fn load_null() -> Result<Self> {
        bail_load_unexpected!("Null")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Boolean`]
    fn load_boolean(_value: &bool) -> Result<Self> {
        bail_load_unexpected!("Boolean")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Int`]
    fn load_int(_value: &i64) -> Result<Self> {
        bail_load_unexpected!("Int")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Uint`]
    fn load_uint(_value: &u64) -> Result<Self> {
        bail_load_unexpected!("Uint")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::F64`]
    fn load_f64(_value: &f64) -> Result<Self> {
        bail_load_unexpected!("F64")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Str`]
    fn load_str(_value: &SmolStr) -> Result<Self> {
        bail_load_unexpected!("Str")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Counter`]
    fn load_counter(_value: &i64) -> Result<Self> {
        bail_load_unexpected!("Counter")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Timestamp`]
    fn load_timestamp(_value: &i64) -> Result<Self> {
        bail_load_unexpected!("Timestamp")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Bytes`]
    fn load_bytes(_value: &[u8]) -> Result<Self> {
        bail_load_unexpected!("Bytes")
    }

    /// Load a Stencila Schema node from an [`automerge::ScalarValue::Unknown`]
    fn load_unknown(_type_code: u8, _bytes: &[u8]) -> Result<Self> {
        bail_load_unexpected!("Unknown")
    }

    /// Load a Stencila Schema node from an [`automerge::ObjType::Text`] value
    fn load_text<S: AutomergeRead>(_store: &S, _obj_id: &ObjId) -> Result<Self> {
        bail_load_unexpected!("Text")
    }

    /// Load a Stencila Schema node from an [`automerge::ObjType::List`]
    fn load_list<S: AutomergeRead>(_store: &S, _obj_id: &ObjId) -> Result<Self> {
        bail_load_unexpected!("List")
    }

    /// Load a Stencila Schema node from an [`automerge::ObjType::Map`]
    fn load_map<S: AutomergeRead>(_store: &S, _obj_id: &ObjId) -> Result<Self> {
        bail_load_unexpected!("Map")
    }

    /// Load a Stencila Schema node from a `None` value
    fn load_none() -> Result<Self> {
        bail_load_unexpected!("None")
    }
}

/// Report an invalid attempt to store a scalar enum at the document root.
#[doc(hidden)]
#[cold]
pub fn unit_map_error(name: &str, variant: &str) -> Result<()> {
    bail!("Attempting to dump unit variant `{name}::{variant}` as an Automerge object")
}

/// A trait for writing a Stencila node to an Automerge store
#[async_trait]
pub trait ToAutomerge {
    /// Identify an item when reconciling a list. Loaded nodes use their
    /// Automerge object ID, while scalars can only be matched by value.
    /// Items without a key are updated by position between matched items.
    fn list_key(&self) -> Option<ListKey> {
        None
    }

    /// Commit a node in memory and atomically replace the store file.
    ///
    /// If saving fails, the commit remains in memory and the previous file is intact.
    async fn write(
        &self,
        store: &mut AutomergeDoc,
        path: &Path,
        message: &str,
    ) -> Result<CommitHash> {
        self.dump(store)?;

        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs() as i64;

        // Create commit options: `CommitOptions` is not `Clone`,
        // so this closure is just to keep the following DRY
        let options = || {
            CommitOptions::default()
                .with_time(time)
                .with_message(message)
        };

        let change = store.commit_with(options()).unwrap_or_else(|| {
            // If there were no changes to commit, then
            // create an "empty change"
            store.empty_change(options())
        });

        save_bytes(path, store.save()).await?;
        Ok(change)
    }

    /// Dump a Stencila node to an Automerge store
    ///
    /// Because Automerge stores must have a map at the root, this method calls
    /// the `sync_map` method. As such it will fail if that method is not
    /// implemented for the node type (e.g. `Number` and `Vec` nodes).
    fn dump(&self, store: &mut AutomergeDoc) -> Result<()> {
        self.sync_map(store, &ROOT)
    }

    /// Write a field of a derived struct, delaying key allocation until needed.
    #[doc(hidden)]
    fn write_field(
        &self,
        store: &mut AutomergeDoc,
        id: &ObjId,
        name: &str,
        mode: map::WriteMode,
    ) -> Result<()> {
        self.write_prop(store, id, name.into(), mode)
    }

    /// Forward a property write through a union without matching its variants twice.
    /// Handwritten implementations keep their existing insert and update methods.
    #[doc(hidden)]
    fn write_prop(
        &self,
        store: &mut AutomergeDoc,
        id: &ObjId,
        prop: Prop,
        mode: map::WriteMode,
    ) -> Result<()> {
        match mode {
            map::WriteMode::Insert => self.insert_prop(store, id, prop),
            map::WriteMode::Sync => self.put_prop(store, id, prop),
        }
    }

    /// Dump a Stencila node to a map in an Automerge store
    ///
    /// This method is used to dump a node to an existing object in an Automerge
    /// store. It only needs to be implemented for node types that are represented
    /// as maps in an Automerge store.
    fn sync_map(&self, _store: &mut AutomergeDoc, _obj_id: &ObjId) -> Result<()> {
        bail_type!("method `ToAutomerge::sync_map` not implemented for type `{type}`")
    }

    /// Insert a node into a new property of an Automerge store
    fn insert_prop(&self, _store: &mut AutomergeDoc, _obj_id: &ObjId, _prop: Prop) -> Result<()> {
        bail_type!("method `ToAutomerge::insert_prop` not implemented for type `{type}`")
    }

    /// Insert a node into an existing object of an Automerge store
    fn insert_into(&self, _store: &mut AutomergeDoc, _obj_id: &ObjId) -> Result<()> {
        bail_type!("method `ToAutomerge::insert_into` not implemented for type `{type}`")
    }

    /// Put a node into an existing property of an Automerge store
    fn put_prop(&self, _store: &mut AutomergeDoc, _obj_id: &ObjId, _prop: Prop) -> Result<()> {
        bail_type!("method `ToAutomerge::put_prop` not implemented for type `{type}`")
    }
}

/// Atomically persist a serialized Automerge document.
#[doc(hidden)]
pub async fn save_bytes(path: &Path, bytes: Vec<u8>) -> Result<()> {
    let destination = path.to_owned();
    spawn_blocking(move || save_store(&destination, bytes.as_slice()))
        .await?
        .wrap_err_with(|| format!("Unable to save file `{}`", path.display()))
}

/// Stage the store beside its destination so the final rename is atomic.
fn save_store(path: &Path, mut source: impl Read) -> Result<()> {
    // Replace the target of a symlink, preserving the link itself.
    let target;
    let path = if path.is_symlink() {
        target = path.canonicalize()?;
        &target
    } else {
        path
    };
    if let Ok(metadata) = path.metadata() {
        if !metadata.is_file() {
            bail!("Expected a regular file at `{}`", path.display());
        }
        if metadata.permissions().readonly() {
            bail!("File `{}` is read-only", path.display());
        }
    }

    let mut file = temp_file_for_atomic_write(path)?;
    io::copy(&mut source, &mut file)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/// Load an Automerge store into memory
pub async fn load_store(path: &Path) -> Result<AutomergeDoc> {
    if !path.exists() {
        bail!("Path `{}` does not exist", path.display());
    }
    if path.is_dir() {
        bail!("Path `{}` is a directory; expected a file", path.display());
    }

    let bytes = read(path).await?;
    let store = AutomergeDoc::load(&bytes)
        .wrap_err_with(|| format!("Unable to open file `{}`", path.display()))?;
    Ok(store)
}

/// Inspect an Automerge store by serializing it to JSON
pub fn inspect_store<S: AutomergeRead>(store: &S) -> Result<String> {
    Ok(serde_json::to_string_pretty(&automerge::AutoSerde::from(
        store,
    ))?)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[tokio::test]
    async fn replace_boxed_root() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("store");
        let mut store = AutomergeDoc::new();
        let mut node = Box::new(HashMap::from([("key".to_string(), 1_i64)]));
        node.write(&mut store, &path, "first").await?;
        node.insert("key".to_string(), 2);
        let change = node.write(&mut store, &path, "second").await?;

        let (mut saved, loaded) = Box::<HashMap<String, i64>>::read(&path).await?;
        assert_eq!(loaded, node);
        assert_eq!(saved.get_heads(), [change]);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn save_through_symlink() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("store");
        let link = dir.path().join("link");
        std::fs::write(&path, b"first")?;
        std::os::unix::fs::symlink("store", &link)?;
        save_store(&link, b"second".as_slice())?;
        assert!(link.is_symlink());
        assert_eq!(std::fs::read(path)?, b"second");
        Ok(())
    }

    #[test]
    fn failed_save_preserves_previous_file() -> Result<()> {
        struct FailedRead;
        impl Read for FailedRead {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("simulated failure"))
            }
        }

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("store");
        let original = AutomergeDoc::new().save();
        save_store(&path, original.as_slice())?;
        let partial = b"incomplete".as_slice().chain(FailedRead);
        assert!(save_store(&path, partial).is_err());
        assert_eq!(std::fs::read(&path)?, original);
        assert_eq!(dir.path().read_dir()?.count(), 1);
        Ok(())
    }
}
