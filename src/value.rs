use std::collections::BTreeMap;

use serde::Serialize;

use crate::RRStr;
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// A recursive, dynamically typed runtime value.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RRValue {
    /// A null or missing value.
    #[default]
    None,
    /// A boolean value.
    Bool(bool),
    /// A string value.
    String(RRStr),
    /// An integer value.
    Int(i64),
    /// A floating-point value. It must be finite: NaN and infinity are rejected by every
    /// conversion, so do not construct this variant directly from an unchecked float.
    Float(f64),
    /// An array of values.
    Array(Vec<RRValue>),
    /// A map of key-value pairs.
    Map(BTreeMap<String, RRValue>),
}

impl RRValue {
    /// Attempts to convert this value into the specified type `T`.
    pub fn value<T>(&self) -> Option<T>
    where
        T: TryFrom<RRValue>,
    {
        self.clone().try_into().ok()
    }

    /// Consuming version of [`value`](Self::value), which does not clone.
    pub fn into_value<T>(self) -> Option<T>
    where
        T: TryFrom<RRValue>,
    {
        self.try_into().ok()
    }

    /// Attempts to convert this value into the specified type `T`,
    /// returning `default_value` if the conversion fails.
    pub fn value_or<T>(&self, default_value: T) -> T
    where
        T: TryFrom<RRValue>,
    {
        self.clone().try_into().unwrap_or(default_value)
    }
}

impl<'de> Deserialize<'de> for RRValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ValueVisitor;

        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = RRValue;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an RRValue")
            }

            fn visit_bool<E: de::Error>(self, v: bool) -> Result<RRValue, E> {
                Ok(RRValue::Bool(v))
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<RRValue, E> {
                Ok(RRValue::Int(v))
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<RRValue, E> {
                i64::try_from(v).map(RRValue::Int).map_err(|_| {
                    E::invalid_value(de::Unexpected::Unsigned(v), &"an integer that fits in i64")
                })
            }

            fn visit_f64<E: de::Error>(self, v: f64) -> Result<RRValue, E> {
                RRValue::try_from(v).map_err(E::custom)
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<RRValue, E> {
                Ok(RRValue::String(RRStr::new(v)))
            }

            fn visit_string<E: de::Error>(self, v: String) -> Result<RRValue, E> {
                Ok(RRValue::String(RRStr::from(v)))
            }

            fn visit_unit<E: de::Error>(self) -> Result<RRValue, E> {
                Ok(RRValue::None)
            }

            fn visit_none<E: de::Error>(self) -> Result<RRValue, E> {
                Ok(RRValue::None)
            }

            fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<RRValue, D::Error> {
                RRValue::deserialize(d)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<RRValue, A::Error> {
                let mut items = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(4096));
                while let Some(item) = seq.next_element()? {
                    items.push(item);
                }
                Ok(RRValue::Array(items))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RRValue, A::Error> {
                let mut entries = BTreeMap::new();
                while let Some((k, v)) = map.next_entry::<String, RRValue>()? {
                    entries.insert(k, v);
                }
                Ok(RRValue::Map(entries))
            }
        }

        deserializer.deserialize_any(ValueVisitor)
    }
}
