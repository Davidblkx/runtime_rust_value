use super::{RRValue, error::RRValueError};
use crate::RRStr;
use serde::de::{self, DeserializeOwned, Visitor};
use std::collections::{BTreeMap, btree_map};

fn checked<T: TryFrom<i64>>(value: i64, target: &'static str) -> Result<T, RRValueError> {
    T::try_from(value).map_err(|_| RRValueError::OutOfRange {
        value: value as i128,
        target,
    })
}

/// A deserializer for converting `RRValue` back into Rust types.
pub struct Deserializer {
    value: RRValue,
}

impl Deserializer {
    /// Creates a deserializer that reads from `value`.
    pub fn new(value: RRValue) -> Self {
        Self { value }
    }
}

impl<'de> de::IntoDeserializer<'de, RRValueError> for RRValue {
    type Deserializer = Deserializer;

    fn into_deserializer(self) -> Deserializer {
        Deserializer::new(self)
    }
}

impl<'de> de::Deserializer<'de> for Deserializer {
    type Error = RRValueError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::None => visitor.visit_unit(),
            RRValue::Bool(b) => visitor.visit_bool(b),
            RRValue::String(s) => visitor.visit_str(&s),
            RRValue::Int(i) => visitor.visit_i64(i),
            RRValue::Float(f) => visitor.visit_f64(f),
            RRValue::Array(a) => visitor.visit_seq(SeqAccess::new(a)),
            RRValue::Map(m) => visitor.visit_map(MapAccess::new(m)),
        }
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Bool(b) => visitor.visit_bool(b),
            other => Err(RRValueError::mismatch("bool", &other)),
        }
    }

    fn deserialize_i8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_i8(checked(i, "i8")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_i16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_i16(checked(i, "i16")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_i32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_i32(checked(i, "i32")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_i64(i),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_u8<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_u8(checked(i, "u8")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_u16<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_u16(checked(i, "u16")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_u32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_u32(checked(i, "u32")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Int(i) => visitor.visit_u64(checked(i, "u64")?),
            other => Err(RRValueError::mismatch("integer", &other)),
        }
    }

    fn deserialize_f32<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Float(f) => {
                let narrowed = f as f32;
                if !narrowed.is_finite() {
                    return Err(RRValueError::NonFinite(narrowed as f64));
                }
                visitor.visit_f32(narrowed)
            }
            RRValue::Int(i) => visitor.visit_f32(i as f32),
            other => Err(RRValueError::mismatch("float", &other)),
        }
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Float(f) => visitor.visit_f64(f),
            RRValue::Int(i) => visitor.visit_f64(i as f64),
            other => Err(RRValueError::mismatch("float", &other)),
        }
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::String(s) => {
                let mut chars = s.chars();
                if let Some(c) = chars.next()
                    && chars.next().is_none()
                {
                    return visitor.visit_char(c);
                }
                Err(de::Error::invalid_value(
                    de::Unexpected::Str(&s),
                    &"a single character",
                ))
            }
            other => Err(RRValueError::mismatch("char", &other)),
        }
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::String(s) => visitor.visit_str(&s),
            other => Err(RRValueError::mismatch("string", &other)),
        }
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::String(s) => visitor.visit_string(s.into()),
            other => Err(RRValueError::mismatch("string", &other)),
        }
    }

    fn deserialize_bytes<V>(self, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        Err(RRValueError::UnsupportedType("bytes"))
    }

    fn deserialize_byte_buf<V>(self, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        Err(RRValueError::UnsupportedType("byte_buf"))
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::None => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::None => visitor.visit_unit(),
            other => Err(RRValueError::mismatch("none", &other)),
        }
    }

    fn deserialize_unit_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Array(a) => visitor.visit_seq(SeqAccess::new(a)),
            other => Err(RRValueError::mismatch("array", &other)),
        }
    }

    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_seq(visitor)
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::Map(m) => visitor.visit_map(MapAccess::new(m)),
            other => Err(RRValueError::mismatch("map", &other)),
        }
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            RRValue::String(s) => visitor.visit_enum(EnumAccessString { variant: s }),
            RRValue::Map(m) => {
                if m.len() != 1 {
                    return Err(de::Error::invalid_length(m.len(), &"a map with one entry"));
                }
                visitor.visit_enum(EnumAccessMap::new(m))
            }
            other => Err(RRValueError::mismatch("enum", &other)),
        }
    }

    fn deserialize_identifier<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_string(visitor)
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_any(visitor)
    }
}

struct SeqAccess {
    iter: std::vec::IntoIter<RRValue>,
    index: usize,
}

impl SeqAccess {
    fn new(vec: Vec<RRValue>) -> Self {
        Self {
            iter: vec.into_iter(),
            index: 0,
        }
    }
}

impl<'de> de::SeqAccess<'de> for SeqAccess {
    type Error = RRValueError;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some(value) => {
                let index = self.index;
                self.index += 1;
                seed.deserialize(Deserializer { value })
                    .map(Some)
                    .map_err(|e| e.at_index(index))
            }
            None => Ok(None),
        }
    }
}

struct MapAccess {
    iter: btree_map::IntoIter<String, RRValue>,
    next_value: Option<(String, RRValue)>,
}

impl MapAccess {
    fn new(map: BTreeMap<String, RRValue>) -> Self {
        Self {
            iter: map.into_iter(),
            next_value: None,
        }
    }
}

impl<'de> de::MapAccess<'de> for MapAccess {
    type Error = RRValueError;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: de::DeserializeSeed<'de>,
    {
        match self.iter.next() {
            Some((key, value)) => {
                self.next_value = Some((key.clone(), value));
                seed.deserialize(MapKeyDeserializer { key: key.clone() })
                    .map(Some)
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: de::DeserializeSeed<'de>,
    {
        let (key, value) = self.next_value.take().ok_or_else(|| {
            RRValueError::Message("next_value_seed called before next_key_seed".into())
        })?;
        seed.deserialize(Deserializer { value })
            .map_err(|e| e.at_key(&key))
    }
}

struct EnumAccessString {
    variant: RRStr,
}

impl<'de> de::EnumAccess<'de> for EnumAccessString {
    type Error = RRValueError;
    type Variant = UnitVariantAccess;

    fn variant_seed<V>(self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: de::DeserializeSeed<'de>,
    {
        let val = seed.deserialize(Deserializer {
            value: RRValue::String(self.variant),
        })?;
        Ok((val, UnitVariantAccess))
    }
}

struct UnitVariantAccess;

impl<'de> de::VariantAccess<'de> for UnitVariantAccess {
    type Error = RRValueError;

    fn unit_variant(self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn newtype_variant_seed<T>(self, _seed: T) -> Result<T::Value, Self::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        Err(de::Error::invalid_type(
            de::Unexpected::UnitVariant,
            &"a non-unit variant",
        ))
    }

    fn tuple_variant<V>(self, _len: usize, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        Err(de::Error::invalid_type(
            de::Unexpected::UnitVariant,
            &"a non-unit variant",
        ))
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        Err(de::Error::invalid_type(
            de::Unexpected::UnitVariant,
            &"a non-unit variant",
        ))
    }
}

struct EnumAccessMap {
    iter: btree_map::IntoIter<String, RRValue>,
}

impl EnumAccessMap {
    fn new(map: BTreeMap<String, RRValue>) -> Self {
        Self {
            iter: map.into_iter(),
        }
    }
}

impl<'de> de::EnumAccess<'de> for EnumAccessMap {
    type Error = RRValueError;
    type Variant = MapVariantAccess;

    fn variant_seed<V>(mut self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: de::DeserializeSeed<'de>,
    {
        let (key, value) = self
            .iter
            .next()
            .ok_or_else(|| de::Error::invalid_length(0, &"a map with one entry"))?;
        let val = seed.deserialize(Deserializer {
            value: RRValue::String(RRStr::from(key)),
        })?;
        Ok((val, MapVariantAccess { value }))
    }
}

struct MapVariantAccess {
    value: RRValue,
}

impl<'de> de::VariantAccess<'de> for MapVariantAccess {
    type Error = RRValueError;

    fn unit_variant(self) -> Result<(), Self::Error> {
        match self.value {
            RRValue::None => Ok(()),
            other => Err(RRValueError::mismatch("none", &other)),
        }
    }

    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, Self::Error>
    where
        T: de::DeserializeSeed<'de>,
    {
        seed.deserialize(Deserializer { value: self.value })
    }

    fn tuple_variant<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        de::Deserializer::deserialize_seq(Deserializer { value: self.value }, visitor)
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        de::Deserializer::deserialize_map(Deserializer { value: self.value }, visitor)
    }
}

/// Deserializes an `RRValue` into a specified Rust type `T`.
pub fn from_value<T: DeserializeOwned>(value: RRValue) -> Result<T, RRValueError> {
    T::deserialize(Deserializer { value })
}

/// Deserializes a map key, which is stored as a string, into the type the target asks for.
struct MapKeyDeserializer {
    key: String,
}

macro_rules! deserialize_parsed_key {
    ($($method:ident => $visit:ident : $t:ty, $expected:literal;)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RRValueError> {
                match self.key.parse::<$t>() {
                    Ok(v) => visitor.$visit(v),
                    Err(_) => Err(de::Error::invalid_value(
                        de::Unexpected::Str(&self.key),
                        &$expected,
                    )),
                }
            }
        )*
    };
}

impl<'de> de::Deserializer<'de> for MapKeyDeserializer {
    type Error = RRValueError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RRValueError> {
        visitor.visit_string(self.key)
    }

    deserialize_parsed_key! {
        deserialize_bool => visit_bool: bool, "a boolean";
        deserialize_i8 => visit_i8: i8, "an i8";
        deserialize_i16 => visit_i16: i16, "an i16";
        deserialize_i32 => visit_i32: i32, "an i32";
        deserialize_i64 => visit_i64: i64, "an i64";
        deserialize_u8 => visit_u8: u8, "a u8";
        deserialize_u16 => visit_u16: u16, "a u16";
        deserialize_u32 => visit_u32: u32, "a u32";
        deserialize_u64 => visit_u64: u64, "a u64";
        deserialize_f32 => visit_f32: f32, "an f32";
        deserialize_f64 => visit_f64: f64, "an f64";
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, RRValueError> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, RRValueError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, RRValueError> {
        visitor.visit_enum(EnumAccessString {
            variant: RRStr::from(self.key),
        })
    }

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct
        identifier ignored_any
    }
}
