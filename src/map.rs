use std::collections::BTreeMap;

use super::RRValue;

impl RRValue {
    /// Returns the value associated with the given key, if this value is a map.
    pub fn get(&self, key: &str) -> Option<&RRValue> {
        match self {
            RRValue::Map(map) => map.get(key),
            _ => None,
        }
    }

    /// Returns the value associated with the given key, if this value is a map, and converts it to the given type.
    pub fn value_path<T: TryFrom<RRValue>>(&self, path: &str) -> Option<T> {
        self.get_path(path)?.value()
    }

    /// Returns a mutable reference to the value associated with the given key, if this value is a map.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut RRValue> {
        match self {
            RRValue::Map(map) => map.get_mut(key),
            _ => None,
        }
    }

    /// Sets the value associated with the given key, if this value is a map.
    #[must_use = "`false` means the value was not set"]
    pub fn set<T: Into<RRValue>>(&mut self, key: &str, value: T) -> bool {
        if let RRValue::Map(map) = self {
            map.insert(key.to_string(), value.into());
            true
        } else {
            false
        }
    }

    /// Creates a new, empty map value.
    pub fn empty_map() -> Self {
        RRValue::Map(BTreeMap::new())
    }

    /// Returns true if this value is a map.
    pub fn is_map(&self) -> bool {
        matches!(self, RRValue::Map(_))
    }

    /// Returns true if this value is `None`.
    pub fn is_none(&self) -> bool {
        matches!(self, RRValue::None)
    }

    /// Returns true if this value is a boolean.
    pub fn is_bool(&self) -> bool {
        matches!(self, RRValue::Bool(_))
    }

    /// Returns true if this value is a string.
    pub fn is_string(&self) -> bool {
        matches!(self, RRValue::String(_))
    }

    /// Returns true if this value is an integer.
    pub fn is_int(&self) -> bool {
        matches!(self, RRValue::Int(_))
    }

    /// Returns true if this value is a float.
    pub fn is_float(&self) -> bool {
        matches!(self, RRValue::Float(_))
    }

    /// Returns true if this value is an array.
    pub fn is_array(&self) -> bool {
        matches!(self, RRValue::Array(_))
    }

    /// Returns the bool, if this value is a boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            RRValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Returns the integer, if this value is an integer.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            RRValue::Int(i) => Some(*i),
            _ => None,
        }
    }

    /// Returns the float, if this value is a float.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            RRValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// Borrows the string, if this value is a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            RRValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Borrows the elements, if this value is an array.
    pub fn as_array(&self) -> Option<&Vec<RRValue>> {
        match self {
            RRValue::Array(a) => Some(a),
            _ => None,
        }
    }

    /// Mutably borrows the elements, if this value is an array.
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<RRValue>> {
        match self {
            RRValue::Array(a) => Some(a),
            _ => None,
        }
    }

    /// Borrows the entries, if this value is a map.
    pub fn as_map(&self) -> Option<&BTreeMap<String, RRValue>> {
        match self {
            RRValue::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Mutably borrows the entries, if this value is a map.
    pub fn as_map_mut(&mut self) -> Option<&mut BTreeMap<String, RRValue>> {
        match self {
            RRValue::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Returns the name of this value's type, such as `"integer"`.
    pub fn type_name(&self) -> &'static str {
        match self {
            RRValue::None => "none",
            RRValue::Bool(_) => "bool",
            RRValue::String(_) => "string",
            RRValue::Int(_) => "integer",
            RRValue::Float(_) => "float",
            RRValue::Array(_) => "array",
            RRValue::Map(_) => "map",
        }
    }

    /// Returns true if the map, array or string is empty.
    /// Returns true for other types, like [`len`](Self::len).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the length of the map, array, or string.
    /// For strings this counts characters (not bytes) and is O(n).
    /// Returns 0 for other types.
    pub fn len(&self) -> usize {
        match self {
            RRValue::Map(map) => map.len(),
            RRValue::Array(arr) => arr.len(),
            RRValue::String(s) => s.chars().count(),
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn test_rr_value_set_path() {
        let mut map = RRValue::empty_map();
        map.set_path("key1.key2", 10i32).unwrap();
        map.set_path("key1.key3", 10u32).unwrap();
        assert!(RRValue::Int(1).set_path("a.b", 1).is_err());
        assert!(!RRValue::Int(1).set("a", 1));

        let val1: RRValue = map.get("key1").cloned().into();
        let val2: RRValue = map.get_path("key1.key2").cloned().into();
        let val3: RRValue = map.get_path("key1.key3").cloned().into();

        assert!(val1.is_map());
        assert_eq!(val2, RRValue::Int(10));
        assert_eq!(val3, RRValue::Int(10));
    }

    #[test]
    fn test_accessors() {
        let b = RRValue::Bool(true);
        let i = RRValue::Int(3);
        let f = RRValue::Float(1.5);
        let s = RRValue::from("hi");
        let mut a = RRValue::Array(vec![RRValue::Int(1)]);
        let mut m = RRValue::empty_map();

        assert_eq!(b.as_bool(), Some(true));
        assert_eq!(i.as_bool(), None);
        assert_eq!(i.as_i64(), Some(3));
        assert_eq!(f.as_i64(), None);
        assert_eq!(f.as_f64(), Some(1.5));
        assert_eq!(i.as_f64(), None);
        assert_eq!(s.as_str(), Some("hi"));
        assert_eq!(i.as_str(), None);
        assert_eq!(a.as_array().map(Vec::len), Some(1));
        assert!(m.as_array().is_none());
        assert!(a.as_map().is_none());
        assert!(m.as_map().is_some());
        a.as_array_mut().unwrap().push(RRValue::None);
        assert_eq!(a.len(), 2);
        assert!(m.as_array_mut().is_none());
        m.as_map_mut().unwrap().insert("k".into(), RRValue::None);
        assert_eq!(m.len(), 1);
        assert!(a.as_map_mut().is_none());
    }

    #[test]
    fn test_predicates_type_name_is_empty() {
        let all = [
            (RRValue::None, "none"),
            (RRValue::Bool(true), "bool"),
            (RRValue::from("x"), "string"),
            (RRValue::Int(1), "integer"),
            (RRValue::Float(1.0), "float"),
            (RRValue::Array(vec![]), "array"),
            (RRValue::empty_map(), "map"),
        ];
        for (idx, (v, name)) in all.iter().enumerate() {
            assert_eq!(v.type_name(), *name);
            let flags = [
                v.is_none(),
                v.is_bool(),
                v.is_string(),
                v.is_int(),
                v.is_float(),
                v.is_array(),
                v.is_map(),
            ];
            for (j, flag) in flags.iter().enumerate() {
                assert_eq!(*flag, j == idx, "{name} predicate {j}");
            }
        }
        assert!(RRValue::Array(vec![]).is_empty());
        assert!(!RRValue::from("x").is_empty());
        assert!(RRValue::None.is_empty());
    }

    #[test]
    fn test_into_value() {
        assert_eq!(RRValue::Int(2).into_value::<i64>(), Some(2));
        assert_eq!(RRValue::Int(2).into_value::<bool>(), None);
    }

    #[test]
    fn test_value_path() {
        let mut m = RRValue::empty_map();
        m.set_path("a.b", 4i32).unwrap();
        assert_eq!(m.value_path::<i64>("a.b"), Some(4));
        assert_eq!(m.value_path::<bool>("a.b"), None);
        assert_eq!(m.value_path::<i64>("a.c"), None);
    }
}
