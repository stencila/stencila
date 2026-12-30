//! Decode core fields and boxed options in one pass. Serde's flatten derive
//! otherwise buffers all option values and replays them into a second visitor.

use std::{fmt, marker::PhantomData, str::FromStr};

use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, DeserializeSeed, Error, IgnoredAny, MapAccess, Visitor},
};

use crate::Object;

pub(crate) struct Table {
    /// Sorted wire names (including aliases) and their canonical field indices.
    pub keys: &'static [(&'static str, usize)],
    pub names: &'static [&'static str],
    pub required: u128,
}

impl Table {
    fn lookup(&self, key: &str) -> Option<usize> {
        let index = self
            .keys
            .binary_search_by_key(&key, |(name, _)| *name)
            .ok()?;
        Some(self.keys[index].1)
    }

    fn check<E: Error>(&self, seen: u128) -> Result<(), E> {
        let missing = self.required & !seen;
        if missing != 0 {
            return Err(E::missing_field(
                self.names[missing.trailing_zeros() as usize],
            ));
        }
        Ok(())
    }
}

pub(crate) trait Fields: Default {
    const TABLE: Table;
    fn read_field<'de, M: MapAccess<'de>>(
        &mut self,
        index: usize,
        map: &mut M,
    ) -> Result<(), M::Error>;

    fn extra(&mut self) -> Option<&mut Option<Object>> {
        None
    }
}

pub(crate) fn read<'de, M: MapAccess<'de>, T: Deserialize<'de>>(
    map: &mut M,
    field: &mut T,
) -> Result<(), M::Error> {
    *field = map.next_value()?;
    Ok(())
}

// Share each custom parser across all fields with the same destination type.
// A separate local Deserialize impl per field would duplicate MapAccess code.
macro_rules! reader {
    ($name:ident, $field:ty $(, $bound:ident)?) => {
        pub(crate) fn $name<'de, M: MapAccess<'de>, T: DeserializeOwned $(+ $bound)?>(
            map: &mut M, field: &mut $field,
        ) -> Result<(), M::Error> {
            struct Seed<T>(PhantomData<T>);
            impl<'de, T: DeserializeOwned $(+ $bound)?> DeserializeSeed<'de> for Seed<T> {
                type Value = $field;
                fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Self::Value, D::Error> {
                    super::$name(input)
                }
            }
            *field = map.next_value_seed(Seed::<T>(PhantomData))?;
            Ok(())
        }
    };
}

reader!(one_or_many, Vec<T>);
reader!(option_one_or_many, Option<Vec<T>>);
reader!(option_csv_or_array, Option<Vec<T>>, FromStr);
reader!(option_ssv_or_array, Option<Vec<T>>, FromStr);
reader!(option_one_or_many_string_or_object, Option<Vec<T>>, FromStr);
reader!(option_string_or_object, Option<T>, FromStr);

pub(crate) fn editable_string<'de, M: MapAccess<'de>>(
    map: &mut M,
    field: &mut String,
) -> Result<(), M::Error> {
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Editable(#[serde(deserialize_with = "super::editable_string")] String);
    *field = map.next_value::<Editable>()?.0;
    Ok(())
}

enum Key {
    Core(usize),
    Option(usize),
    Unknown(String),
}

#[derive(Clone, Copy)]
struct Keys {
    core: &'static Table,
    options: &'static Table,
}

impl<'de> DeserializeSeed<'de> for Keys {
    type Value = Key;
    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Key, D::Error> {
        input.deserialize_identifier(self)
    }
}

impl Visitor<'_> for Keys {
    type Value = Key;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a schema property name")
    }

    fn visit_str<E: Error>(self, key: &str) -> Result<Key, E> {
        Ok(if let Some(i) = self.core.lookup(key) {
            Key::Core(i)
        } else if let Some(i) = self.options.lookup(key) {
            Key::Option(i)
        } else {
            Key::Unknown(key.into())
        })
    }

    fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<Key, E> {
        self.visit_str(std::str::from_utf8(bytes).map_err(E::custom)?)
    }
}

struct NodeVisitor<T, O> {
    options: fn(&mut T) -> &mut O,
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>, T: Fields, O: Fields>(
    input: D,
    options: fn(&mut T) -> &mut O,
) -> Result<T, D::Error> {
    input.deserialize_map(NodeVisitor { options })
}

fn read_once<'de, T: Fields, M: MapAccess<'de>>(
    fields: &mut T,
    seen: &mut u128,
    index: usize,
    map: &mut M,
) -> Result<(), M::Error> {
    let bit = 1 << index;
    if *seen & bit != 0 {
        return Err(M::Error::duplicate_field(T::TABLE.names[index]));
    }
    *seen |= bit;
    fields.read_field(index, map)
}

impl<'de, T: Fields, O: Fields> Visitor<'de> for NodeVisitor<T, O> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a schema node")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<T, M::Error> {
        let mut node = T::default();
        let keys = Keys {
            core: &T::TABLE,
            options: &O::TABLE,
        };
        let mut core = 0;
        let mut options = 0;
        while let Some(key) = map.next_key_seed(keys)? {
            match key {
                Key::Core(i) => read_once(&mut node, &mut core, i, &mut map)?,
                Key::Option(i) => read_once((self.options)(&mut node), &mut options, i, &mut map)?,
                Key::Unknown(name) => {
                    if let Some(extra) = (self.options)(&mut node).extra() {
                        extra
                            .get_or_insert_default()
                            .insert(name, map.next_value()?);
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
            }
        }
        T::TABLE.check(core)?;
        O::TABLE.check(options)?;
        Ok(node)
    }
}
