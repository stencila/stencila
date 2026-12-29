//! Dispatch structured members of large unions by their type field.
//!
//! Small untagged wrappers separate entities from primitive values. That lets a
//! malformed entity fall back to Node::Object and gives recursive calls a
//! fixed deserializer type. Concrete structs still validate their own tags.

use std::{fmt, marker::PhantomData};

use serde::{
    Deserialize, Deserializer,
    de::{
        DeserializeSeed, Error, IntoDeserializer, MapAccess, SeqAccess, Visitor,
        value::MapAccessDeserializer,
    },
};

use crate::{Array, Block, Inline, Node, Null, Object};

pub(crate) trait EntityUnion: Sized {
    fn deserialize_entity<'de, D>(tag: &str, input: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>;
}

// Use the same buffered deserializer as the other untagged schema unions.
// Passing Fields directly to every struct would generate a second copy of
// the deserialization code for types also used in those unions.
pub(crate) fn selected<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> Result<T, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Selected<T> {
        Value(T),
    }
    let Selected::Value(value) = Selected::deserialize(input)?;
    Ok(value)
}

struct Entity<T>(T);

impl<'de, T: EntityUnion> Deserialize<'de> for Entity<T> {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_map(EntityVisitor(PhantomData))
    }
}

struct EntityVisitor<T>(PhantomData<T>);

impl<'de, T: EntityUnion> Visitor<'de> for EntityVisitor<T> {
    type Value = Entity<T>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a node with a string type field")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut prefix = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if key == "type" {
                let tag = map.next_value::<String>()?;
                let fields = Fields {
                    prefix: prefix.into_iter(),
                    pending: None,
                    tag: Some(tag.as_str()),
                    map,
                };
                return T::deserialize_entity(&tag, MapAccessDeserializer::new(fields)).map(Entity);
            }
            prefix.push((key, map.next_value()?));
        }
        Err(M::Error::missing_field("type"))
    }
}

// Replay only fields before the tag, then the tag itself, then stream the
// remaining fields. The usual type-first encoding needs no prefix allocation.
// Use a value representation that preserves non-finite floats as well as
// the insertion order of maps, even when the discriminator is last.
struct Fields<'a, M> {
    prefix: std::vec::IntoIter<(String, serde_yaml::Value)>,
    pending: Option<serde_yaml::Value>,
    tag: Option<&'a str>,
    map: M,
}

impl<'de, M: MapAccess<'de>> MapAccess<'de> for Fields<'_, M> {
    type Error = M::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, M::Error> {
        if let Some((key, value)) = self.prefix.next() {
            self.pending = Some(value);
            seed.deserialize(key.into_deserializer()).map(Some)
        } else if self.tag.is_some() {
            seed.deserialize("type".into_deserializer()).map(Some)
        } else {
            self.map.next_key_seed(seed)
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, M::Error> {
        if let Some(value) = self.pending.take() {
            seed.deserialize(value).map_err(M::Error::custom)
        } else if let Some(tag) = self.tag.take() {
            seed.deserialize(tag.into_deserializer())
        } else {
            self.map.next_value_seed(seed)
        }
    }
}

impl<'de> Deserialize<'de> for Block {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Input {
            Entity(Entity<Block>),
        }
        let Input::Entity(Entity(block)) = Input::deserialize(input)?;
        Ok(block)
    }
}

impl<'de> Deserialize<'de> for Inline {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Input {
            Entity(Entity<Inline>),
            Null(()),
            Boolean(bool),
            Integer(i64),
            UnsignedInteger(u64),
            Number(f64),
        }
        Ok(match Input::deserialize(input)? {
            Input::Entity(Entity(inline)) => inline,
            Input::Null(()) => Self::Null(Null),
            Input::Boolean(v) => Self::Boolean(v),
            Input::Integer(v) => Self::Integer(v),
            Input::UnsignedInteger(v) => Self::UnsignedInteger(v),
            Input::Number(v) => Self::Number(v),
        })
    }
}

// Kernel results often consist entirely of primitives. Dispatch those directly
// and reserve the replayable untagged fallback for maps.
impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(NodeVisitor)
    }
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a primitive value or a structured node")
    }

    fn visit_unit<E>(self) -> Result<Node, E> {
        Ok(Node::Null(Null))
    }

    fn visit_none<E: Error>(self) -> Result<Node, E> {
        self.visit_unit()
    }

    fn visit_bool<E>(self, value: bool) -> Result<Node, E> {
        Ok(Node::Boolean(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Node, E> {
        Ok(Node::Integer(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Node, E> {
        // Preserve the signed-first precedence of the schema union.
        Ok(match i64::try_from(value) {
            Ok(value) => Node::Integer(value),
            Err(_) => Node::UnsignedInteger(value),
        })
    }

    fn visit_f64<E>(self, value: f64) -> Result<Node, E> {
        Ok(Node::Number(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Node, E> {
        Ok(Node::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Node, E> {
        Ok(Node::String(value))
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Node, S::Error> {
        let mut values = Vec::new();
        while let Some(value) = seq.next_element()? {
            values.push(value);
        }
        Ok(Node::Array(Array(values)))
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Node, M::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Input {
            Entity(Entity<Node>),
            Object(Object),
        }
        Ok(match Input::deserialize(MapAccessDeserializer::new(map))? {
            Input::Entity(Entity(node)) => node,
            Input::Object(v) => Node::Object(v),
        })
    }
}
