//! Editable string fields use Automerge text objects for character-level merging.

use crate::prelude::*;
use eyre::{Result, bail};

pub fn read<S: AutomergeRead>(store: &S, obj: &ObjId, key: &str) -> Result<String> {
    match store.get(obj, key)? {
        Some((Value::Object(ObjType::Text), id)) => Ok(store.text(&id)?),
        Some((Value::Scalar(value), _)) => value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| eyre::eyre!("Expected string for {key}")),
        _ => bail!("Expected text for {key}"),
    }
}

pub fn write(text: &str, store: &mut AutomergeDoc, obj: &ObjId, key: &str) -> Result<()> {
    if let Some((Value::Object(ObjType::Text), id)) = store.get(obj, key)? {
        store.update_text(&id, text)?;
    } else {
        let id = store.put_object(obj, key, ObjType::Text)?;
        store.splice_text(id, 0, 0, text)?;
    }
    Ok(())
}
